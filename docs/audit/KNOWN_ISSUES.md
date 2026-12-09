# Known issues and accepted risks

These are deliberate design choices or residual risks the team has accepted.
They are listed so audit time goes to what is unknown. Each refers to the
finding in [`THREAT_MODEL.md`](../../THREAT_MODEL.md), which has the full
analysis. A finding that shows one of these is *worse* than described here is
in scope and welcome.

## Trust assumptions

### K-1. The price feed is fully trusted (T-01)

Prices come from the in-house `cex-feed` contract: the median of the
Binance and KuCoin publishers that published within `max_source_age_seconds`,
or no price below `min_sources` or past `max_deviation_bps` (T-27). Each
source is stamped `min(observed_at, ledger time)`: the publisher states when
it read the exchange, and the stamp is never later than the ledger, so a
price that lands late cannot pass as observed after a commit it predates. A
publisher can make its own prices look older, never newer. The PositionManager
checks only that a price is positive, not stamped in the future, and no older
than `max_price_age_seconds`. So a quorum of publisher keys is trusted: if
`min_sources` of them lie together, a wrong price settles orders, liquidates
positions, and moves value between traders and LPs. One lying publisher
against an honest one can move the two-source median by up to
`max_deviation_bps` (50 bps by default), because the median of two is their
average. The feed address can only change through the governor's timelock;
the feed's publisher set only through its own.

ORACLE and ADMIN can each remove a publisher at once. That never adds trust,
but it is not free: below `min_sources` it stops pricing until a new set
clears the feed's timelock (at least a day), and with three or more
publishers the choice of which one to drop moves the median. Both roles are
trusted (K-2, E-4).

Operating requirements:

- Keep `min_sources` at 2. At 1, either publisher key alone sets the price.
  `deploy.sh` refuses less on mainnet, and refuses a publisher that is the
  admin, the keeper or a role holder.
- Run the publisher hosts on NTP. A clock behind the ledger makes prices
  look older than they are (fills wait longer); one ahead is clamped.
- A fill needs an observation stamped *after* the commit (§8.6); the feed
  stamps the oldest counted source, so every counted publisher must publish
  after the commit. The publishers force a publish every 20 seconds, so
  `max_market_order_lifetime` (300 s) and `max_price_age_seconds` (60 s)
  leave room; `max_source_age_seconds` (30 s) must stay below the latter.
- With `min_sources = 2`, either exchange or publisher going down stops
  settlement, liquidation and LP resolution until it returns (D-2). That is
  the price of not trusting one key. Alert on publisher lag.
- Registered market symbols must match the tickers the publishers push
  (`BTCUSD`, `ETHUSD`, `XLMUSD`).

**No temporal bound.** The deviation gate compares the sources with each
other, never with an earlier price: there is no TWAP and no limit on the move
between consecutive prices. If both sources move together (both exchanges
are manipulated, or both publisher keys are compromised), the protocol
accepts the price. A halt on extreme moves was tested and dropped, because
real large moves happen and a halt would stop the protocol when traders most
need it. Until this is addressed, exposure is bounded by the deployment's
limits: the open-interest caps and the ADL and hard-cap payout limits
(`docs/plan/mainnet-softlaunch.md`). Planned, in order of
preference: a third-party provider (in discussion with DIA and RedStone);
otherwise more exchange publishers, so the median is a true median (the feed
takes up to five); and a wide bound on the move between consecutive prices
that real markets do not reach.

### K-2. Upgrade authority can replace any contract's code (T-03)

The UPGRADER role proposes and executes WASM upgrades for every contract
after a timelock: at least one day for the ConfigManager, otherwise
`max(upgrade timelock, config_timelock_seconds)`, two days by default.
PAUSER can cancel a pending upgrade. An upgrade can do anything, including
moving vault cash. Safety rests on custody of the UPGRADER key (intended as
a multisig) and on someone watching `upgprp` events during the window.

### K-3. A compromised MarketGovernor can install any valid config at once (T-24)

The PositionManager accepts configuration only from its governor, but
installs whatever the governor sends that passes the PM's own checks:
per-config validity, the market-count cap, and the hard-cap sum. Within those
bounds, fees, margins and caps can move instantly. The governor's address
is fixed at construction, and its upgrade delay is never shorter than the
config timelock.

### K-4. Some admin settings take effect instantly (T-04)

These are role grants (ADMIN cannot grant ADMIN), the LP deposit NAV gate,
the LP request delay (capped), `set_upgrade_timelock` (floored at one day),
and pause and unpause. `max_withdraw_utilization_bps` is floored at 50%, so
withdrawals cannot be frozen by config. Conservative risk changes (lower
capacity, tighter caps, higher initial margin) and brand-new markets also
install immediately, by design.

## Mechanism design

### K-5. The keeper chooses when to settle and whom to deleverage (T-09)

Only a KEEPER settles opens, take-profit, stop-loss and ADL, and decreases
and closes for the first 300 seconds after they become executable. A trader
therefore cannot settle their own order and pick the price that fills it;
the KEEPER holder can, within the order's window, and is trusted not to. ADL
may close any profitable position on a side in ADL or HardCap; no ordering
is enforced. Liquidation, expired-order cleanup, index checkpoints and LP
resolution are open to anyone, so safety does not depend on the keeper.
Opens, take-profit and stop-loss do: while every keeper is down they do not
execute (market opens expire and are refunded).

ADL has no fallback caller either. With every keeper down a side in ADL or
HardCap stays there until one returns; the owner of a position can still
close it. The role may be held by several accounts, and the deployment grants
it to a backup keeper on a separate host when one is configured.

### K-6. A position holds one pending decrease or close (T-10)

If no keeper settles it within 300 seconds of becoming executable, anyone
may settle it and its owner may cancel it (`cancel_mutation`) and submit
another. Until then the owner cannot submit a second one; TP/SL, liquidation
and ADL still work.

The open-interest cap is checked when an order is submitted and again when
it settles, and a pending order reserves nothing. Two orders pending at once
can each pass the first check and the later one then fails at settlement,
paying the keeper's failure reward from its escrow.

A non-keeper settling a decrease or close inside the grace period is refused
with `Unauthorized`, not returned `NotReady`.

### K-7. LP shares are priced from side totals (T-12)

One figure, `vault_nav`, prices deposits and withdrawals (spec §2.3): cash
LP equity, less the profit settlement would pay traders, plus each side's
loss and accrued funding and borrow up to the collateral behind them, plus
the LP share of the closing fee on profit. Settling a solvent position does
not move it (spec §9.17). Side totals equal a position-by-position valuation
except in four cases:

- **A position past bankruptcy.** The cap is per side, so one position's
  loss beyond its own collateral is counted against another's collateral.
  The price is too high by that shortfall until the position is liquidated,
  and a withdrawal settled in that window is overpaid at the expense of the
  LPs who stay. It needs the price to cross the whole maintenance buffer with
  the liquidation, open to anyone and rewarded, not taken.
- **A side holding winners and losers.** The closing fee is counted on the
  side's net profit, so the price is too low by at most the LP share of
  `close_pnl_fee_bps` on the smaller of the two amounts.
- **A closing fee that is not charged.** Liquidation and ADL waive it and a
  thin profit caps it. The price includes the LP share of that fee and drops
  by it when such a close happens. No LP request settles while a side is in
  ADL or HardCap.
- **The hard cap.** The cap is decided on a side's net profit and then pays
  every winner one stored factor, so what LPs owe a capped side depends on
  the order its positions settle and no single figure is right across the
  latch. When a loser leaves a side whose winners alone exceed the cap, the
  cap latches and the price rises by the winners' haircut, at most their
  profit less the cap; a deposit settled just before takes a share of that.
  Inside HardCap the price is too low by `(1 − factor)` of the side's
  losses, and it falls by `(1 − factor)` of the open profit when the side
  leaves the state. No LP request, deposit or withdrawal, settles while a
  side is in ADL or HardCap, so those two errors price nothing and the latch
  jump is what remains. The state needs a side's profit past 6% of LP
  equity, which at soft-launch size is a 20–40% move on a full side.

Earlier revisions counted trader profit only, on the argument that a price
which cannot overstate is safe. It is not: the understatement could be
created for free with an equal long and short and collected by depositing,
or by staying while another LP withdrew. Spec §2.3.3 records the rejected
rules.

### K-8. Funding follows live skew (T-f)

The side with more open interest pays `max_funding_rate_bps_day × skew²`
on its size; the other side earns the same rate on its size and LPs keep
the difference. There is no smoothing: a large position changes the rate at
once, pays that rate itself while it is open, and leaves no effect after it
closes. Open-interest caps bound the skew.

Each checkpoint rounds the index step down and carries nothing forward, so a
checkpoint forgoes less than one index unit, 10⁻¹⁴ of the paying side's
size. Checkpointing every ledger forgoes under 2 × 10⁻¹⁰ of size per day
against a maximum rate of 8 × 10⁻³. The funding clock is deliberately not
held back to recover it: time carried across an open-interest change would be
charged at a skew that did not exist while it elapsed.

## Liveness

### K-9. A dead feed for a live market stops exits, liquidations and LP flows (D-2, T-02 residual)

Every settlement, liquidation and LP resolution needs a fresh price for the
markets it touches; LP resolution needs every market with open exposure.
Empty markets are skipped. While a live market's feed is stale, bad debt can
accrue and LP requests wait. PAUSER can `skip_head` a request that has been
resolvable for a day, which refunds it.

### K-10. Keepers must submit with an instruction leeway

`resolve_next` has passed simulation and then failed at submission with
`ResourceLimitExceeded`, because accrual covers more elapsed time when the
transaction lands than when it was simulated. A 2M instruction leeway was
enough on testnet. Measured costs at eight markets: settle 23–31M,
liquidation 25M, LP resolution 100M, against a 400M budget.

## Accounting conventions

### K-11. Rounding always favours the protocol

Rounding is floor or ceil, chosen against the trader and LP. Fee splits floor
the LP share and give the residue to the protocol. Rescaled feed prices floor.
Dust is intentional and covered by the conservation tests.

### K-12. The collateral token's issuer can freeze the vault (T-16)

The vault holds USDC through its Stellar Asset Contract and checks only
`decimals() == 7`. The issuer can freeze or claw back balances; that is
outside the protocol's control.

## Engineering constraints

### K-13. PositionManager size headroom is about 12.8 KB

The optimized PositionManager is 118,244 bytes against the network's
131,072-byte cap (the build fails above it). Re-measure with the pinned CLI
(`make optimize && bash scripts/check-sizes.sh`) before relying on the
figure.

### K-14. Some views exist only in test builds

`pending_fees`, `pending_receiver_funding_total`, `protocol_claimable_total`,
and `unclaimed_payout_total` compile only with the `testutils` feature. The
same totals are visible through `accounting_snapshot` and the event stream.
