# WinTrader Trading, Fees, and Settlement Specification

> **Status (2026-12-07).** Where this specification disagrees with the code,
> the code and the notes below win.
>
> - **Removed:** position increase (`b42e5fe`), the referral program
>   (`5fad1d6`), and the contract-level `bump_*` TTL entry points (`03dee9b`;
>   anyone can extend an entry with the network's `ExtendFootprintTTL`
>   operation). Sections describing them are kept as stubs so cross-references
>   still resolve.
> - **Moved:** configuration proposals, timelocks, and price-feed changes live
>   in the MarketGovernor contract (`10c845d`); see §12.3.
> - **Test-only views:** `pending_fees`, `pending_receiver_funding_total`,
>   `protocol_claimable_total`, and `unclaimed_payout_total` are compiled only
>   into test builds. Previews come from `@win-trader/protocol-math`, and the
>   totals are in `accounting_snapshot` and the event stream.
>
> - **Oracle:** the feed is the protocol's own SEP-40 contract (`cex-feed`, a
>   median of exchange publishers), read as `lastprice(Asset::Other(market))`,
>   with its decimals rescaled to 7.
>
> The security review of these changes is in `THREAT_MODEL.md`.

## Contents

- [1. The system in plain language](#1-the-system-in-plain-language)
  - [1.1 The vault and liquidity providers](#11-the-vault-and-liquidity-providers)
  - [1.2 Positions, collateral, size, leverage, and PnL](#12-positions-collateral-size-leverage-and-pnl)
  - [1.3 Opening a position](#13-opening-a-position)
  - [1.4 Increasing a position](#14-increasing-a-position)
  - [1.5 Decreasing a position](#15-decreasing-a-position)
  - [1.6 Closing a position](#16-closing-a-position)
  - [1.7 Market and limit orders](#17-market-and-limit-orders)
  - [1.8 Take-profit and stop-loss](#18-take-profit-and-stop-loss)
  - [1.9 Liquidation](#19-liquidation)
  - [1.10 Automatic deleveraging](#110-automatic-deleveraging)
  - [1.11 Keepers](#111-keepers)
  - [1.12 Order creation and settlement](#112-order-creation-and-settlement)
  - [1.13 Fresh-price execution](#113-fresh-price-execution)
  - [1.14 Failed and expired orders](#114-failed-and-expired-orders)
- [2. Accounting model and numerical conventions](#2-accounting-model-and-numerical-conventions)
  - [2.1 Numerical precision and units](#21-numerical-precision-and-units)
  - [2.2 Physical vault cash](#22-physical-vault-cash)
  - [2.3 LP equity](#23-lp-equity)
  - [2.4 Position collateral](#24-position-collateral)
  - [2.5 Explicit claims and liabilities](#25-explicit-claims-and-liabilities)
  - [2.6 Position size and base exposure](#26-position-size-and-base-exposure)
  - [2.7 Risk units](#27-risk-units)
  - [2.8 Raw and payable PnL](#28-raw-and-payable-pnl)
  - [2.9 Effective collateral](#29-effective-collateral)
  - [2.10 Utilization](#210-utilization)
  - [2.11 Rounding rules](#211-rounding-rules)
  - [2.12 Stored and derived values](#212-stored-and-derived-values)
- [3. Fees and rewards](#3-fees-and-rewards)
  - [3.1 Opening fee](#31-opening-fee)
  - [3.2 Closing fee](#32-closing-fee)
  - [3.3 Borrow fee](#33-borrow-fee)
  - [3.4 Funding](#34-funding)
  - [3.5 Fixed keeper rewards](#35-fixed-keeper-rewards)
  - [3.6 Referral rewards](#36-referral-rewards)
  - [3.7 Fee revenue distribution](#37-fee-revenue-distribution)
  - [3.8 Settlement waterfall](#38-settlement-waterfall)
  - [3.9 Bad debt and the LP backstop](#39-bad-debt-and-the-lp-backstop)
  - [3.10 Fee examples](#310-fee-examples)
- [4. Index and checkpoint system](#4-index-and-checkpoint-system)
  - [4.1 Why indices are necessary](#41-why-indices-are-necessary)
  - [4.2 Global borrow index](#42-global-borrow-index)
  - [4.3 Per-market funding indices](#43-per-market-funding-indices)
  - [4.4 Position index snapshots](#44-position-index-snapshots)
  - [4.5 Accrual remainders](#45-accrual-remainders)
  - [4.7 Global checkpoint](#47-global-checkpoint)
  - [4.8 Market checkpoint](#48-market-checkpoint)
  - [4.9 Checkpoint and mutation order](#49-checkpoint-and-mutation-order)
  - [4.10 Opening a borrow window](#410-opening-a-borrow-window)
  - [4.11 Settling and resetting a borrow window](#411-settling-and-resetting-a-borrow-window)
  - [4.12 Reading pending fees without mutation](#412-reading-pending-fees-without-mutation)
  - [4.13 Empty-book initialization and reset](#413-empty-book-initialization-and-reset)
  - [4.14 Time and rounding invariants](#414-time-and-rounding-invariants)
- [5. Storage model](#5-storage-model)
  - [5.1 Global configuration](#51-global-configuration)
  - [5.2 Global accounting state](#52-global-accounting-state)
  - [5.3 Market configuration](#53-market-configuration)
  - [5.4 Market accounting state](#54-market-accounting-state)
  - [5.5 Position state](#55-position-state)
  - [5.6 Pending-action state](#56-pending-action-state)
  - [5.7 Entry escrow](#57-entry-escrow)
  - [5.8 Referral state](#58-referral-state)
  - [5.9 LP claim state](#59-lp-claim-state)
  - [5.10 Keeper reward configuration](#510-keeper-reward-configuration)
  - [5.11 Aggregate exposure and risk state](#511-aggregate-exposure-and-risk-state)
  - [5.12 Liability totals](#512-liability-totals)
  - [5.13 Derived values that are not stored](#513-derived-values-that-are-not-stored)
  - [5.14 State cleanup](#514-state-cleanup)
- [6. Core accounting algorithms](#6-core-accounting-algorithms)
  - [6.1 Accrue global borrow](#61-accrue-global-borrow)
  - [6.2 Accrue market funding](#62-accrue-market-funding)
  - [6.3 Calculate pending borrow](#63-calculate-pending-borrow)
  - [6.4 Calculate pending funding](#64-calculate-pending-funding)
  - [6.5 Calculate raw and payable PnL](#65-calculate-raw-and-payable-pnl)
  - [6.6 Calculate effective collateral](#66-calculate-effective-collateral)
  - [6.7 Settle a borrow window](#67-settle-a-borrow-window)
  - [6.8 Calculate the opening fee](#68-calculate-the-opening-fee)
  - [6.9 Calculate the closing fee](#69-calculate-the-closing-fee)
  - [6.10 Apply the settlement waterfall](#610-apply-the-settlement-waterfall)
  - [6.11 Distribute collected revenue](#611-distribute-collected-revenue)
  - [6.12 Pay a keeper reward](#612-pay-a-keeper-reward)
  - [6.13 Update exposure aggregates](#613-update-exposure-aggregates)
  - [6.14 Refresh utilization and the borrow rate](#614-refresh-utilization-and-the-borrow-rate)
  - [6.15 Evaluate liquidation eligibility](#615-evaluate-liquidation-eligibility)
  - [6.16 Evaluate ADL state](#616-evaluate-adl-state)
  - [6.17 Release residual accounting dust](#617-release-residual-accounting-dust)
- [7. User-facing operations](#7-user-facing-operations)
  - [7.0 Common predicates and terminal helpers](#70-common-predicates-and-terminal-helpers)
  - [7.1 Create a market-open order](#71-create-a-market-open-order)
  - [7.2 Settle a market-open order](#72-settle-a-market-open-order)
  - [7.3 Create a limit-open order](#73-create-a-limit-open-order)
  - [7.4 Settle a limit-open order](#74-settle-a-limit-open-order)
  - [7.5 Cancel a limit order](#75-cancel-a-limit-order)
  - [7.6 Clean up an expired order](#76-clean-up-an-expired-order)
  - [7.7 Add collateral](#77-add-collateral)
  - [7.8 Create and settle an increase](#78-create-and-settle-an-increase)
  - [7.9 Create and settle a decrease](#79-create-and-settle-a-decrease)
  - [7.10 Create and settle a voluntary close](#710-create-and-settle-a-voluntary-close)
  - [7.11 Execute take-profit](#711-execute-take-profit)
  - [7.12 Execute stop-loss](#712-execute-stop-loss)
  - [7.13 Liquidate a position](#713-liquidate-a-position)
  - [7.14 Execute automatic deleveraging](#714-execute-automatic-deleveraging)
  - [7.15 Register or change a referrer](#715-register-or-change-a-referrer)
  - [7.16 Claim referral revenue](#716-claim-referral-revenue)
  - [7.17 Deposit and withdraw LP liquidity](#717-deposit-and-withdraw-lp-liquidity)
  - [7.18 Initialize the vault and register a market](#718-initialize-the-vault-and-register-a-market)
- [8. Order lifecycle and failure behavior](#8-order-lifecycle-and-failure-behavior)
  - [8.1 Order states](#81-order-states)
  - [8.2 Market-order lifecycle](#82-market-order-lifecycle)
  - [8.3 Limit-order lifecycle](#83-limit-order-lifecycle)
  - [8.4 Voluntary position-action lifecycle](#84-voluntary-position-action-lifecycle)
  - [8.5 Delay and expiry boundaries](#85-delay-and-expiry-boundaries)
  - [8.6 Fresh-price requirement](#86-fresh-price-requirement)
  - [8.7 Slippage failure](#87-slippage-failure)
  - [8.8 Capacity failure](#88-capacity-failure)
  - [8.9 Expected terminal failure and transaction reversion](#89-expected-terminal-failure-and-transaction-reversion)
  - [8.10 Refund behavior](#810-refund-behavior)
  - [8.11 Keeper payment on terminal attempts](#811-keeper-payment-on-terminal-attempts)
  - [8.12 Liquidation and ADL precedence](#812-liquidation-and-adl-precedence)
  - [8.13 Duplicate and replay prevention](#813-duplicate-and-replay-prevention)
  - [8.14 One action per settlement call](#814-one-action-per-settlement-call)
- [9. Safety and accounting invariants](#9-safety-and-accounting-invariants)
  - [9.1 Cash ownership conservation](#91-cash-ownership-conservation)
  - [9.2 Fee distribution conservation](#92-fee-distribution-conservation)
  - [9.3 Funding conservation](#93-funding-conservation)
  - [9.4 Receiver-funding guarantees](#94-receiver-funding-guarantees)
  - [9.5 Index monotonicity](#95-index-monotonicity)
  - [9.6 No retroactive rate changes](#96-no-retroactive-rate-changes)
  - [9.7 Exposure aggregate correctness](#97-exposure-aggregate-correctness)
  - [9.8 Risk-capacity enforcement](#98-risk-capacity-enforcement)
  - [9.9 Position-health consistency](#99-position-health-consistency)
  - [9.10 Liquidation-reward safety](#910-liquidation-reward-safety)
  - [9.11 Escrow isolation](#911-escrow-isolation)
  - [9.12 No opening fee on failed entry](#912-no-opening-fee-on-failed-entry)
  - [9.13 Closing-fee boundaries](#913-closing-fee-boundaries)
  - [9.14 Single settlement and keeper payment](#914-single-settlement-and-keeper-payment)
  - [9.15 Rounding direction](#915-rounding-direction)
  - [9.16 Atomic reversion](#916-atomic-reversion)
  - [9.17 Settlement does not move the share price](#917-settlement-does-not-move-the-share-price)
- [10. Configuration reference](#10-configuration-reference)
  - [10.1 Global parameters](#101-global-parameters)
  - [10.2 Per-market parameters](#102-per-market-parameters)
  - [10.3 Parameter validation](#103-parameter-validation)
  - [10.4 Deployment defaults](#104-deployment-defaults)
- [11. End-to-end examples](#11-end-to-end-examples)
  - [11.1 Successful leveraged market open](#111-successful-leveraged-market-open)
  - [11.2 Market open rejected by slippage](#112-market-open-rejected-by-slippage)
  - [11.3 A small profitable close](#113-a-small-profitable-close)
  - [11.4 A large profitable close](#114-a-large-profitable-close)
  - [11.5 Losing close](#115-losing-close)
  - [11.6 Increase and borrow-window reset](#116-increase-and-borrow-window-reset)
  - [11.7 Partial decrease](#117-partial-decrease)
  - [11.8 Funding payer and receiver](#118-funding-payer-and-receiver)
  - [11.9 Liquidation after a violent price movement](#119-liquidation-after-a-violent-price-movement)
  - [11.10 Automatic deleveraging](#1110-automatic-deleveraging)
  - [11.11 Expired-order cleanup](#1111-expired-order-cleanup)
- [12. Operational contract](#12-operational-contract)
  - [12.1 Collateral and share token requirements](#121-collateral-and-share-token-requirements)
  - [12.2 Pause semantics](#122-pause-semantics)
  - [12.3 Authorization and governance](#123-authorization-and-governance)
  - [12.4 Storage lifetime, upgrade, and migration](#124-storage-lifetime-upgrade-and-migration)
  - [12.5 Error taxonomy](#125-error-taxonomy)
  - [12.6 Emitted results](#126-emitted-results)
  - [12.7 Oracle interface](#127-oracle-interface)
  - [12.8 Stated assumptions and residual risks](#128-stated-assumptions-and-residual-risks)

## 1. The system in plain language

WinTrader is a perpetual trading vault. Traders use collateral to take long or
short exposure to a market, while liquidity providers supply the cash that
backs profitable positions. The system tracks each position's gains, losses,
fees, and risk until its exposure is removed.

Trader-requested position changes are not priced at the moment they are
created. A trader first commits to an action, and the action settles later
against a qualifying price observation that did not exist when the commitment
was made. This prevents a trader from knowingly trading against a stale vault
price.

### 1.1 The vault and liquidity providers

Liquidity providers deposit assets into a shared vault. The vault is the
trader's counterparty: it pays profitable traders and receives traders' losses
and the LP share of collected fees.

LPs earn revenue for supplying this backing, but they also bear the protocol's
residual market risk. This includes profitable trader payouts, price gaps that
make a position insolvent before it can be liquidated, and other shortfalls
that remain after the position's own collateral has been consumed.

### 1.2 Positions, collateral, size, leverage, and PnL

A position represents a trader's exposure to one market in one direction. A
long position gains value when the market price rises. A short position gains
value when the market price falls.

The trader supplies collateral, but chooses a position size that can be larger
than that collateral. Leverage describes this relationship. For example, a
position with five times as much size as collateral uses 5x leverage. Greater
leverage causes the same market move to have a larger effect on the trader's
collateral and brings the position closer to liquidation.

PnL is the position's profit or loss from the difference between its entry
price and its settlement price. Profit is not guaranteed to be paid in full:
system-wide risk controls can limit a payout when aggregate trader profit
threatens the vault. Fees, funding, and keeper rewards are accounted for
separately from price PnL.

### 1.3 Opening a position

Opening creates new market exposure. The trader chooses the market, direction,
size, collateral, and acceptable execution conditions, then commits the
collateral to an order.

A position is created only when a later settlement attempt obtains an eligible
fresh price and all safety checks pass. The opening fee and keeper reward are
deducted at settlement, and only the remaining amount becomes position
collateral. If settlement fails, no position is created and no opening fee is
charged.

### 1.4 Increasing a position

*Removed in `b42e5fe`.* Positions cannot be increased. A trader adds exposure by opening another position. A position's size only ever shrinks, so the lifetime gate (§8.5) reads `opened_at`.

### 1.5 Decreasing a position

A decrease removes part of a position without closing it completely. The
removed portion realizes its share of price PnL, and its associated exposure
is removed from the market.

The action also settles the position's accumulated borrow and funding. A
profitable decrease can pay a closing fee on the portion removed. The remaining
position keeps its updated collateral and exposure and begins a new borrow
period.

### 1.6 Closing a position

A close removes all remaining exposure and ends the position. The system
realizes payable price PnL, settles funding and borrow, pays the applicable
keeper reward, and charges a closing fee only when settlement profit remains
available to pay it.

Any residual equity is returned to the trader. If the position cannot satisfy
all senior obligations, its available value is distributed in the defined
settlement order and the remaining shortfall becomes a vault loss.

### 1.7 Market and limit orders

A market order commits to execute at the authenticated current price used by
the first settlement call that reaches a terminal outcome, subject to the
trader's execution bounds. The price must come from an observation sampled after
the commitment. The protocol does not claim that this is the first oracle
observation produced after the delay; enforcing a particular oracle round
would require a separate round-assignment mechanism. What makes the first
eligible observation the one that settles in practice is a prompt keeper:
only accounts holding the keeper role may settle an order, so its owner cannot
choose the moment. §12.8.1 states that assumption and what bounds it when it
fails.

A limit order waits for the market to reach a specified trigger. Reaching the
trigger makes the order eligible for execution; it does not guarantee an exact
fill price. A limit order can remain pending through unsuccessful trigger
checks and can be cancelled by its owner before execution.

Both kinds of order can expire. An order that expires can no longer execute.

### 1.8 Take-profit and stop-loss

A take-profit instruction requests an exit after the market reaches a
favourable trigger. A stop-loss instruction requests an exit after the market
moves far enough against the position. These instructions let a position be
managed without requiring its owner to submit the eventual settlement
transaction.

A keeper executes the instruction when its trigger and execution requirements
are satisfied. The trigger is a condition for attempting the action, not a
guarantee of settlement at the trigger price. Both instructions close the
position in full; neither takes a size, and there is no partial take-profit.
Both settle the normal borrow and funding obligations, and either can pay a
closing fee when the close realizes eligible profit.

A trader who wants a partial exit at a price uses a decrease, which is a
committed action rather than a standing instruction.

### 1.9 Liquidation

Liquidation forcibly closes a position whose effective collateral has fallen
to or below its required safety threshold. The threshold is deliberately above
zero so a keeper has time and economic reason to remove the risk before all
position value disappears.

Liquidation is a safety action, not a voluntary trade. It pays a fixed keeper
reward but no closing fee. The position's remaining collateral pays its losses,
accrued obligations, and keeper reward as far as possible. If a violent price
movement jumps past the liquidation buffer, LP equity covers the reward
shortfall as far as that equity reaches; the liquidation completes either
way.

### 1.10 Automatic deleveraging

Automatic deleveraging, or ADL, forcibly closes a profitable position when
positions on one side of a market create too much liability for the vault. It
exists to restore solvency and reduce directional risk when ordinary
liquidation is not the relevant remedy.

ADL closes the selected position in full. It does not reduce a position
partially, so each execution removes one whole position's contribution to the
side's liability, and the side's state is re-evaluated afterwards to decide
whether another is permitted.

ADL can affect a healthy trader who did nothing wrong. It therefore does not
charge a closing fee. The action pays its configured fixed keeper reward from
the affected position's payable value or collateral and settles the position's
other obligations normally.

### 1.11 Keepers

Keepers are accounts that settle pending orders, execute triggered
instructions, clean up expired orders, liquidate unsafe positions, and perform
ADL.

Settling an entry order, executing take-profit or stop-loss, and performing
ADL require the `KEEPER` role. A trader therefore cannot settle their own
order and so pick the observation that fills it. A decrease or close is
keeper-only for a grace period of `KEEPER_GRACE_SECONDS` after it becomes
executable; after that anyone may settle it, and its owner may cancel it, so
leaving a position never depends on a keeper being available. Liquidation,
expired-order cleanup, index checkpoints, and LP request resolution are open
to any account.

Each completed keeper action pays a configured fixed reward for that specific
action. The reward comes from committed order collateral or position value,
not from a percentage share of protocol fee revenue. One settlement call
handles one action and pays at most one action reward.

### 1.12 Order creation and settlement

Trader-requested actions use two phases. During creation, the trader records a
binding instruction, its execution constraints, and the price-observation
cursor that existed at that moment. An entry order also transfers its submitted
collateral into escrow so later execution does not depend on the trader still
being present or funded.

During settlement, a keeper supplies a newer qualifying observation. The
system checks the action again against current prices, vault capacity, position
health, and the trader's bounds before changing exposure. Creation records
intent; settlement performs the economic action.

Liquidation and ADL are forced safety actions and do not require a prior trader
commitment.

### 1.13 Fresh-price execution

Every trader-requested action must wait for its market's configured execution
delay and for a qualifying oracle observation created strictly after the
action was committed. Waiting alone is not sufficient: if no newer observation
exists, the action is not ready to settle.

This rule prevents the trader from committing after seeing a market move and
then receiving the older vault price. The later observation, rather than the
passage of time by itself, is what makes the execution price independent of the
trader's decision.

### 1.14 Failed and expired orders

An eligible market-order attempt is terminal. It either succeeds or ends the
order as failed; it cannot wait and retry until the market eventually gives the
trader a favourable result. Expected failures such as slippage or unavailable
vault capacity pay the keeper from escrow, refund the remainder, create no
position, and charge no opening fee.

A limit order behaves differently while its trigger has not been reached: it
remains pending, and an unsuccessful trigger check does not consume it. Before
expiry, its owner can cancel it and receive the entire escrow without a fee or
keeper reward.

At expiry, an order is no longer executable. A keeper can remove it, receive
the configured expiry reward from escrow, and return the remainder to the
owner. An unexpected internal failure reverts atomically, so it changes no
state and pays no reward.

## 2. Accounting model and numerical conventions

This section defines the quantities used throughout the specification. A name
has one meaning and one unit everywhere it appears.

Each rule is stated once, in section 2 through 8 or section 10. Section 9
states invariants over those rules rather than restating them, and section 11
illustrates them with worked figures. Where an example and a rule disagree,
the rule governs.

### 2.1 Numerical precision and units

All arithmetic uses integers. Decimal values are represented by fixed scales:

```text
BPS               = 10,000
SECONDS_PER_DAY   = 86,400
PRICE_PRECISION   = 10^7
INDEX_PRECISION   = 10^14
```

`BPS` represents one whole as basis points. For example, `100` is 1% and
`10,000` is 100%. Configured daily rates are expressed in basis points per
day.

Prices, collateral cash amounts, USD notionals, and base exposure use
`PRICE_PRECISION`. With seven decimal places, one dollar or one whole unit is
represented by `10,000,000`. Borrow and funding rates, cumulative indices,
and skew fractions use `INDEX_PRECISION` when fractional
precision beyond basis points is required.

LP shares use six more decimal places than the collateral asset:

```text
SHARE_SCALE = 10^6 shares per collateral unit at the initial conversion rate
```

Time is measured in whole seconds. No fee uses ledger count or an assumed
ledger duration as its time source.

Every formula multiplies before it divides and retains the widest safe
intermediate value. The global borrow index carries its division remainder
between checkpoints instead of discarding it. Floating-point arithmetic is
never used.

#### 2.1.1 Integer widths and checked arithmetic

"Widest safe intermediate" is a requirement, not a hint, so the widths are
declared here rather than left to the implementation.

| Kind of value | Stored as |
|---|---|
| Cash, size, base exposure, risk units | `i128` |
| Cumulative indices, rates, remainders | `u128` |
| Signed skew | `i128` |
| Timestamps, durations, counts, identifiers | `u64` |
| Basis-point configuration | `u32` |

Every product formed on the way to a division is computed in **256-bit**,
regardless of how small its operands look. This is the contract for the two
helpers from §6:

```text
mul_div_floor(a, b, d):
    require d > 0
    p = widen_256(a) * widen_256(b)
    q = p / d                      # truncating, exact in 256-bit
    require q fits the declared result width
    return narrow_128(q)

mul_div_ceil(a, b, d):
    as above with q = (p + d - 1) / d
```

Both take non-negative operands. The one signed quantity, the skew of §3.4.1,
is computed over its magnitude and has its sign applied afterwards.

Every addition, subtraction, and standalone multiplication outside these
helpers is checked and errors on overflow. An overflow is an unexpected
failure under §8.9: it reverts, it is never a terminal business outcome, and
no clamp or saturating operation may absorb it.

A uniform 256-bit product is not paranoia. LP share minting forms

```text
deposit_assets * (share_supply + SHARE_SCALE)
1e16 * 1e22 = 1e38
```

which is at the edge of `u128` and survives today's limits only by a margin
small enough that a single parameter change could remove it. Computing every
product in 256-bit and checking the narrowed quotient removes the whole class
of question, and the narrowing check is what turns a would-be silent wrap
into a revert.

One validation bound exists to keep time-scaled quantities bounded, and is
part of the arithmetic contract rather than economic policy:

```text
min_position_lifetime <= 86,400
```

#### 2.1.3 Conformance vectors

The borrow curve of §6.14, at the initial rate parameters:

| Utilization (bps) | `u` | `u^2` | `current_borrow_rate` |
|---|---|---|---|
| `0` | `0` | `0` | `2500000000000000` |
| `2500` | `25000000000000` | `6250000000000` | `4062500000000000` |
| `5000` | `50000000000000` | `25000000000000` | `8750000000000000` |
| `7500` | `75000000000000` | `56250000000000` | `16562500000000000` |
| `8500` | `85000000000000` | `72250000000000` | `20562500000000000` |
| `10000` | `100000000000000` | `100000000000000` | `27500000000000000` |

The rate column is `base_borrow_rate_bps_day * INDEX_PRECISION +
max_variable_borrow_bps_day * mul_div_floor(u, u, INDEX_PRECISION)`, so it
reads as bps per day at `INDEX_PRECISION`: `25` at zero utilization, `87.5` at
half, `205.625` at the `8,500` bps capacity limit, and `275` at full. The
`87.5` figure is the one §3.10, §11.4, and §11.8 use, and this table is where
it comes from.

Every entry is exact. `u` is a utilization in basis points scaled to
`INDEX_PRECISION`, so it is a multiple of `1e10` and its square is a multiple
of `1e6` — the division by `INDEX_PRECISION` has no remainder at any reachable
utilization. A test may assert these values exactly.

The funding curve of §3.4.2, at `max_funding_rate_bps_day = 80`:

| Long size | Short size | `skew` | `funding_rate` | Payer |
|---|---|---|---|---|
| `100` | `100` | `0` | `0` | none |
| `75` | `25` | `50000000000000` | `2000000000000000` | long |
| `25` | `75` | `-50000000000000` | `2000000000000000` | short |
| `100` | `0` | `100000000000000` | `8000000000000000` | long |

The rate reads as bps per day at `INDEX_PRECISION`: `20` at a skew of one
half and `80` on a one-sided book.

### 2.2 Physical vault cash

Physical vault cash is the collateral-token balance actually held by the
vault:

```text
physical_cash = collateral_token_balance_of_vault
```

This token balance is the sole authority for how much cash exists. The system
does not maintain a second authoritative vault-balance counter because such a
counter could drift after rounding, direct token transfers, or unusual but
valid balance changes.

Accounting records describe who owns portions of this cash; they do not create
additional cash. A transfer into or out of the vault must change the physical
balance and the corresponding ownership label atomically.

An unexpected direct transfer into the vault has no non-LP ownership label and
therefore belongs to LPs. If explicit claims exceed physical cash, the
difference is an observable vault shortfall rather than a hidden negative
balance.

### 2.3 LP equity

LPs own the residual cash after every explicit non-LP claim has been removed:

```text
cash_lp_equity = max(physical_cash - non_lp_claims, 0)
```

Cash LP equity is not what an LP share is worth. Open positions hold value
that moves to or from LPs when they settle: profit the vault owes, and loss,
funding and borrow that traders owe. The marked value counts all of it, at
what a settlement at the current price would move, and one figure prices both
deposits and withdrawals:

```text
marked_vault_nav = max(cash_lp_equity + sum(side_value), 0)
```

`side_value` is derived for each side of every market with open exposure,
from stored aggregates and the current price, never from a walk over
positions (§4.1):

```text
profit      = max(payable_pnl(raw_side_pnl), 0)     # §2.8: after the hard-cap factor
loss        = max(-raw_side_pnl, 0)

funding_due = floor(
    (size_open_interest * own_side_pays_index - funding_snapshot_sum)
    / INDEX_PRECISION
)
borrow_due  = floor(
    (risk_units * borrow_index - borrow_snapshot_sum)
    / INDEX_PRECISION
)

# §3.8 collects funding, then loss, then borrow, from the side's collateral
# and the profit credited to it.
collectible      = min(
    funding_due + loss + borrow_due,
    stored_collateral_total + profit
)
borrow_collected = min(borrow_due, max(collectible - funding_due - loss, 0))
protocol_borrow  = borrow_collected
    - floor(borrow_collected * borrow_lp_revenue_share_bps / BPS)

# §3.2's nominal closing fee on the side's net profit.
lp_closing_fee   = floor(
    ceil(profit * close_pnl_fee_bps / BPS)
    * fee_lp_revenue_share_bps / BPS
)

side_value = collectible - protocol_borrow + lp_closing_fee - profit
```

`funding_snapshot_sum` and `borrow_snapshot_sum` are side aggregates (§5.4):
the sum over the side's positions of `size × funding_paid_snapshot` and of
`risk_units × borrow_index_snapshot`. The side total times the current index,
less that sum, is exactly the funding and borrow its positions have accrued
and not yet paid (§4.4). A negative difference, which only a defect in a sum
could produce, counts as zero (§6.13.1). Funding owed *to* a side needs no
term: it became an explicit non-LP claim when it accrued (§3.4) and is already
outside `cash_lp_equity`.

Each side figure is below the sum of its positions' rounded amounts by less
than one unit per position (§4.4). The share conversions of §7.17 floor
against the LP who moves, in both directions.

#### 2.3.1 Why one price, counting both directions

Every LP deposit and withdrawal is a trade between the LP who moves and the
LPs who stay. If the price is below what a share is worth, a depositor takes
value from those who stay and a withdrawer leaves value behind for them. If
it is above, the reverse. **No direction of error is conservative.** An
understated price is exploited from one side of that trade and an overstated
one from the other, so a pricing rule is judged by two things only: how large
its error can be, and what it costs someone to create that error.

Counting everything a settlement would move makes the price continuous across
settlement. Closing, decreasing or liquidating a solvent position moves value
between labels the price had already counted, so the share price does not
change (§9.17). A price that does not move when a position settles gives
nothing to an LP request timed around one, whoever chooses the timing. §2.3.2
lists every case in which side totals fall short of that.

#### 2.3.2 What side aggregates cannot see

The exact value is a sum over positions of
`min(dues_i + loss_i, collateral_i + profit_i) − profit_i` and the fee terms.
Side totals give the same number except in the four cases below. Each is
bounded, and none can be produced at will without cost.

1. **A position past bankruptcy.** Capping a side's summed dues by its summed
   collateral treats every position's collateral as available to cover every
   other position's loss. A side holding one healthy position with `$100` of
   collateral and one failing position with `$10` of collateral against a
   `$500` loss counts `$110` when only `$10` can be collected. The marked
   value is then too high by the failing position's shortfall, and falls by
   it when the position is liquidated. Where a whole side is past bankruptcy
   there is no neighbour to borrow from and the side figure is exact, except
   that it leaves out funding owed *to* those positions, which a settlement
   credits to them before it collects: too low by at most that amount. This needs a position whose
   loss and dues exceed its own collateral, and a position becomes
   liquidatable when its effective collateral reaches the maintenance
   requirement (§6.15), long before that. The error therefore exists only
   while the price has crossed the whole maintenance buffer and a liquidation
   that any account may perform, for a reward, has not been performed. Whoever
   holds such a position has already lost its entire collateral.
2. **A side holding both winners and losers.** The closing fee is charged on
   each winning position's profit, and the side total sees only the net. The
   marked value is too low by at most
   `close_pnl_fee_bps × fee_lp_revenue_share_bps × min(winners' profit, losers' loss)`
   on that side.
3. **A closing fee that is not charged.** Liquidation and ADL charge none,
   and §3.2 caps it per position at what the senior items leave. The
   marked value includes the LP share of a fee that such a close then does
   not collect, and falls by that amount when it happens. No LP request
   settles while a side is in `ADL` or `HardCap` (§7.17), which is when
   forced deleveraging runs.
4. **The hard cap.** §2.8 decides the hard cap on a side's net profit and,
   once it latches, pays every winner its profit times one stored factor.
   Side totals hold the net, not the winners' and losers' amounts behind it,
   so the marked value is wrong at both edges of that state and inside it:
   - *Entering.* While a side's losers hold its net profit under the cap, its
     winners are counted in full. When a loser leaves the side, by close or
     liquidation, the cap can latch, and LPs then owe the winners less. The
     marked value rises by `winners' profit × (1 − factor)`, which is at most
     the winners' profit less the cap.
   - *Inside.* The factor is applied to the net, so the losses the net has
     absorbed are reduced with it. The marked value is too low by
     `(1 − factor) × losers' loss` on that side.
   - *Leaving.* When the side's profit falls back under the cap, or LP
     equity rises above it, the factor returns to one and the marked value
     falls by `(1 − factor) ×` the profit still open on the side.

   This is the hard cap's own discontinuity and not an approximation of it:
   what LPs owe a capped side depends on the order in which its positions
   settle, so no single figure is right across the latch. It cannot be
   produced at will. A side reaches it only when its profit passes
   `hard_cap_pnl_factor_bps` of cash LP equity, a side stops taking new
   exposure at `ADL` before that, and the entering case needs other traders'
   winners opened below the entry price of a loser that is still open.
   No LP request, deposit or withdrawal, settles while any side is in `ADL`
   or `HardCap` (§7.17), so the inside and leaving errors price nothing. What
   remains is the entering case: a request settled before the latch.

The marked value counts a side's profit in full even where it exceeds cash LP
equity, although §3.9 pays no more than that equity. A side's profit reaches
the hard cap long before, where no LP request settles, and a deposit is
also refused once the marked value falls below `min_deposit_nav_factor_bps`
of cash LP equity (§7.17).

#### 2.3.3 Rules considered and rejected

| Rule | Error | What creating it costs |
|---|---|---|
| Count trader profit only; ignore unrealized loss | Too low by every losing side's loss | Nothing. An equal long and short held through a price move produces it without risk. A depositor then buys shares below their worth, and a withdrawer is redeemed below theirs, for the benefit of whoever stays. |
| Count the loss for deposits and ignore it for withdrawals | The same, on withdrawals | The same. The LP who stays collects from the LP who leaves. |
| Leave accrued borrow and funding out until collected | Too low by everything accrued | Nothing. The payer decides when its fees are collected, and deposits just before. |
| **This section's rule** | Too high by the shortfall of an unliquidated bankrupt position; too low by the fee terms of §2.3.2; discontinuous at the hard cap | The whole collateral of the bankrupt position, and a failed liquidation; for the hard cap, a side whose profit has already passed it |

The first rule was adopted once on the argument that a price which cannot
overstate is safe, and the third on the argument that a receivable should not
be counted before it is collected. Both arguments consider one side of the
trade between LPs and neither survives §2.3.1: each replaced an error that
needs a failed liquidation with one that needs nothing.

#### 2.3.4 Free LP capital

A third quantity, free LP capital, measures cash that is not locked as risk
backing:

```text
required_risk_backing = ceil(
    total_risk_units * BPS / risk_capacity_limit_bps
)

free_lp_capital = max(cash_lp_equity - required_risk_backing, 0)
```

Risk backing restricts withdrawals but remains LP property. It is not deducted
from marked vault NAV.

Free capital, utilization (§2.10) and the risk states (§6.16) are measured on
cash LP equity, never on marked NAV. They answer whether cash may leave the
vault and whether a profit can be paid, and an unrealized trader loss or an
uncollected fee can do neither. Marked NAV can exceed cash LP equity while
traders are net losing; a withdrawal is then priced on the higher figure and
limited by the lower one (§7.17).

### 2.4 Position collateral

Stored position collateral is the portion of vault cash currently owned by an
open position. It begins with the collateral left after entry charges and can
then change as the position is touched.

Position collateral increases when the trader adds collateral, when payable
profit is credited, or when receiver funding is moved into the position. It
decreases when the position realizes a loss, pays funding or borrow, pays a
keeper reward, or returns value to the trader.

Most of these changes are ownership-label movements inside one vault balance.
For example, realizing trader profit moves value from LP residual equity to the
position's collateral label; it does not require a token transfer within the
vault. A trader payout removes both the position label and the same amount of
physical cash.

Stored collateral is not a complete live health measure because time-based
obligations and unrealized PnL can change without rewriting the position. Live
health uses effective collateral instead.

### 2.5 Explicit claims and liabilities

Every non-LP ownership claim on vault cash is represented explicitly:

```text
non_lp_claims =
      stored_position_collateral_total
    + pending_receiver_funding_total
    + action_escrow_total
    + protocol_claimable_total
    + unclaimed_payout_total
```

- `stored_position_collateral_total` is the sum of collateral owned by all
  open positions.
- `pending_receiver_funding_total` is funding already guaranteed to receiving
  traders but not yet moved into their positions.
- `action_escrow_total` is collateral committed to pending trader actions but
  not yet converted into position collateral or refunded.
- `protocol_claimable_total` is collected protocol revenue awaiting claim.
- `unclaimed_payout_total` is trader payouts and escrow refunds that could not
  be delivered when they settled and await the owner's claim (§12.1). It equals
  the sum of individual unclaimed payout balances.

Keeper rewards are paid directly from order escrow or position value and do
not accumulate in a keeper reserve. LP revenue has no explicit claim bucket;
leaving collected LP revenue in the residual is what credits LPs.

Funding owed to receivers becomes an explicit claim when it accrues, before its
eventual receiver touches the position. This guarantee can temporarily reduce
cash LP equity before payer funding is collected. If claims exceed cash, the
shortfall is:

```text
vault_shortfall = max(non_lp_claims - physical_cash, 0)
```

### 2.6 Position size and base exposure

Position size is stable USD notional. Base exposure is the quantity of the
underlying asset represented by that notional at execution. Both are stored
because they answer different questions: size is the fee, margin, and funding
base, while base exposure determines directional price PnL.

For execution price `price`:

```text
long_base_exposure  = floor(size * PRICE_PRECISION / price)
short_base_exposure = ceil(size * PRICE_PRECISION / price)
```

Long exposure rounds down and short exposure rounds up so conversion rounding
cannot give the trader free PnL. A market side aggregates both size and base
exposure, allowing market-level PnL and skew to be calculated without reading
individual positions. Skew is measured over size (§3.4.1).

Base is fixed at open from the size and execution price, and a partial
decrease removes it proportionally. A position therefore represents its entry
price without storing it as an accounting authority.

### 2.7 Risk units

Risk units measure how much shared vault capacity a position consumes:

```text
risk_units = floor(
    position_size * market_risk_factor_bps / BPS
)
```

They are the fee base for borrow and the capacity base for the vault. Risk
units depend on position size and the market's configured risk factor. They do
not depend on collateral, leverage, direction, entry price, or later price
movement.

Risk units are not cash and do not represent ownership. They remain fixed while
position size is unchanged and are re-derived from complete resulting position
size after every size mutation. They are not accumulated from independently
rounded size tranches. Long and short risk units are both counted because
offsetting directional exposure still creates liquidation, settlement, and
operational risk.

### 2.8 Raw and payable PnL

Raw PnL is the position's price result before emergency payout limits:

```text
long_raw_pnl  = floor(base_exposure * mark_price / PRICE_PRECISION) - size
short_raw_pnl = size - ceil(base_exposure * mark_price / PRICE_PRECISION)
```

A positive value is trader profit and a negative value is trader loss.
Negative PnL always passes through without a payout reduction.

Payable PnL is the amount the settlement system is permitted to recognize for
the position. For a positive raw PnL, the market side's stored payout factor
is applied:

```text
if raw_pnl <= 0:
    payable_pnl = raw_pnl
else:
    payable_pnl = floor(
        raw_pnl * side_hard_cap_payout_factor / INDEX_PRECISION
    )
```

The stored factor is one whole unless the side is latched in `HardCap`, in
which case it is the value snapshotted when the side entered that state
(§6.5). It is uniform across every profitable position on the side, so no
position's recognized profit depends on when it settles relative to another's.

Recognition is separate from payment. What the vault can actually pay is
additionally limited by cash on hand at the moment of payment:

```text
paid_pnl = min(payable_pnl, cash_lp_equity)
```

That limit belongs to the payment step alone. It is not part of payable PnL,
and therefore not part of effective collateral, margin, or liquidation
eligibility — a position's health does not depend on how much cash the vault
happens to hold.

Fees that use profit as their base use positive payable price PnL, not raw PnL,
funding credits, or stored collateral.

### 2.9 Effective collateral

Effective collateral is the live value used for margin and liquidation checks:

```text
effective_collateral =
      stored_collateral
    + payable_pnl
    + pending_funding_received
    - pending_funding_owed
    - pending_borrow
```

Each pending amount is calculated from current indices without first changing
stored collateral.

`payable_pnl` here is the recognized amount of §2.8 — raw PnL after the side's
stored hard-cap factor — and never the payment-time cash limit. Health is a
property of the position and its market, not of the vault's cash balance at
this instant.

Effective collateral can therefore fall even when the stored collateral field
has not changed. Every health-sensitive action must use this live value after
bringing the relevant indices current. Action-specific charges, such as a
keeper reward, are also included when checking the state that would remain
after that action.

### 2.10 Utilization

Utilization compares the vault's total risk units with its cash LP equity:

```text
if total_risk_units == 0:
    utilization_bps = 0
else if cash_lp_equity == 0:
    utilization_bps = BPS
else:
    utilization_bps = min(
        floor(total_risk_units * BPS / cash_lp_equity),
        BPS
    )
```

This capped value is an input to the borrow-rate curve. The cap prevents the
rate calculation from exceeding its defined domain; it does not authorize the
vault to accept excessive risk.

Every action that adds exposure must separately satisfy the capacity gate:

```text
total_risk_units_after * BPS
    <= cash_lp_equity_after * risk_capacity_limit_bps
```

Per-market size and base-exposure limits can impose additional bounds even when
global capacity remains available.

### 2.11 Rounding rules

Rounding never favours the trader. The consistent direction is:

| Quantity | Direction |
|---|---|
| Long base exposure | Down |
| Short base exposure | Up |
| Long value used for PnL | Down |
| Short buyback value used for PnL | Up |
| Borrow owed | Up |
| Funding owed | Up |
| Funding received | Down |
| Opening fee | Up |
| Closing fee | Up before its cap |
| LP revenue shares | Down |
| LP shares minted for a deposit | Down |
| Assets paid for an LP withdrawal | Down |

When a fee distribution contains rounding residue, explicitly calculated
shares round down and the protocol receives the remainder. This makes the
distribution sum exactly to the amount collected.

For a partial position reduction, remaining base exposure rounds down and the
removed portion receives the difference. Remaining risk units are freshly
derived from resulting size, and the removed risk is the difference from the
old canonical value. A final close removes every residual unit, so repeated
partial decreases cannot strand exposure or risk.

This is a conservation rule, not a direction rule, and the table above does
not apply to it. Removed and remaining base always sum to exactly the
pre-reduction base, so the sub-unit is moved between the portion realized now
and the portion still open, never created. Repeated decreases cannot
accumulate an advantage, because the total is conserved at every step and a
final close removes the remainder exactly.

What protects the vault is the split itself: since `floor(x) + floor(y) <=
floor(x + y)`, valuing two portions separately can only produce less trader
value than valuing the whole position once.

Each pending index amount is rounded **once**, from the index delta over its
window: `ceil(base * delta / INDEX_PRECISION)` for an obligation,
`floor(base * delta / INDEX_PRECISION)` for a credit (§4.4). Rounding the
cumulative value at both ends of a window and subtracting instead —
`floor(size * I_now) - floor(size * I_then)` — can exceed the exact credit by a
whole unit, which is rounding in the trader's favour.

Any negative index delta obtained by subtracting a stored snapshot from a
monotonic index is an invariant violation. A floor or cap must never hide it.
The side figures of §4.4 are the one exception: they value LP shares and
collect nothing, and they count a negative difference as zero so that a defect
in a snapshot sum cannot block an LP settlement (§6.13.1).

### 2.12 Stored and derived values

The system stores a value only when it cannot be reconstructed safely and
efficiently from authoritative state. Stored values include ownership claims,
position and market exposure, cumulative indices, the borrow index remainder,
position index snapshots, order state, risk-state latches, and configuration.

The following values are derived when needed and are not independent sources
of truth:

- physical cash;
- total non-LP claims;
- cash LP equity and vault shortfall;
- marked vault NAV and LP share price;
- required risk backing and free LP capital;
- utilization and the next borrow rate;
- raw and payable PnL;
- effective collateral;
- pending borrow and funding; and
- opening, closing, and keeper charges for the current action.

Aggregate counters are stored only to make bounded accounting possible. Each
aggregate must equal the sum of the records it represents, and every mutation
must update the individual record and its aggregate in the same atomic
operation.

## 3. Fees and rewards

The protocol has four economic mechanisms: opening and closing fees collect
revenue, borrow charges for vault capacity over time, funding rewards exposure
that balances the market, and fixed keeper rewards pay for execution work.
These mechanisms remain separate because they price different things.

From the trader's perspective, the signed funding term is funding owed minus
funding received:

```text
entry_deductions = opening_fee + applicable entry keeper reward

settlement_deductions =
      borrow_fee
    + funding_owed
    - funding_received
    + keeper_action_reward
    + closing_fee
```

The actual settlement result also includes positive or negative payable price
PnL. A funding credit can exceed the other deductions and make the net fee for
a position negative.

### 3.1 Opening fee

The opening fee charges for newly added position size:

```text
opening_fee = ceil(added_size * open_fee_bps / BPS)
```

The rate is configured per market and has an initial default of zero:

```text
open_fee_bps = 0
```

An open applies the fee to the complete new size. Adding collateral does not
pay an opening fee. The fee has no skew tier and no separate leverage
multiplier.

For an initial entry, the trader submits one collateral amount. The fee is
deducted from that amount rather than transferred on top:

```text
net_collateral_added = submitted_collateral - opening_fee
```


For a delayed entry, the opening fee is calculated during settlement but is
collected only if the position is successfully created. The post-fee,
post-keeper-reward collateral must pass every minimum-collateral, initial
margin, health, and capacity check. A failed or expired entry charges no
opening fee.

Opening-fee revenue is shared by LPs and the protocol as defined in §3.7. Keepers receive no share of it.

### 3.2 Closing fee

The closing fee applies only when an action removes exposure and realizes
positive payable price PnL. It is a share of that profit and nothing else: it
has no size-based component and no market-skew component, so a close that
made no price profit pays no closing fee.

The initial per-market rate is:

```text
close_pnl_fee_bps = 1,000   # 10% of payable realized price PnL
```

A voluntary full close, partial decrease, take-profit, or stop-loss can pay the
fee. Liquidation and ADL never pay it. Funding, borrow, and keeper rewards are
separate obligations whether or not a closing fee is collected.

#### 3.2.2 Profit share

```text
if payable_price_pnl <= 0:
    nominal_closing_fee = 0
else:
    nominal_closing_fee = ceil(
        payable_price_pnl * close_pnl_fee_bps / BPS
    )
```

The base is price PnL after any hard-cap payout factor. It is not reduced
again by the payment-time cash limit, which applies to the transfer rather
than to the amount recognized.

Funding received does not create eligibility for a closing fee, and neither
stored collateral nor added collateral is part of this fee base. Because
`close_pnl_fee_bps <= BPS`, the nominal fee never exceeds the price profit it
is taken from.

#### 3.2.3 Profit cap

Funding, borrow, and the applicable keeper reward are senior to the closing
fee. The closing fee may consume only profit remaining from the current
settlement after those items:

```text
profit_after_senior_items = max(
    0,
      payable_price_pnl
    + funding_received
    - funding_owed
    - borrow_fee
    - keeper_reward
)

closing_fee = min(
    nominal_closing_fee,
    profit_after_senior_items
)
```

Funding received offsets senior obligations before those obligations reduce
eligible price profit; it never increases the fee above `nominal_closing_fee`,
which is itself bounded by payable price PnL. Under this source-attribution rule,
the fee remains a debit from price profit rather than from the funding credit.
This cap protects the position's pre-existing collateral. If the nominal
closing fee is `$50` but senior settlement items leave only `$20` of current
settlement profit, the collected closing fee is `$20`. The unpaid `$30` is
waived. It is not a receivable and never becomes bad debt.

#### 3.2.4 Partial decreases

A partial decrease uses only the payable price PnL realized by the removed
portion:

```text
nominal_closing_fee = ceil(positive_payable_pnl_removed * close_pnl_fee_bps / BPS)
```

The same senior-item cap then applies. No closing fee is calculated from the
unrealized PnL of the exposure that remains open. Collected revenue is
distributed immediately; no part of the fee remains attached to the surviving
position.

### 3.3 Borrow fee

Borrow is rent for consuming LP-backed risk capacity. Every open position pays
it on risk units, regardless of direction, leverage, collateral, entry price,
or whether the position is profitable:

```text
pending_borrow = ceil(
    risk_units * (current_borrow_index - borrow_index_snapshot)
    / INDEX_PRECISION
)
```

`borrow_index_snapshot` is the global borrow index at the start of the
position's current borrow window. A negative index delta is an invariant
violation and must be rejected. There is no minimum charge: a position pays
for exactly the time it was open.

Borrow revenue is collected only to the extent the position can pay it. The
collected amount is distributed 90% to LPs and 10% to the protocol by default.
It never pays a keeper.

#### 3.3.1 Utilization-based rate

The vault has one global borrow rate shared by all markets. Its rate increases
as aggregate risk consumes LP cash equity:

```text
u = utilization_bps / BPS

borrow_rate_bps_day =
      base_borrow_rate_bps_day
    + max_variable_borrow_bps_day * u^2
```

Initial global defaults are:

```text
base_borrow_rate_bps_day    = 25
max_variable_borrow_bps_day = 250
```

The square is fixed, not configured. A configurable exponent would be a
governance dial over the curve's shape, and its cost is paid on every single
action: the rate is refreshed after every mutation that moves risk units or LP
equity (§6.14), and a general power needs roughly a hundred rounds of
fixed-point iteration where a square needs one multiplication. The shape a
square gives — cheap while utilization is low, steep as it approaches the
capacity limit — is the shape this curve is for, and the two rate parameters
remain configurable for its height.

The configured rate is expressed on risk units. With a 10% market risk factor,
a rate of 25 bps per day on risk units feels like 2.5 bps per day on position
notional.

The rate is piecewise constant between state changes. Time already elapsed is
always accrued with the previously stored rate. A mutation that changes risk
units or LP cash equity refreshes the rate only for future time.

#### 3.3.3 Borrow-window resets

An open starts the first borrow window. Every partial decrease
settles the old window for the complete position and starts a new one:

```text
1. Accrue the global borrow index using the old rate.
2. Calculate pending borrow from the index delta.
3. Deduct that full amount from existing stored position collateral.
4. Apply the size mutation and update total risk units.
5. Refresh the global borrow rate from the resulting vault state.
6. Set the position's borrow snapshot to the current index.
```

The previous window carries nothing into the new one.

A collateral-only addition does not settle borrow or retake the borrow
snapshot because it does not change exposure. A full close, liquidation, or
ADL settles the current window but creates no replacement window.

A voluntary size mutation cannot leave an underfunded position open. If its
existing collateral cannot cover the completed borrow window and other senior
obligations, the action is rejected and the position must be liquidated.

### 3.4 Funding

Funding prices directional imbalance. The side of a market with more open
interest pays a rate on its size; the side with less earns the same rate on
its size; LPs, who are the counterparty for the part no trader offsets, keep
the difference.

Funding is not protocol revenue. It uses position size as its fee base, can be
paid or received, and is the only signed fee component from the trader's point
of view. Because both sides see one rate per unit of size, a position on the
lighter side can be quoted a daily amount it is paid for staying open.

#### 3.4.1 Signed skew

The skew of a market is calculated from long and short size open interest:

```text
if long_size + short_size == 0:
    signed_skew = 0
else:
    magnitude = floor(
        abs(long_size - short_size) * INDEX_PRECISION
        / (long_size + short_size)
    )
    signed_skew = magnitude with the sign of (long_size - short_size)
```

Positive skew means long size dominates; negative skew means short size
dominates. Size is used rather than base exposure so that the paying side is
always the side with at least as much of the funding base as the receiving
side (§9.4).

#### 3.4.2 Rate

The rate is quadratic in the skew:

```text
funding_rate = floor(
    floor(max_funding_rate_bps_day * INDEX_PRECISION
          * abs(signed_skew) / INDEX_PRECISION)
    * abs(signed_skew) / INDEX_PRECISION
)
```

`funding_rate` is in basis points per day at `INDEX_PRECISION`. The initial
per-market maximum is 80 bps per day. Mild imbalance is therefore cheap, while
a severely one-sided book becomes expensive quickly; a one-sided book pays
the maximum.

#### 3.4.3 Payer determination

```text
funding_rate == 0  => no funding accrues
signed_skew > 0    => longs pay, shorts earn
signed_skew < 0    => shorts pay, longs earn
```

The rate has no memory. It depends only on the open interest that stands now,
and open interest changes only inside an operation that first brings funding
current (§4.9). The rate is therefore constant over every accrual interval,
and `rate * elapsed` is exact: no interval is ever split, and a change of
paying side takes effect from the operation that caused it.

#### 3.4.4 What each side pays and earns

One cumulative index per paying side records the funding accrued per unit of
size. At the position boundary each amount is rounded once from its index
delta since the position's snapshot:

```text
funding_owed = ceil(
    size * own_side_pays_index_delta / INDEX_PRECISION
)

funding_received = floor(
    size * other_side_pays_index_delta / INDEX_PRECISION
)
```

Receiver credits round down and payer obligations round up. A position that
was on the paying side for part of its life and the earning side for the rest
has both amounts.

The amount owed to the earning side is guaranteed when it accrues. It
immediately becomes an explicit vault liability (§2.5), taken from LP residual
equity. Everything the paying side then pays is LP equity when collected: the
part that matches the liability restores what was set aside, and the part
beyond it — the paying side's excess size at the same rate — is what LPs keep.
Funding never creates protocol or keeper revenue.

### 3.5 Fixed keeper rewards

Keeper rewards pay for discrete execution work. Each action has an independent
fixed cash amount:

```text
keeper_open_reward
keeper_decrease_reward
keeper_close_reward
keeper_tp_reward
keeper_sl_reward
keeper_limit_order_reward
keeper_expiry_reward
keeper_liquidation_reward
keeper_adl_reward
keeper_lp_resolve_reward
```

Every initial value is:

```text
2,500,000  # $0.25 at PRICE_PRECISION
```

Only the reward corresponding to the executed action is paid. Rewards do not
stack because an action also happened to originate from an order. A successful
settlement call processes one action and pays at most one keeper reward.

The reward is an execution cost, not protocol revenue. It is transferred to
the keeper rather than accumulated in a reserve or shared with LPs or the
protocol.

Three kinds of payment are capped at what their source holds and complete
anyway: the failure reward on a position action (§7.0),
`keeper_liquidation_reward` (§9.10), and the reward of a **terminal exit** — a
voluntary close, take-profit, stop-loss, or ADL — which is capped at the
position's stored collateral once its profit has been credited. Each pays for
an action that must not be blocked by its own cost.

The terminal-exit cap exists because health and payment measure profit
differently. Effective collateral counts payable profit in full (§2.9), while
settlement credits it only up to cash LP equity (§2.8). A healthy winner whose
stored collateral has been worn down by funding and borrow can therefore reach
the reward step with less stored collateral than the reward, in a vault that
cannot pay its profit. Requiring the reward in full reverted every exit of
that position while it was too healthy to liquidate.

The reward of a surviving action — a partial decrease — is required in
full: their preflights guarantee it, and a surviving settlement that cannot
pay for itself takes the expected-failure path instead. Of the capped
payments, only the liquidation reward may draw on LP equity, and only as far as
that equity reaches.

#### 3.5.1 Open execution

A successful market-open execution pays `keeper_open_reward` from entry-order
escrow. The opening fee and reward are both removed before the remainder
becomes position collateral.

An eligible market-open attempt that terminates because of an expected failure
still pays this reward from escrow, refunds the remainder, and charges no
opening fee. An ineligible call or reverted transaction pays nothing.

#### 3.5.2 Increase execution

*Removed in `b42e5fe`* together with position increase; there is no increase keeper reward.

#### 3.5.3 Decrease execution

A successful voluntary partial decrease pays `keeper_decrease_reward` from
position collateral. The reward is senior to any closing fee and reduces the
current settlement profit available to that fee.

#### 3.5.4 Close execution

A successful voluntary full close pays `keeper_close_reward` from position
value before the closing fee.

#### 3.5.5 Take-profit execution

A take-profit execution pays `keeper_tp_reward` from position collateral. It
does not also pay the decrease or close reward. Its profitable exposure removal
can pay the normal closing fee after the keeper reward and other senior items.

#### 3.5.6 Stop-loss execution

A stop-loss execution pays `keeper_sl_reward` from position collateral. It
does not also pay the decrease or close reward. A stop-loss that realizes no
positive payable price PnL pays no closing fee.

#### 3.5.7 Limit-order execution

A successful limit-entry execution pays `keeper_limit_order_reward` from order
escrow. An eligible triggered attempt that reaches a terminal expected failure
also pays it, refunds the remaining escrow, and charges no opening fee.

A trigger check that has not crossed the limit is not an execution attempt. The
order remains pending and no reward is paid. Owner cancellation pays no keeper
reward.

#### 3.5.8 Expiry cleanup

Cleanup of an expired order is open to any account and pays `keeper_expiry_reward` from
the order's escrow and refunds the remainder to the owner. Entry-order creation
must ensure the committed collateral can fund this reward.

#### 3.5.9 Liquidation

Liquidation pays `keeper_liquidation_reward` from the position's remaining
value. The liquidation threshold preserves at least the larger of maintenance
margin and the fixed reward during ordinary price movement:

```text
maintenance_margin = ceil(
    position_size * maintenance_margin_bps / BPS
)

liquidation_threshold = max(
    maintenance_margin,
    keeper_liquidation_reward
)

liquidatable = effective_collateral <= liquidation_threshold
```

The global minimum collateral must be greater than the configured liquidation
reward. With the initial defaults, minimum collateral is `$1.00` and the reward
is `$0.25`.

A price gap can jump past the reserved value. The position's remaining
collateral pays what it can and LP residual equity covers the rest, so in
every ordinary case the keeper receives the full fixed reward. When LP equity
is itself exhausted the payment is capped at what exists and the liquidation
still completes; removing the risk always outranks paying for the removal.
Liquidation pays no closing fee.

#### 3.5.10 Automatic deleveraging

ADL pays `keeper_adl_reward` from the affected position's payable profit or
stored collateral. It does not also pay a close or liquidation reward. ADL
pays no closing fee because it is a forced vault-safety action rather than a
voluntary trade.

### 3.6 Referral rewards

*Removed in `5fad1d6`.* There is no referral program. Opening and closing fee revenue splits between LPs and the protocol only (§3.7).

### 3.7 Fee revenue distribution

Opening and closing fees use the same distribution:

```text
lp_revenue = floor(
    collected_fee * fee_lp_revenue_share_bps / BPS
)

protocol_revenue = collected_fee - lp_revenue
```

Initial defaults give LPs 90% and the protocol 10% plus rounding residue.
Keepers receive no share.

Borrow revenue uses a separate split:

```text
borrow_lp_revenue = floor(
    collected_borrow * borrow_lp_revenue_share_bps / BPS
)

borrow_protocol_revenue =
    collected_borrow - borrow_lp_revenue
```

Its initial values are 90% to LPs and 10% to the protocol. It has no keeper
share.

LP revenue remains in residual cash LP equity. Protocol revenue increases its
explicit claim total. All shares are calculated from the
amount actually collected, never from a nominal fee that the position could
not pay.

### 3.8 Settlement waterfall

Settlement uses a fixed priority so a shortfall always reaches the least
protected claim first. Positive funding and payable profit are credited before
charges are collected. Funding owed is collected first among the charges
because the part of it owed to the other side was guaranteed when it accrued.

For a decrease, close, take-profit, or stop-loss, the economic order is:

```text
0. Credit funding received.
1. Credit positive payable price PnL, if any.
2. Collect funding owed.
3. Apply negative payable price PnL, if any.
4. Collect the completed borrow window.
5. Pay the fixed keeper reward.
6. Collect the closing fee from remaining current settlement profit only.
7. Leave residual value in the surviving position or pay it to the trader.
```

On a decrease that leaves a position open, previously accrued
funding and the completed borrow window are capitalized against existing stored
collateral before the new exposure state begins. The closing-fee profit cap
still subtracts those senior items when determining how much current realized
profit is eligible, so the closing fee cannot indirectly replace collateral
used to pay them.

A partial action must satisfy every senior obligation and leave the surviving
position healthy. It cannot leave unpaid debt attached to a retaken index
snapshot. A full forced settlement may exhaust all position value and report a
shortfall.

Entry settlement uses a separate escrow distribution:

```text
successful entry:
    escrow
    - keeper action reward
    - opening fee
    = initial position collateral

terminal expected failure:
    escrow
    - keeper action reward
    = owner refund
```

The opening fee is distributed only on success.

### 3.9 Bad debt and the LP backstop

Bad debt exists when a full forced settlement has insufficient position value
to satisfy losses and protected obligations. The system reports the shortfall
explicitly and removes the position; it does not leave a negative-collateral
position open.

LPs are the residual backstop. In particular, LP equity absorbs:

- trader profit paid by the vault;
- negative position equity that remains after collateral is exhausted;
- funding guaranteed to receivers that the paying position could not pay;
- a liquidation reward after a price gap, to the extent LP equity exists; and
- accounting residue assigned to the vault residual.

Uncollected borrow, and uncollected funding beyond what was guaranteed to
receivers, are not recorded as earned revenue. They are forgone revenue
rather than additional cash debt. An uncollectible
closing fee is waived by definition. Protocol claims are created
only from fees actually collected.

Borrow and funding that a side's collateral can still pay are counted in the
LP share price as they accrue (§2.3). That is a valuation of what settlement
would move, capped by the collateral behind it, and not a revenue record:
nothing is distributed, and no protocol claim exists, until the amount is
collected.

This backstop does not let an ordinary action bypass liquidation. Once a
position is liquidatable, voluntary decrease, close, TP, and SL
settlement yield to the forced liquidation path. The LP backstop exists for
forced settlement and unavoidable price gaps, not as optional financing for a
voluntary action.

### 3.10 Fee examples

The examples use seven-decimal cash precision and initial parameter values.

#### Example A: successful open

A trader submits `$5,100` collateral for a `$100,000` market position. The
opening-fee rate is initially zero and the open keeper reward is `$0.25`:

```text
opening_fee                = $0.00
keeper_open_reward         = $0.25
initial_position_collateral = $5,099.75
```

If the opening-fee rate were later configured to 5 bps, the same open would
pay `$50` and begin with `$5,049.75` of position collateral.

#### Example D: a profitable close

A `$100,000` position closes with `$2,000` of payable price profit and no
senior items for this simplified example:

```text
closing_fee           = $2,000 * 10% = $200
price profit retained = $1,800
```

A `$30` win pays `$3`. If the position closes at a loss, or exactly flat, the
closing fee is zero.

#### Example E: senior items reduce the closing fee

A position has `$600` of payable price profit and therefore a `$60` nominal
closing fee. Funding, borrow, and the keeper reward consume `$580` of the
current settlement profit:

```text
profit_after_senior_items = $20
closing_fee = min($60, $20) = $20
profit retained after all items            $0
```

The remaining `$40` of nominal closing fee is waived; stored collateral is not
used to collect it.

#### Example G: funding

A market has `$400,000` of long size and `$100,000` of short size. Its skew is
`0.6`. With an 80-bps maximum, the quadratic rate is 28.8 bps per day. Longs
pay it and shorts earn it:

```text
longs pay          $400,000 * 0.288% = $1,152 per day
shorts earn        $100,000 * 0.288% = $288 per day
LPs keep           $864 per day
to protocol        $0
to keepers         $0
```

A `$10,000` short in this market is paid `$28.80` per day for as long as the
open interest stands as it is.

## 4. Index and checkpoint system

Borrow and funding accrue continuously in economic terms, but the protocol
cannot update every open position every second. Cumulative indices convert that
unbounded task into constant work: time advances one global borrow accumulator
and two funding accumulators for the affected market, while each position
stores only the accumulator values from its last accounting boundary.

### 4.1 Why indices are necessary

Without indices, collecting one hour of borrow or funding would require finding
and updating every position that was open during that hour. That would make the
cost of an action grow with the number of traders and would eventually make
settlement impossible.

An index instead stores cumulative fee per unit of a stable fee base:

```text
borrow index base   = position risk units
funding index base  = position size
```

A position's pending amount is the current cumulative index value for its fee
base minus the debt value recorded at its previous boundary. Opening,
decreasing, and settling one position therefore remain independent
of the total number of positions.

Indices also separate time from mutation. First, the index advances for the
elapsed interval using the state and rate that existed during that interval.
Only afterward can a position action change exposure, utilization, skew, or a
future rate.

### 4.2 Global borrow index

The vault stores one global borrow index shared by every market:

```text
borrow_index
borrow_index_remainder
current_borrow_rate
last_global_checkpoint
```

`borrow_index` is cumulative borrow per risk unit at `INDEX_PRECISION`.
`current_borrow_rate` is the utilization-derived bps-per-day rate multiplied by
`INDEX_PRECISION`. The rate remains constant until the next state change that
refreshes it.

For elapsed time `dt`:

```text
denominator = BPS * SECONDS_PER_DAY

numerator =
    current_borrow_rate * dt
    + borrow_index_remainder

borrow_index_delta     = floor(numerator / denominator)
borrow_index_remainder = numerator % denominator
borrow_index          += borrow_index_delta
```

The index contains the complete sequence of historical rates. A position does
not need to know when utilization changed; subtracting its baseline captures
all intervals since that baseline was recorded.

The global index and timestamp are never reset, including when no positions
are open. Their monotonic lifetime avoids special cases for positions opened
after an empty period.

### 4.3 Per-market funding indices

Funding depends on one market's open interest, so each market has its own
indices. Each side can pay in one interval and earn in another. The market
therefore stores one cumulative index for each paying side:

| Index | Meaning |
|---|---|
| `long_pays_index` | Funding per unit of size owed by longs and earned by shorts |
| `short_pays_index` | Funding per unit of size owed by shorts and earned by longs |

Both are cumulative fee per unit of position size at `INDEX_PRECISION`. They
only increase. A change of paying side advances the other index; it never
decreases or rewinds either one.

The market also stores:

```text
pending_receiver_funding
last_funding_checkpoint
current_payer_side
current_payer_rate
```

The displayed payer side and rate describe the open interest as it stands
after the latest operation that changed it, and are the rate at which funding
accrues until the next one. Accrued obligations come from the cumulative
indices, never from these display fields.

### 4.4 Position index snapshots

Each position stores three index snapshots — the value of each cumulative index
that applies to it, taken at its last accounting boundary:

```text
borrow_index_snapshot   = borrow_index
funding_paid_snapshot   = the index its own side pays on
funding_earned_snapshot = the index the other side pays on
```

For a long these are `long_pays_index` and `short_pays_index`; for a short,
the reverse.

A pending amount is the index delta since the snapshot, applied to the
position's fee base and rounded **once**, in the direction §2.11 gives it:

```text
pending_funding_owed = ceil(
    position_size
    * (current_own_side_pays_index - funding_paid_snapshot)
    / INDEX_PRECISION
)

pending_funding_received = floor(
    position_size
    * (current_other_side_pays_index - funding_earned_snapshot)
    / INDEX_PRECISION
)

pending_borrow = ceil(
    position_risk_units
    * (current_borrow_index - borrow_index_snapshot)
    / INDEX_PRECISION
)
```

The index deltas are checked before any rounding or cap is applied. A
negative delta means an index decreased or a snapshot was corrupted and is
always an invariant violation.

Each side also stores the sum of its positions' snapshot terms:

```text
side.funding_snapshot_sum = sum(position_size       * funding_paid_snapshot)
side.borrow_snapshot_sum  = sum(position_risk_units * borrow_index_snapshot)
```

They make the side's accrued, uncollected dues a difference of two products,
with no walk over positions and nothing written when an index advances:

```text
side_funding_due = floor(
    (side.size_open_interest * own_side_pays_index - side.funding_snapshot_sum)
    / INDEX_PRECISION
)
side_borrow_due = floor(
    (side.risk_units * borrow_index - side.borrow_snapshot_sum)
    / INDEX_PRECISION
)
```

The products are exact integers, so each sum equals its positions' terms
exactly (§9.7), and the side figure is below the sum of the positions'
rounded-up pending amounts by less than one unit per position. A negative
difference counts as zero (§2.11). §2.3 uses these figures to value LP shares.
A position's terms leave the sums before a settlement changes its size, risk
units or snapshots, and return afterwards
with the new values if the position survives (§6.13).

The snapshot is an index, not a rounded monetary value, and that is
load-bearing. Storing `floor(size * index)` at the boundary and computing a
credit as `floor(size * index_now) - floor(size * index_then)` would let a
difference of two floors exceed the exact share by a whole unit per window, so
the sum of receiver credits could outrun the guaranteed liability that backs
them, and §9.4's sufficiency check — a `require` — could revert a receiver's
close or liquidation. Rounding once from the delta makes every credit at most
its exact share and every obligation at least its exact charge.

### 4.5 Accrual remainders

The global borrow index carries the remainder of its rate-to-index division:

```text
total     = new_numerator + previous_remainder
quotient  = floor(total / divisor)
remainder = total % divisor
```

The quotient advances the index and the remainder is stored for the next
checkpoint, so many short checkpoints produce the same borrow index as one
long checkpoint.

Funding carries no remainder. Each funding checkpoint floors its index delta
once, discarding less than one index unit — `10^-14` of the size it applies
to — and rounds the receivers' aggregate liability up by less than one cash
unit (§6.2). Both errors are bounded per checkpoint, are not controllable to
anyone's profit, and fall on the same side every time: the paying side is
charged slightly less, and the liability set aside for receivers is never
smaller than the credits drawn against it (§9.4).

### 4.7 Global checkpoint

A global checkpoint advances the borrow index from `last_global_checkpoint` to
a given timestamp, using `current_borrow_rate` for the whole elapsed interval
and carrying the division remainder. `accrue_global_borrow` in §6.1 is the
operation.

It never derives a new rate. Past time is accounted for with the rate already
stored for that interval; refreshing the rate is a separate final step after
every mutation that can change utilization (§6.14). Reversing that order would
reprice history.

Calling it twice at the same timestamp does nothing the second time, and the
clock does not stop for a pause: the next checkpoint includes all elapsed
wall-clock time while positions remained open.

### 4.8 Market checkpoint

A market checkpoint advances one market's funding state to a given timestamp.
`accrue_market_funding` in §6.2 is the operation.

It reads the paying side and rate from the open interest that stood over the
whole interval, converts `rate * elapsed` into an index delta, and adds that
delta to the paying side's index. It then recognizes what the earning side is
owed for the interval — the delta applied to that side's aggregate size — as
an explicit liability. Recognizing that liability changes non-LP claims and
therefore cash LP equity, which is why the global borrow rate is refreshed
after the enclosing action rather than inside the checkpoint.

The timestamp advances even when no funding accrued — when the book is
balanced or empty.

### 4.9 Checkpoint and mutation order

Every state-changing action follows one time boundary:

```text
1. Read one authoritative action timestamp.
2. Checkpoint the global borrow index to that timestamp.
3. Checkpoint every affected market to the same timestamp.
4. Calculate the affected position's old pending obligations.
5. Apply the action's settlement waterfall, exposure changes, and claim changes.
6. Update position, market-side, market, and global aggregates together.
7. Refresh the market's funding rate, display, and risk state from the
   resulting book.
8. Refresh the global borrow rate from resulting risk units and LP cash equity.
9. Store the completed state atomically.
```

The order prevents two forms of retroactive accounting. New exposure never
earns or owes funding from before it existed, and a utilization change never
reprices borrow time that elapsed before the mutation. Because step 3 always
precedes step 6, the open interest a funding checkpoint reads is the open
interest that stood for the whole interval it accrues.

An action touching one market checkpoints only that market. An LP action that
calculates marked vault NAV checkpoints the global index and every active
market from one synchronized price snapshot, because receiver liabilities,
accrued dues and unrealized PnL from every market affect LP value. The
active-market set must remain governance-bounded so this operation has a
predictable maximum cost.

Changing a parameter also respects the boundary. Accrual affected by that
parameter is checkpointed under the old value first; the new value applies only
afterward. A global configuration update checkpoints the global borrow index
and every active market. A per-market configuration update checkpoints that
market. A borrow-curve update checkpoints the global borrow index before
refreshing its rate.

### 4.10 Opening a borrow window

A position begins a borrow window when its exposure is accepted. The new
position stores:

```text
borrow_index_snapshot = current_borrow_index
```

The baseline prevents the new exposure from paying historical index growth.

The position's two funding index snapshots are taken from the current indices
in the same step. A position opened into an existing market therefore begins
only at the post-checkpoint boundary.

### 4.11 Settling and resetting a borrow window

A partial decrease closes the old borrow window for the full old position
before changing size:

```text
function settle_and_reset_borrow_window(position, size_after):
    delta = borrow_index - position.borrow_index_snapshot
    require delta >= 0

    borrow_due = ceil(position.risk_units * delta / INDEX_PRECISION)

    collect borrow_due from old stored collateral
    apply the size and risk-unit mutation
    refresh the global borrow rate

    if size_after > 0:
        position.borrow_index_snapshot = borrow_index
```

Funding accrued on the old size is settled at the same boundary, and both
funding index snapshots are retaken from the current funding indices.

No old borrow is carried forward. The surviving position starts at zero
pending borrow for its full resulting exposure.

A collateral-only addition changes no index snapshot and starts no new borrow
window. A full close, liquidation, or full ADL settles the existing window and
then removes the position, so no new snapshot is created.

### 4.12 Reading pending fees without mutation

A read-only quote must report fees as of the requested timestamp without
requiring a state-changing checkpoint. It performs the same calculations on an
in-memory copy:

```text
1. Virtually advance the global borrow index to the quote timestamp.
2. Virtually advance the position's market funding indices to that timestamp.
3. Subtract the position's index snapshots from the advanced indices.
4. Validate every index delta is non-negative.
5. Round each delta against the position's size or risk units (§4.4).
6. Return the pending amounts without saving any state or remainder.
```

The preview and the state-changing checkpoint must use identical arithmetic.
Given the same starting state, timestamp, and market book, a quote immediately
followed by settlement must produce the same pending amounts unless another
transaction changes the state first.

Reading only the last stored indices would understate fees after time has
elapsed. Writing during a quote would make a view operation alter economics.
Virtual advancement avoids both errors.

### 4.13 Empty-book initialization and reset

An empty market accrues no funding. When the first position opens:

```text
1. Checkpoint the empty market to the action timestamp.
2. Add the first exposure.
3. Take the position's funding index snapshots from current indices.
4. Refresh the displayed payer side and rate.
```

The lone side is the paying side at the maximum rate from that moment, with
nobody to earn it; all of it is LP revenue until an opposing position opens.

When the final position in a market is removed, the market clears:

```text
current_payer_side = none
current_payer_rate = 0
release market.pending_receiver_funding from the market and global claim totals
```

The amount released is the rounding residue of §4.5: liability that was set
aside for receivers and that no receiver's rounded-down credit drew. It
returns to LP residual equity.

The cumulative funding indices and checkpoint timestamp remain monotonic and
are not reset. A future position records the then-current indices as its
snapshots.

Because receiver liabilities are attributed per market, empty-market cleanup
does not wait for every other market in the vault to become empty. The global
`pending_receiver_funding_total` must equal the sum of the per-market amounts.
When the final position across the complete vault is removed, that total must
already be zero.

### 4.14 Time and rounding invariants

The index system must always satisfy these properties:

1. Global and market checkpoint timestamps never decrease.
2. Calling a checkpoint twice at the same timestamp is a no-op the second
   time.
3. Borrow and both funding indices are monotonic.
4. Index deltas are non-negative before any rounding or cap is applied.
5. Past time uses the rate, exposure, skew, and parameters that were active
   during that time.
6. New size begins at current index snapshots and never inherits historical
   accrual.
7. Payer obligations round up at the position boundary; receiver credits
   round down; each is rounded once, from its index delta.
8. Aggregate receiver credit never exceeds the liability recognized for it.
9. The borrow index carries its division remainder; a funding checkpoint
   floors its index delta once.
10. Checkpoint frequency cannot change economic accrual by more than that
    rounding.
11. A read-only preview and a mutating checkpoint use identical mathematics.
12. An unexpected failure reverts the index, remainder, claim, and timestamp
    changes together.

## 5. Storage model

The storage model contains only authoritative ownership labels, cumulative
accounting state, active economic commitments, and bounded aggregates. Values
that can be reconstructed from these sources are derived instead of stored as
independent authorities.

All cash amounts are non-negative integers at `PRICE_PRECISION` unless a field
is explicitly signed. Rates expressed as bps use `BPS`; precise rates and
indices use `INDEX_PRECISION`. Timestamps are whole seconds and identifiers are
monotonic unsigned integers that are never reused.

### 5.1 Global configuration

Global configuration applies to the complete vault.

| Field | Unit | Meaning and invariant |
|---|---:|---|
| `min_collateral` | Cash | Minimum stored collateral for a surviving position; must exceed `keeper_liquidation_reward` |
| `min_position_lifetime` | Seconds | Minimum time after an open before voluntary exposure removal |
| `max_price_age_seconds` | Seconds | Oldest price observation any action accepts (§8.6) |
| `max_order_lifetime_seconds` | Seconds | Upper bound on a limit entry's `expires_at`; initial value `604,800` |
| `max_market_order_lifetime_seconds` | Seconds | Upper bound on a market entry's `expires_at`; initial value `300` |
| `risk_capacity_limit_bps` | Bps | Maximum share of cash LP equity assignable to risk units; initial value `8,500` |
| `base_borrow_rate_bps_day` | Bps/day | Borrow rate when utilization is zero; initial value `25` |
| `max_variable_borrow_bps_day` | Bps/day | Maximum utilization-dependent addition; initial value `250` |
| `fee_lp_revenue_share_bps` | Bps | LP share of collected opening and closing fees; initial value `9,000` |
| `borrow_lp_revenue_share_bps` | Bps | LP share of collected borrow; initial value `9,000` |
| `config_timelock_seconds` | Seconds | Delay between proposing and applying a parameter change; initial value `172,800` |
| `max_active_markets` | Count | Hard bound on the active-market registry and any synchronized LP-accounting loop |
| `global_hard_cap_factor_limit_bps` | Bps | Bound on aggregate configured hard-cap exposure across market sides |
| `hard_cap_relatch_band_bps` | Bps | Growth in a latched side's positive PnL that triggers a fresh hard-cap snapshot; initial value `2,500` |

The protocol share is not stored as a separate percentage. It is the exact
remainder after the configured LP share. Configuration validation therefore
requires:

```text
fee_lp_revenue_share_bps <= BPS
borrow_lp_revenue_share_bps <= BPS
```

LP request policy is global:

| Field | Unit | Meaning |
|---|---:|---|
| `lp_request_delay_seconds` | Seconds | Delay before an LP request becomes resolvable |
| `max_withdraw_utilization_bps` | Bps | Maximum utilization permitted after an LP withdrawal |
| `min_deposit_nav_factor_bps` | Bps | Minimum marked-NAV-to-cash-equity factor for an ordinary share-minting deposit |

Fixed keeper rewards are also global and independently configurable. They are
listed separately below because they form one coherent configuration group.

What global configuration deliberately does not contain is equally important.
There is no minimum borrow charge, user-selected execution budget, keeper
revenue share, keeper reserve, percentage liquidation reward, percentage ADL
reward, maximum ADL reward, and no insolvency-touch reward.

### 5.2 Global accounting state

One global accounting record holds the complete non-LP claim totals, global
risk counters, and borrow clock:

| Field | Type and unit | Meaning |
|---|---|---|
| `position_collateral_total` | Cash | Sum of stored collateral across every open position |
| `pending_receiver_funding_total` | Cash | Sum of guaranteed receiver funding attributed to every market but not yet relabelled into receiver positions |
| `action_escrow_total` | Cash | Sum of collateral committed to pending trader actions and held inside the vault |
| `protocol_claimable_total` | Cash | Collected protocol revenue not yet withdrawn |
| `unclaimed_payout_total` | Cash | Sum of payouts and refunds held for owners who could not receive them (§12.1) |
| `total_risk_units` | Cash-scaled risk units | Sum of risk units across every open position |
| `open_position_count` | Count | Number of stored open positions |
| `restricted_market_side_count` | Count | Number of market sides latched in `Warning`, `ADL`, or `HardCap` |
| `borrow_index` | Index | Global cumulative borrow per risk unit |
| `borrow_index_remainder` | Scaled remainder | Carry for the rate-to-index division |
| `current_borrow_rate` | Index-scaled bps/day | Rate applying from the last global checkpoint forward |
| `last_global_checkpoint` | Timestamp | Time through which the global borrow index has accrued |

The accounting record is loaded, changed as one in-memory unit, and saved once
at the end of an atomic action. Ownership totals must never be updated through
independent storage paths.

Global operational state also stores:

```text
next_position_id
next_action_id
active_market_ids
initialized
paused
configuration_authority
pause_authority
unpause_authority
oracle_authority
protocol_recipient
vault_asset
state_version
```

The authorities are distinct roles with distinct powers (§12.3), `vault_asset`
must satisfy the token requirements in §12.1, and `state_version` is the
migration guard defined in §12.4.

The monotonically increasing ID counters prevent identifier reuse. The active
market registry contains each market with live accounting state exactly once
and never exceeds `max_active_markets`. Pausing blocks every path that adds
exposure and none that removes it, and does not alter either accrual
timestamp; §12.2 gives the complete rule.

### 5.3 Market configuration

Each market stores its own trading, funding, fee, risk, and execution policy:

| Field | Unit | Meaning and initial value |
|---|---:|---|
| `open_fee_bps` | Bps | Opening fee on added size; `0` |
| `close_pnl_fee_bps` | Bps | Closing fee as a share of payable price profit; `1,000` |
| `max_funding_rate_bps_day` | Bps/day | Quadratic funding rate at full skew; `80` |
| `market_risk_factor_bps` | Bps | Share of position size converted into risk units; `1,000` |
| `initial_margin_bps` | Bps | Margin required after opening or adding risk; `500` |
| `maintenance_margin_bps` | Bps | Ordinary liquidation and surviving-position floor; `250` |
| `recovery_pnl_factor_bps` | Bps | Restricted-side recovery threshold; `250` |
| `warning_pnl_factor_bps` | Bps | Warning-state threshold; `400` |
| `adl_pnl_factor_bps` | Bps | ADL-state threshold; `500` |
| `hard_cap_pnl_factor_bps` | Bps | Hard-cap-state threshold and payout cap; `600` |
| `max_long_size_open_interest` | Notional | Hard long-side size cap |
| `max_short_size_open_interest` | Notional | Hard short-side size cap |
| `max_long_base_exposure` | Base units | Hard long-side base cap |
| `max_short_base_exposure` | Base units | Hard short-side base cap |
| `order_execution_delay_seconds` | Seconds | Minimum delay for trader-requested actions; initial value `5`, validated from `1` through `30` |

Configuration must preserve these orderings:

```text
maintenance_margin_bps <= initial_margin_bps

recovery_pnl_factor_bps
    < warning_pnl_factor_bps
    < adl_pnl_factor_bps
    < hard_cap_pnl_factor_bps
```

Fee rates are independent of market skew. Liquidation and ADL rewards are
global fixed amounts rather than market percentages.

A configuration change first checkpoints every accumulator whose future result
depends on the changed field. The updated value applies only after that
checkpoint.

`market_risk_factor_bps` may change only while the market has no open
positions. This keeps every live position's canonical risk units equal to the
value derived from its complete current size without requiring an unbounded
market-wide position rewrite.

### 5.4 Market accounting state

Each market has a long side and a short side. Each side stores:

| Field | Unit | Invariant |
|---|---:|---|
| `size_open_interest` | Notional | Sum of position size on the side |
| `base_exposure` | Base units | Sum of position base exposure on the side |
| `stored_collateral_total` | Cash | Sum of stored collateral owned by positions on the side |
| `risk_units` | Risk units | Sum of position risk units on the side |
| `funding_snapshot_sum` | Notional × index | Sum of `size × funding_paid_snapshot` over positions on the side (§4.4) |
| `borrow_snapshot_sum` | Risk units × index | Sum of `risk_units × borrow_index_snapshot` over positions on the side (§4.4) |
| `risk_state` | Enum | One of `Normal`, `Warning`, `ADL`, or `HardCap` |
| `hard_cap_payout_factor` | Index | `INDEX_PRECISION` unless the side is latched in `HardCap`; snapshotted on entry and on each band re-latch (§6.5, §6.16) |
| `hard_cap_reference_pnl` | Cash | Side positive PnL the current payout factor was measured against; `0` unless latched in `HardCap` |

The market-level funding record stores:

| Field | Unit | Meaning |
|---|---:|---|
| `long_pays_index` | Index | Funding owed per unit of long size and earned per unit of short size |
| `short_pays_index` | Index | Funding owed per unit of short size and earned per unit of long size |
| `last_funding_checkpoint` | Timestamp | Time through which market funding has accrued |
| `pending_receiver_funding` | Cash | Guaranteed receiver funding attributable to this market and included in the global total |
| `current_payer_side` | Enum | `None`, `Long`, or `Short` for the open interest as it stands |
| `current_payer_rate` | Index-scaled bps/day | Rate at which funding accrues until open interest next changes |

The two cumulative funding indices and checkpoint timestamp never decrease.
Display fields do not create obligations and are never used instead of index
deltas. Market configuration is stored with or keyed by this accounting state
but remains logically distinct from it.

### 5.5 Position state

One open position stores:

| Field | Type and unit | Meaning and invariant |
|---|---|---|
| `position_id` | Identifier | Unique and never reused |
| `owner` | Address | Account authorized to create voluntary actions for the position |
| `market_id` | Market identifier | Market whose aggregates include this position |
| `direction` | Enum | `Long` or `Short`; immutable for the position lifetime |
| `size` | Notional | Current positive USD exposure |
| `base_exposure` | Base units | Current positive underlying exposure |
| `stored_collateral` | Cash | Trader-owned cash label currently attached to the position |
| `risk_units` | Risk units | Canonical capacity usage derived from complete current size and the market risk factor |
| `borrow_index_snapshot` | Index | Global borrow index at the start of the active window |
| `funding_paid_snapshot` | Index | The index its own side pays on, at the last funding boundary |
| `funding_earned_snapshot` | Index | The index the other side pays on, at the last funding boundary |
| `opened_at` | Timestamp | Time the first exposure was successfully created |
| `pending_mutation_action_id` | Optional identifier | The one pending voluntary decrease or close for this position |
| `take_profit` | Optional trigger | Attached take-profit instruction |
| `stop_loss` | Optional trigger | Attached stop-loss instruction |

There is no separately authoritative entry price. Size and base exposure
together preserve the complete price exposure.
There is also no execution budget, keeper reserve allocation, accrued-fee
counter, cached PnL, cached effective collateral, or cached health value.

An attached trigger stores the minimum information needed to execute safely:

```text
TriggerInstruction {
    trigger_price
    acceptable_price
    committed_at
    execute_after
    commit_observed_at
}
```

Take-profit and stop-loss may coexist because they represent opposite exit
conditions. They are position instructions, not prepaid keeper budgets. Their
keeper rewards come from position value when one executes.

The position record, its market-side aggregates, and
`position_collateral_total` must change together. A surviving position always
has positive size and base exposure, satisfies minimum collateral and the
required health floor, and has non-negative pending index deltas.

### 5.6 Pending-action state

Trader-requested price-sensitive mutations are represented by a unified
pending-action record. Only pending actions are stored as executable objects;
terminal outcomes remove the record and are preserved by their emitted result.

Every action has a common header:

```text
PendingActionHeader {
    action_id
    owner
    market_id
    kind
    created_at
    execute_after
    commit_observed_at
}
```

`kind` selects one immutable payload:

```text
MarketOpen {
    direction
    size
    submitted_collateral
    acceptable_price
    expires_at
    take_profit
    stop_loss
}

LimitOpen {
    direction
    size
    submitted_collateral
    acceptable_price
    trigger_price
    trigger_above
    expires_at
    take_profit
    stop_loss
}

Decrease {
    position_id
    size_removed
    acceptable_price
}

Close {
    position_id
    acceptable_price
}
```

The header freezes the execution delay at creation:

```text
execute_after = created_at + order_execution_delay_seconds_at_creation
```

A later configuration change does not alter an existing commitment.
`commit_observed_at` is the qualifying oracle cursor recorded at creation; an
execution observation must be strictly newer than both it and `created_at`
(§8.6).

The payload freezes every trader-controlled economic input. Settlement may
read current vault state and current position state, but it must not replace a
committed size, trigger, acceptable price, direction, or collateral amount with
new caller input.

`pending_mutation_action_id` provides an O(1) reverse reference from a position
to its one ordinary pending mutation. It prevents conflicting decreases or
closes from being committed against the same pre-action state.
Liquidation and ADL remain able to invalidate this reference as forced safety
actions, and the owner can clear it by cancelling a mutation no keeper settled
within the grace period (§8.4).

An action ID is consumed permanently when its record is removed. A later call
with that ID fails as nonexistent and cannot replay its transfer or keeper
payment.

### 5.7 Entry escrow

Collateral that must be available for future execution is transferred at
action creation and stored as action escrow. The pending action stores its
individual amount and the global accounting record stores the aggregate:

```text
action_escrow_total =
    sum(escrowed_collateral for every pending collateral-bearing action)
```

For a market or limit entry:

```text
escrowed_collateral = submitted_collateral
```

Every decrease or close has zero escrow.

Escrow is an explicit non-LP claim. It is physical cash in the vault but is not
LP equity, position collateral, fee revenue, or available risk backing. It does
not enter market aggregates before successful settlement.

Terminal distribution must reduce both the action's escrow and
`action_escrow_total` by exactly the same amount:

```text
successful entry:
    opening fee       -> LP/protocol ownership
    keeper reward     -> keeper transfer
    remainder         -> position collateral

successful increase with added collateral:
    complete escrow   -> position collateral
    opening fee       -> deducted from resulting position collateral
                         before final health checks

expected entry failure or expiry:
    keeper reward     -> keeper transfer
    remainder         -> owner refund

owner limit cancellation:
    complete escrow   -> owner refund
```

No terminal action can leave positive escrow attached to a removed record.

### 5.8 Referral state

*Removed in `5fad1d6`* with the referral program: no referral codes, referrer links, referral balances, or `referral_claimable_total` in the ledger.

### 5.9 LP claim state

LP deposits and withdrawals use delayed FIFO requests. Each request stores:

```text
LpRequest {
    request_id
    owner
    kind              # Deposit or Withdrawal
    escrowed_amount   # Collateral for a deposit, LP shares for a withdrawal
    reward            # Resolve reward fixed at creation; a withdrawal prepays it in collateral
    requested_at
    execute_after
    status            # Pending, Settled, or Failed
}
```

Global LP request state stores:

```text
next_lp_request_id
next_lp_request_to_resolve
```

Only the FIFO head can resolve, and every terminal resolution advances the
pointer exactly once. A deposit's collateral remains outside vault physical
cash until successful settlement. A withdrawal's escrowed shares remain in
total share supply until they are burned on success. A failed deposit returns its
collateral escrow less the resolve reward; a failed withdrawal returns its
escrowed shares in full and pays the reward it prepaid at creation (§7.17).

There is no persistent pending-withdrawal cash claim and no partial LP fill. A
request settles fully or refunds fully, so LP request escrow is not included in
the vault's non-LP cash claims.

That exclusion holds only because the escrow sits outside the vault's token
balance, with the request contract, so it never appears in `physical_cash` and
needs no claim label to offset it. Held inside the vault it would be
indistinguishable from LP residual equity, and a pending deposit would raise
cash LP equity, lower utilization, and enlarge risk capacity before its owner
had bought a single share. Withdrawal escrow is the mirror case: shares
remaining in total supply until burned on success, together with a prepaid
resolve reward in collateral that is likewise held by the request contract and
never enters `physical_cash`.

### 5.10 Keeper reward configuration

The global keeper-reward group contains:

| Field | Payment source |
|---|---|
| `keeper_open_reward` | Entry escrow |
| `keeper_limit_order_reward` | Entry escrow |
| `keeper_decrease_reward` | Stored position collateral |
| `keeper_close_reward` | Position value |
| `keeper_tp_reward` | Position value |
| `keeper_sl_reward` | Position value |
| `keeper_expiry_reward` | Action escrow |
| `keeper_liquidation_reward` | Position value, then LP residual, capped at what exists |
| `keeper_adl_reward` | Position payable profit or collateral |
| `keeper_lp_resolve_reward` | Deposit escrow, or the collateral a withdrawal prepays at creation |

Each field is a fixed cash amount with an initial value of `2,500,000`, or
`$0.25`. The fields are independent even though their initial values match.

The configuration stores no generic execution reward and no user override.
Every settlement kind maps to exactly one field. Validation requires:

```text
every keeper reward <= min_collateral
min_collateral > keeper_liquidation_reward
```

Entry-order creation must also guarantee that its actual escrow can pay the
applicable open, limit, or expiry reward.

The payments capped at what their source holds are listed in §3.5: the failure
reward on a position action, `keeper_liquidation_reward`, and the reward of a
terminal exit (close, TP, SL,
ADL). A surviving decrease pays its reward in full through
`pay_keeper_from_position`, which its preflight has already guaranteed.

The blanket bound still matters for the surviving actions. Without it, a
decrease reward above `min_collateral` could never be paid by a position left
at minimum collateral, and every such decrease would fail. Bounding every
reward by `min_collateral`, which is itself above `keeper_liquidation_reward`,
keeps the configured rewards payable by any position the protocol admits.

### 5.11 Aggregate exposure and risk state

The storage layout deliberately duplicates bounded aggregates so actions never
loop over positions. That duplication is valid only while these equalities
hold:

```text
global.total_risk_units
    = sum(position.risk_units)
    = sum(all market-side risk_units)

global.open_position_count
    = count(stored open positions)

global.position_collateral_total
    = sum(position.stored_collateral)
    = sum(all market-side stored_collateral_total)

global.pending_receiver_funding_total
    = sum(market.pending_receiver_funding)

market.long.size_open_interest
    = sum(size of long positions in that market)

market.short.size_open_interest
    = sum(size of short positions in that market)

market.long.base_exposure
    = sum(base exposure of long positions in that market)

market.short.base_exposure
    = sum(base exposure of short positions in that market)

global.restricted_market_side_count
    = count(market sides whose risk state is not Normal)
```

An exposure mutation updates the position, its side, its market, and the global
record in one atomic transition. The active-market registry contains a market
while its state can affect synchronized accounting. A market can leave the
registry only after its open interest, claims, and restricted states are
cleared.

Risk-state latches are authoritative stored state. Current positive-PnL factors
are derived from a synchronized price snapshot, but a restricted side remains
restricted until the recovery rule explicitly transitions its stored state.

### 5.12 Liability totals

The cash ownership equation is:

```text
non_lp_claims =
      position_collateral_total
    + pending_receiver_funding_total
    + action_escrow_total
    + protocol_claimable_total
    + unclaimed_payout_total

if physical_cash >= non_lp_claims:
    physical_cash = cash_lp_equity + non_lp_claims
else:
    vault_shortfall = non_lp_claims - physical_cash
```

`pending_receiver_funding_total` is not the sum of current position credits.
It is the sum of `market.pending_receiver_funding` across active markets. Each
market amount is accrued at every funding checkpoint from the earning side's
aggregate size, reduced when credits are moved into that market's receiver
positions, and released when that market becomes empty and no receiver in it
can remain.

`protocol_claimable_total` increases only from actually collected protocol
revenue and decreases only with a protocol claim. It has no per-fee receivable
for amounts a position could not pay.

Keeper rewards do not appear in the liability equation because they are paid
atomically. LP revenue does not appear because LPs own the residual. There is
no keeper-reserve or execution-budget liability.

### 5.13 Derived values that are not stored

The following values must be recalculated from authoritative state:

| Derived value | Authoritative inputs |
|---|---|
| Physical cash | Vault collateral-token balance |
| Non-LP claims | Five global claim totals |
| Cash LP equity and shortfall | Physical cash and non-LP claims |
| Marked vault NAV | Cash LP equity, market-side aggregates, the cumulative indices, and synchronized prices |
| LP share price | Marked vault NAV and actual share-token supply, for minting and redeeming alike |
| Required risk backing and free LP capital | Total risk units, cash LP equity, and capacity limit |
| Utilization | Total risk units and cash LP equity |
| Next borrow rate | Utilization and global curve parameters |
| Position entry price | Position size and base exposure |
| Raw and payable PnL | Position exposure, price, and the side's stored payout factor |
| Pending funding | Position size, market indices, and funding index snapshots |
| Pending borrow | Position risk units, global index, and borrow index snapshot |
| Effective collateral | Stored collateral, payable PnL, and pending fees |
| Liquidation eligibility | Effective collateral, size, margin config, and fixed reward |
| Opening and closing fees | Action values and market fee configuration |

Snapshots of these values may be returned or emitted, but they are not stored
as competing accounting authorities. A cache used only for display must never
be accepted by a settlement path in place of a fresh derivation.

### 5.14 State cleanup

Cleanup is part of every terminal transition:

- A full close, liquidation, or full ADL removes the position record, clears
  its pending-action reverse reference and attached triggers, decrements the
  open-position count, and removes its complete exposure and collateral from
  every aggregate.
- A forced position removal invalidates any ordinary pending mutation that
  references the position. Any collateral escrowed by that mutation is
  refunded according to its terminal cleanup rule.
- Successful, failed, cancelled, expired, and superseded trader actions remove
  their executable pending record. Their IDs are never reused, and the
  terminal result is emitted before completion.
- Removing a collateral-bearing action sets its individual escrow to zero and
  reduces `action_escrow_total` by exactly the distributed amount.
- When a market becomes empty, its payer display and risk state reset as
  specified by the empty-book rule. Its cumulative indices and checkpoint
  timestamp remain monotonic.
- When a market has no open positions, its unassigned guaranteed-receiver
  residue is released to LP equity and deducted from the global aggregate.
- A claimed protocol or unclaimed-payout balance is reduced before
  its cash transfer; a failed transfer reverts both changes.
- A payout or refund owed to an owner who cannot receive it becomes an
  unclaimed payout balance rather than reverting its settlement (§12.1).
- A terminal LP request retains its status for FIFO history but holds no
  escrow. The FIFO pointer cannot remain on a terminal request.

No live position, pending action, escrow, unclaimed payout,
or protocol claim may disappear because of storage expiry. Storage lifetime must be extended or
the state must remain restorable for as long as the economic obligation
exists. §12.4 assigns each of these a storage class and requires every
persistent entry to be extendable permissionlessly.

## 6. Core accounting algorithms

The pseudocode in this section defines reusable accounting primitives. Every
user-facing operation later composes these primitives in the stated order.

The following conventions apply:

```text
mul_div_floor(a, b, d) = floor(a * b / d)
mul_div_ceil(a, b, d)  = ceil(a * b / d)
```

All additions, subtractions, multiplications, and conversions are checked.
Unless a function explicitly permits partial collection, insufficient value is
an error. Any error reverts every state change and transfer made by the action.

Position-collateral mutations always update three authorities together:

```text
function add_position_collateral(position, market_side, ledger, amount):
    require amount >= 0
    position.stored_collateral += amount
    market_side.stored_collateral_total += amount
    ledger.position_collateral_total += amount

function remove_position_collateral(position, market_side, ledger, amount):
    require 0 <= amount <= position.stored_collateral
    position.stored_collateral -= amount
    market_side.stored_collateral_total -= amount
    ledger.position_collateral_total -= amount
```

LP equity is the residual and has no counter to update. Reducing a position or
escrow claim without creating another claim credits LPs automatically.

### 6.1 Accrue global borrow

```text
function accrue_global_borrow(ledger, now):
    require now >= ledger.last_global_checkpoint

    if now == ledger.last_global_checkpoint:
        return

    elapsed = now - ledger.last_global_checkpoint
    denominator = BPS * SECONDS_PER_DAY

    numerator =
        ledger.current_borrow_rate * elapsed
        + ledger.borrow_index_remainder

    index_delta = floor(numerator / denominator)
    next_remainder = numerator % denominator

    ledger.borrow_index += index_delta
    ledger.borrow_index_remainder = next_remainder
    ledger.last_global_checkpoint = now
```

`current_borrow_rate` is already scaled by `INDEX_PRECISION`. The function does
not recalculate it. The stored rate prices the entire elapsed interval, and the
new rate is derived only after the enclosing action finishes its economic
mutation.

### 6.2 Accrue market funding

```text
function funding_payer(market):
    long_size  = market.long.size_open_interest
    short_size = market.short.size_open_interest
    total = long_size + short_size

    if total == 0:
        return (None, 0)

    diff = long_size - short_size
    skew = mul_div_floor(abs(diff), INDEX_PRECISION, total)

    rate = mul_div_floor(
        mul_div_floor(
            market.config.max_funding_rate_bps_day * INDEX_PRECISION,
            skew,
            INDEX_PRECISION
        ),
        skew,
        INDEX_PRECISION
    )

    if rate == 0:
        return (None, 0)
    return (Long if diff > 0 else Short, rate)


function accrue_market_funding(ledger, market, now):
    require now >= market.last_funding_checkpoint

    if now == market.last_funding_checkpoint:
        return

    elapsed = now - market.last_funding_checkpoint
    market.last_funding_checkpoint = now

    (payer_side, rate) = funding_payer(market)

    index_delta = mul_div_floor(rate, elapsed, BPS * SECONDS_PER_DAY)
    if index_delta == 0:
        return

    receiver_side = opposite(payer_side)
    receiver_owed = mul_div_ceil(
        market.side(receiver_side).size_open_interest,
        index_delta,
        INDEX_PRECISION
    )

    ledger.pending_receiver_funding_total += receiver_owed
    market.pending_receiver_funding       += receiver_owed

    if payer_side == Long:
        market.long_pays_index  += index_delta
    else:
        market.short_pays_index += index_delta
```

`rate` is in bps per day at `INDEX_PRECISION`, so dividing `rate * elapsed` by
`BPS * SECONDS_PER_DAY` gives cumulative funding per unit of size at
`INDEX_PRECISION`.

Open interest changes only inside an operation that has already run this
function for the same timestamp (§4.9). The sizes read here are therefore the
sizes that stood for the whole of `elapsed`, and no integration over the
interval is needed.

`receiver_owed` is the whole of what the earning side accrued in the interval.
It is rounded up, while each receiver's own credit is rounded down from the
same index (§6.4), so the liability is never smaller than the credits that
will be drawn from it. The paying side owes `index_delta` on its own, larger
size; the difference between that and `receiver_owed` is never recorded as a
claim and reaches LP residual equity as it is collected.

After any change to a market's open interest, the display fields are set from
the resulting book:

```text
function refresh_funding_display(ledger, market):
    (market.current_payer_side, market.current_payer_rate) = funding_payer(market)

    if market.long.size_open_interest == 0
       and market.short.size_open_interest == 0:
        release_market_receiver_residue(ledger, market)     # §6.17
```

`current_payer_rate` is a display field only (§5.4). It equals the rate the
next checkpoint will use, and no obligation is ever read from it.

### 6.3 Calculate pending borrow

```text
function calculate_pending_borrow(position, ledger):
    delta = ledger.borrow_index - position.borrow_index_snapshot
    require delta >= 0

    return mul_div_ceil(
        position.risk_units,
        delta,
        INDEX_PRECISION
    )
```

### 6.4 Calculate pending funding

```text
function calculate_pending_funding(position, market):
    if position.direction == Long:
        (pays, earns) = (market.long_pays_index, market.short_pays_index)
    else:
        (pays, earns) = (market.short_pays_index, market.long_pays_index)

    paid_delta   = pays  - position.funding_paid_snapshot
    earned_delta = earns - position.funding_earned_snapshot

    require paid_delta >= 0
    require earned_delta >= 0

    return PendingFunding {
        owed: mul_div_ceil(
            position.size, paid_delta, INDEX_PRECISION
        ),
        received: mul_div_floor(
            position.size, earned_delta, INDEX_PRECISION
        )
    }
```

Reading pending funding never changes the guaranteed receiver liability. That
liability was created when the market index accrued.

Moving received funding into a position is an ownership relabel:

```text
function credit_received_funding(position, side, market, ledger, received):
    require market.pending_receiver_funding >= received
    require ledger.pending_receiver_funding_total >= received
    market.pending_receiver_funding -= received
    ledger.pending_receiver_funding_total -= received
    add_position_collateral(position, side, ledger, received)
```

Total non-LP claims remain unchanged.

### 6.5 Calculate raw and payable PnL

```text
function calculate_raw_pnl(direction, size, base_exposure, price):
    if direction == Long:
        marked_value = mul_div_floor(
            base_exposure,
            price,
            PRICE_PRECISION
        )
        return marked_value - size

    buyback_value = mul_div_ceil(
        base_exposure,
        price,
        PRICE_PRECISION
    )
    return size - buyback_value
```

Payable PnL applies the side's stored payout factor to positive raw PnL, and
nothing else. The payment-time cash limit is applied later, by the code that
moves the money:

```text
function calculate_payable_pnl(position_raw_pnl, market_side):
    if position_raw_pnl <= 0:
        return position_raw_pnl

    if market_side.risk_state != HardCap:
        return position_raw_pnl

    return mul_div_floor(
        position_raw_pnl,
        market_side.hard_cap_payout_factor,
        INDEX_PRECISION
    )
```

The factor is read, not recomputed. It is snapshotted once when the side
enters `HardCap` and stays fixed for as long as the side remains there:

```text
function snapshot_hard_cap_factor(side, market_config, price, cash_lp_equity):
    side_positive_pnl = max(
        calculate_raw_pnl(
            side.direction,
            side.size_open_interest,
            side.base_exposure,
            price
        ),
        0
    )

    hard_cap_value = mul_div_floor(
        cash_lp_equity,
        market_config.hard_cap_pnl_factor_bps,
        BPS
    )

    side.hard_cap_reference_pnl = side_positive_pnl

    if side_positive_pnl <= hard_cap_value:
        side.hard_cap_payout_factor = INDEX_PRECISION
    else:
        side.hard_cap_payout_factor = mul_div_floor(
            hard_cap_value,
            INDEX_PRECISION,
            side_positive_pnl
        )
```

The same function serves both the initial latch and every later re-latch. It
reads the book and LP equity as they are at the moment it runs and records the
denominator it used, which is what the band in §6.16 is measured against.

`snapshot_hard_cap_factor` runs exactly on the transition into `HardCap`, as
part of applying the risk-state change in §6.16. Leaving `HardCap` clears the
factor back to `INDEX_PRECISION`. A side that re-enters later takes a fresh
snapshot from the book at that moment.

Nothing evaluates a side's risk state on a price move alone, so the stored
state is only as current as the last action that touched the market. Every
operation that reads a payout factor must therefore refresh that state from its
own price snapshot **before** it calculates payable PnL, never after. This is a
rule, not a property of any one operation: §7.2 and §7.9 through §7.12 refresh
it immediately after their checkpoints, §7.13 from its own liquidation
snapshot, and §7.14 by applying the side transition before it values the
position. Refreshing afterwards would let the first position
to exit a side that has crossed the threshold settle at a factor of one whole
and latch the side only on its way out, leaving every position behind it scaled
— a first-mover advantage on exactly the run the state exists to stop. The
mirror case is a side that has economically recovered but is still stored as
`HardCap`, whose first exit is scaled when it should not be.

The factor must not be recomputed at settlement. Each settlement pays out and
removes exposure, so both `cash_lp_equity` and the side's aggregate positive
PnL move; a factor derived again afterwards measures the next position against
a shrunken denominator. Payouts would become order-dependent, and their sum
would bear no relation to `hard_cap_value`. With one snapshot, every position
on the side is scaled by the same number and settlement order cannot change any
individual outcome.

A snapshot held forever would not bound the total paid. It bounds it at the
moment of latching, and if the side stays latched while its raw aggregate PnL
keeps growing, payable PnL grows with it at the frozen ratio — a side latching
at `$80,000` of profit against a `$60,000` cap carries `0.75`, and pays
`$150,000` if its profit runs to `$200,000`, never re-snapshotting because its
PnL factor never falls back below the threshold.

The band in §6.16 is what closes that. The side records the denominator it was
last measured against, and once current positive PnL exceeds it by
`hard_cap_relatch_band_bps` the side takes a fresh snapshot from the book and
LP equity as they then stand. Between re-latches nothing changes: every
position on the side is scaled by one number and settlement order cannot affect
any individual outcome. The running exposure becomes bounded at
`(BPS + hard_cap_relatch_band_bps) / BPS` of the cap value measured at the most
recent latch, which at the initial `2,500` is `1.25x`.

The band is self-correcting in the direction that matters. Each re-latch reads
the current `cash_lp_equity`, which by then is lower for every payout already
made, so the new cap value is smaller and the new factor is lower than the one
it replaces. A side whose profit keeps running is scaled harder each time it
crosses a band boundary, rather than being scaled once and then paying an
ever-larger multiple of a cap nobody re-measured.

`2,500` is chosen so the band does not churn. A 25% move in a side's aggregate
profit while it is already in `HardCap` is a substantial event, not tick noise,
so ordinary price movement does not re-latch and the order-independence
property holds across the settlements that actually occur. Narrowing the band
tightens the bound and costs fairness between traders separated by a re-latch;
widening it does the reverse. The payment-time clamp below remains the final
backstop underneath either.

Two properties of the snapshot are deliberate. It cannot exceed
`INDEX_PRECISION`, so a side entering `HardCap` while its aggregate profit is
still below the cap simply pays in full until that changes. And it is not
revised downward if LP equity falls further while the side stays latched: the
per-position clamp below is what keeps a payout inside the cash that actually
exists, and re-snapshotting on every price move would reintroduce the
order-dependence the snapshot exists to remove.

Payable PnL is what settlement may recognize. What it may actually *pay* is
additionally limited by cash on hand, and that limit belongs to the payment,
not to the valuation:

```text
paid_pnl = min(payable_pnl, cash_lp_equity_at_payment)
```

This clamp is applied by `apply_payable_pnl` and by terminal settlement. It is
deliberately **not** part of `calculate_payable_pnl`, and therefore not part
of effective collateral or any health check. A position's health is a property
of that position; it must not change because the vault is temporarily short of
cash. Were the clamp part of the valuation, a position with large unrealized
profit and thin stored collateral would become liquidatable as LP equity fell
— liquidated while in profit, for a payout the same clamp had already reduced
to nothing. Vault cash shortage is answered by ADL and by the hard-cap factor,
not by liquidating winners.

For a partial decrease, first derive `size_removed` and `base_removed`, then run
the same raw and payable calculations on those removed quantities. The
surviving exposure is not realized.

Applying payable PnL changes ownership:

```text
function apply_payable_pnl(
    position,
    side,
    ledger,
    payable_pnl,
    available_cash_lp_equity
):
    if payable_pnl > 0:
        credited = min(payable_pnl, available_cash_lp_equity)
        add_position_collateral(position, side, ledger, credited)
        return PnlResult {
            credited,
            unpaid_profit: payable_pnl - credited,
            uncollectible_loss: 0
        }

    loss = abs(payable_pnl)
    collected_loss = min(loss, position.stored_collateral)
    remove_position_collateral(position, side, ledger, collected_loss)

    return PnlResult {
        credited: 0,
        uncollectible_loss: loss - collected_loss
    }
```

This is where the payment-time cash limit of §2.8 is applied, and the only
place it is applied. Crediting is capped by the equity that exists at the
moment of the credit, and any shortfall is returned as `unpaid_profit` so the
caller can report it. Profit the vault could not pay is neither a claim nor a
receivable — the vault has no cash to owe it from — but it is never silently
dropped either: every terminal settlement emits it (§12.6), because a trader
receiving less than their recognized profit is the single outcome most likely
to be mistaken for an accounting error.

Removing collateral for a trader loss credits LP residual equity. An
uncollectible remainder is reported during terminal settlement and cannot be
left attached to a surviving position. A caller on a surviving path must
therefore assert `uncollectible_loss == 0` and revert otherwise; only terminal
settlement may consume a nonzero remainder and report it as bad debt.

### 6.6 Calculate effective collateral

```text
function calculate_effective_collateral(
    position,
    payable_pnl,
    pending_funding,
    pending_borrow
):
    return
          position.stored_collateral
        + payable_pnl
        + pending_funding.received
        - pending_funding.owed
        - pending_borrow
```

For a proposed action, subtract its fixed keeper reward and any other charge
that must be paid before the post-action health check. The closing fee is not
included in liquidation health because liquidation pays no closing fee and a
voluntary closing fee cannot consume original collateral.

All components are calculated from indices and one authenticated price snapshot
at the same action timestamp.

### 6.7 Settle a borrow window

The surviving-position path requires full payment from stored collateral:

```text
function settle_borrow_window_for_survivor(
    position,
    side,
    ledger,
    global_config
):
    pending = calculate_pending_borrow(position, ledger)
    require position.stored_collateral >= pending

    remove_position_collateral(
        position,
        side,
        ledger,
        pending
    )

    distribute_borrow_revenue(
        ledger,
        pending,
        global_config
    )

    return pending
```

After the size and risk-unit mutation, start the replacement window:

```text
function start_borrow_window(position, ledger):
    position.borrow_index_snapshot = ledger.borrow_index
```

Terminal settlement calculates the same pending borrow but can collect less if
the complete position value is exhausted. Only the collected amount becomes
borrow revenue, and no new window is started.

### 6.8 Calculate the opening fee

```text
function calculate_opening_fee(added_size, market_config):
    require added_size > 0

    return mul_div_ceil(
        added_size,
        market_config.open_fee_bps,
        BPS
    )
```

For an entry action, quote before state mutation and validate the hypothetical
position using:

```text
initial_position_collateral =
      action.escrowed_collateral
    - opening_fee
    - selected_keeper_reward
```

The fee is collected and distributed only after every successful-entry check
passes. A collateral addition never calls this function.

### 6.9 Calculate the closing fee

```text
function calculate_closing_fee(
    payable_price_pnl,
    pending_funding,
    borrow_due,
    keeper_reward,
    market_config
):
    if payable_price_pnl <= 0:
        return ClosingFee {
            nominal: 0,
            collectible: 0
        }

    nominal = mul_div_ceil(
        payable_price_pnl,
        market_config.close_pnl_fee_bps,
        BPS
    )

    profit_after_senior_items = max(
        0,
          payable_price_pnl
        + pending_funding.received
        - pending_funding.owed
        - borrow_due
        - keeper_reward
    )

    collectible = min(nominal, profit_after_senior_items)

    return ClosingFee {
        nominal,
        collectible
    }
```

Only `collectible` is debited and distributed. `nominal - collectible` is
waived immediately and is never stored.

### 6.10 Apply the settlement waterfall

There are two capitalization paths because a surviving mutation must settle
its old index window before changing exposure, while a terminal settlement can
use the position's complete final value.

For a partial decrease that will leave the position open:

```text
function capitalize_for_surviving_mutation(
    position,
    side,
    ledger,
    market,
    pending_funding,
    pending_borrow,
    global_config
):
    credit_received_funding(
        position,
        side,
        market,
        ledger,
        pending_funding.received
    )

    require position.stored_collateral
        >= pending_funding.owed
         + pending_borrow

    remove_position_collateral(
        position,
        side,
        ledger,
        pending_funding.owed
    )

    remove_position_collateral(
        position,
        side,
        ledger,
        pending_borrow
    )

    distribute_borrow_revenue(
        ledger,
        pending_borrow,
        global_config
    )

    return CapitalizedSeniorItems {
        funding_received: pending_funding.received,
        funding_paid: pending_funding.owed,
        borrow_paid: pending_borrow
    }
```

Funding collection creates no new explicit claim: it restores the residual
cash that was set aside for receivers when the funding accrued, and the rest
of it belongs to LP residual cash. Borrow alone invokes its revenue split.

After capitalization, the action applies its size mutation and any realized
PnL, pays its selected keeper reward, and collects a closing fee when the
action is a profitable decrease. Every index snapshot is then retaken from the
current indices.

For a terminal close, liquidation, or ADL:

```text
function collect_up_to_position_value(
    position,
    side,
    ledger,
    requested
):
    collected = min(requested, position.stored_collateral)
    remove_position_collateral(position, side, ledger, collected)
    return collected

function settle_terminal_position(inputs):
    credit_received_funding(
        position,
        side,
        market,
        ledger,
        inputs.pending_funding.received
    )

    if inputs.payable_pnl > 0:
        pnl_result = apply_payable_pnl(
            position,
            side,
            ledger,
            inputs.payable_pnl,
            inputs.available_cash_lp_equity
        )
        # pnl_result.unpaid_profit is reported, never carried

    funding_collected = collect_up_to_position_value(
        position,
        side,
        ledger,
        inputs.pending_funding.owed
    )

    if inputs.payable_pnl < 0:
        pnl_loss_collected = collect_up_to_position_value(
            position,
            side,
            ledger,
            abs(inputs.payable_pnl)
        )

    borrow_collected = collect_up_to_position_value(
        position,
        side,
        ledger,
        inputs.pending_borrow
    )
    distribute_borrow_revenue(
        ledger,
        borrow_collected,
        inputs.global_config
    )

    pay the reward selected by
        keeper_reward_for(inputs.action_kind, inputs.global_config),
        from the source §5.10 assigns it; a voluntary close, TP, SL, or
        ADL pays min(reward, position.stored_collateral) (§3.5)

    if inputs.close_reason permits closing fee:
        closing_fee = calculate_closing_fee(
            max(inputs.payable_pnl, 0),
            inputs.pending_funding,
            inputs.pending_borrow,
            inputs.keeper_reward,
            inputs.market_config
        )

        closing_collected = min(
            closing_fee.collectible,
            position.stored_collateral
        )

        remove_position_collateral(
            position,
            side,
            ledger,
            closing_collected
        )
        distribute_open_close_revenue(
            ledger,
            closing_collected,
            inputs.global_config
        )

    trader_payout = position.stored_collateral
    remove_position_collateral(
        position,
        side,
        ledger,
        trader_payout
    )
    deliver_to_owner(ledger, owner, trader_payout)          # §6.12

    report every unpaid senior amount and uncollectible PnL
    remove complete position exposure and state
```

`collect_up_to_position_value` reduces position collateral by the smaller of
the requested amount and the value available at that priority. A voluntary
partial action never uses this capped helper: it either pays senior items in
full or reverts. Liquidation's keeper reward can use LP backing after position
value is exhausted; ordinary keeper payments follow their action-specific
eligibility rules.

### 6.11 Distribute collected revenue

Opening and closing fee distribution:

```text
function distribute_open_close_revenue(
    ledger,
    collected_fee,
    global_config
):
    require collected_fee >= 0

    lp_amount = mul_div_floor(
        collected_fee,
        global_config.fee_lp_revenue_share_bps,
        BPS
    )

    protocol_amount = collected_fee - lp_amount
    ledger.protocol_claimable_total += protocol_amount

    return RevenueSplit {
        lp_amount,
        protocol_amount
    }
```

The fee must already have been removed from position collateral or action
escrow. The LP amount receives no stored credit because it is the remaining
residual.

Borrow distribution:

```text
function distribute_borrow_revenue(ledger, collected_borrow, global_config):
    lp_amount = mul_div_floor(
        collected_borrow,
        global_config.borrow_lp_revenue_share_bps,
        BPS
    )

    protocol_amount = collected_borrow - lp_amount
    ledger.protocol_claimable_total += protocol_amount

    return RevenueSplit {
        lp_amount,
        protocol_amount
    }
```

Funding never calls either revenue-distribution function.

### 6.12 Pay a keeper reward

```text
function keeper_reward_for(action_kind, global_config):
    match action_kind:
        MarketOpen  -> keeper_open_reward
        LimitOpen   -> keeper_limit_order_reward
        Decrease    -> keeper_decrease_reward
        Close       -> keeper_close_reward
        TakeProfit  -> keeper_tp_reward
        StopLoss    -> keeper_sl_reward
        Expiry      -> keeper_expiry_reward
        Liquidation -> keeper_liquidation_reward
        ADL         -> keeper_adl_reward
        LpResolve   -> keeper_lp_resolve_reward
```

Pay from action escrow:

```text
function pay_keeper_from_escrow(action, ledger, keeper, reward):
    require action.escrowed_collateral >= reward

    action.escrowed_collateral -= reward
    ledger.action_escrow_total -= reward
    transfer_cash(keeper, reward)
```

Pay from position collateral:

```text
function pay_keeper_from_position(position, side, ledger, keeper, reward):
    require position.stored_collateral >= reward

    remove_position_collateral(position, side, ledger, reward)
    transfer_cash(keeper, reward)
```

Liquidation pays the configured reward as far as its sources reach:

```text
function pay_liquidation_keeper(
    position,
    side,
    ledger,
    physical_cash,
    keeper,
    reward
):
    from_position = min(position.stored_collateral, reward)
    remove_position_collateral(position, side, ledger, from_position)

    # equity measured after from_position has left the vault: the position's
    # claim has already fallen by it, so the pre-payment balance overstates
    # the backstop by exactly that amount
    lp_backstop = min(
        reward - from_position,
        derive_cash_lp_equity(ledger, physical_cash - from_position)
    )

    paid = from_position + lp_backstop
    transfer_cash(keeper, paid)

    return KeeperPayment {
        from_position,
        from_lp_backstop: lp_backstop,
        unpaid: reward - paid
    }
```

No keeper payment creates a keeper claim or reserve entry. A reverted action
reverts the cash transfer and its source debit together.

Pay an owner — a trader payout or an escrow refund — whose claim label has
already been removed:

```text
function deliver_to_owner(ledger, owner, amount):
    if amount == 0:
        return
    if try_transfer_cash(owner, amount) succeeds:
        return
    unclaimed_payout[owner]       += amount
    ledger.unclaimed_payout_total += amount
    emit payout-deferred result(owner, amount)
```

The transfer is attempted, not required (§12.1). A keeper payment stays a plain
transfer: the keeper names the address it is paid at, and a keeper who cannot
receive fails only their own call.

### 6.13 Update exposure aggregates

Derive new exposure from the execution price and market risk factor:

```text
function derive_added_exposure(
    direction,
    current_size,
    current_risk_units,
    size_added,
    price,
    market_config
):
    require size_added > 0
    require price > 0

    if direction == Long:
        base_added = mul_div_floor(
            size_added,
            PRICE_PRECISION,
            price
        )
    else:
        base_added = mul_div_ceil(
            size_added,
            PRICE_PRECISION,
            price
        )

    resulting_size = current_size + size_added
    risk_after = mul_div_floor(
        resulting_size,
        market_config.market_risk_factor_bps,
        BPS
    )

    require risk_after >= current_risk_units
    risk_added = risk_after - current_risk_units

    require base_added > 0
    require risk_added > 0

    return AddedExposure {
        size_added,
        base_added,
        risk_added
    }
```

Adding exposure:

```text
function add_exposure(position, side, ledger, size_added, base_added, risk_added):
    position.size += size_added
    position.base_exposure += base_added
    position.risk_units += risk_added

    side.size_open_interest += size_added
    side.base_exposure += base_added
    side.risk_units += risk_added

    ledger.total_risk_units += risk_added
```

Opening also increments `open_position_count`. A full removal decrements it.

For a partial decrease:

```text
function derive_partial_removal(position, size_removed, market_config):
    require 0 < size_removed < position.size
    # base_after > 0 and risk_after > 0 are required below (§5.5)

    size_after = position.size - size_removed

    base_after = mul_div_floor(
        position.base_exposure,
        size_after,
        position.size
    )

    risk_after = mul_div_floor(
        size_after,
        market_config.market_risk_factor_bps,
        BPS
    )

    require base_after > 0 and risk_after > 0

    return Removal {
        size_removed,
        base_removed: position.base_exposure - base_after,
        risk_removed: position.risk_units - risk_after,
        size_after,
        base_after,
        risk_after
    }
```

Apply the same removal to the position, its side, and global risk:

```text
position.size = removal.size_after
position.base_exposure = removal.base_after
position.risk_units = removal.risk_after

side.size_open_interest -= removal.size_removed
side.base_exposure -= removal.base_removed
side.risk_units -= removal.risk_removed

ledger.total_risk_units -= removal.risk_removed
```

A full close removes the exact remaining size, base exposure, and risk units;
it never performs proportional rounding. After every mutation, enforce global
capacity and the market side's size and base caps where the action adds risk,
and refresh the funding display from the resulting open interest (§6.2).

#### 6.13.1 Fee snapshot sums

A side's `funding_snapshot_sum` and `borrow_snapshot_sum` (§4.4) follow its
positions through two operations and nothing else:

```text
function detach_fee_snapshots(position, side):
    side.funding_snapshot_sum -= position.size       * position.funding_paid_snapshot
    side.borrow_snapshot_sum  -= position.risk_units * position.borrow_index_snapshot

function attach_fee_snapshots(position, side):
    side.funding_snapshot_sum += position.size       * position.funding_paid_snapshot
    side.borrow_snapshot_sum  += position.risk_units * position.borrow_index_snapshot
```

Every settlement of a position detaches it first, before its pending amounts
are collected or its size, risk units or snapshots change, and attaches it
last, with its new values, if it survives. A new position is attached once
its snapshots are taken. A position that closes is never re-attached. Apart
from the reset below, these are the only writers of the sums, and they run in
the open path and the one settlement path (§6.13), which are also the only
places a position's size, risk units or snapshots are written.

A side with no open interest has no positions and both sums are zero. The
implementation writes zero there rather than asserting it, so that a defect
in this bookkeeping could misprice a share until the side next empties but
could never block a close.

### 6.14 Refresh utilization and the borrow rate

```text
function calculate_utilization_bps(total_risk_units, cash_lp_equity):
    if total_risk_units == 0:
        return 0

    if cash_lp_equity <= 0:
        return BPS

    return min(
        mul_div_floor(total_risk_units, BPS, cash_lp_equity),
        BPS
    )

function refresh_borrow_rate(ledger, physical_cash, global_config):
    equity = derive_cash_lp_equity(ledger, physical_cash)
    utilization = calculate_utilization_bps(
        ledger.total_risk_units,
        equity
    )

    u = mul_div_floor(utilization, INDEX_PRECISION, BPS)
    variable_factor = mul_div_floor(u, u, INDEX_PRECISION)

    ledger.current_borrow_rate =
          global_config.base_borrow_rate_bps_day * INDEX_PRECISION
        + global_config.max_variable_borrow_bps_day * variable_factor
```

`current_borrow_rate` is bps per day at `INDEX_PRECISION` (§4.2), and both
addends are formed at that scale before they are summed. The base rate is a
plain bps number and is scaled explicitly; the variable term is a bps number
multiplied by an already-scaled factor, so it arrives at the same scale
without a second multiplication. At full utilization with the initial
parameters the result is `275 * INDEX_PRECISION`.

`u` is converted to `INDEX_PRECISION` before squaring rather than written as
`utilization / BPS`, which as an integer division would collapse to `0` or `1`.
The square is exact at every utilization the curve can reach, so this function
introduces no approximation at all. Refresh runs after every completed mutation
that changes total risk units, physical cash, or any non-LP claim affecting
cash LP equity, which is why its cost matters.

### 6.15 Evaluate liquidation eligibility

```text
function evaluate_liquidation(
    position,
    market,
    ledger,
    price,
    physical_cash,
    global_config
):
    pending_funding = calculate_pending_funding(position, market)
    pending_borrow = calculate_pending_borrow(position, ledger)

    raw_pnl = calculate_raw_pnl(
        position.direction,
        position.size,
        position.base_exposure,
        price
    )

    payable_pnl = calculate_payable_pnl(
        raw_pnl,
        side_for(position)
    )

    effective = calculate_effective_collateral(
        position,
        payable_pnl,
        pending_funding,
        pending_borrow
    )

    maintenance = mul_div_ceil(
        position.size,
        market.config.maintenance_margin_bps,
        BPS
    )

    threshold = max(
        maintenance,
        global_config.keeper_liquidation_reward
    )

    return LiquidationAssessment {
        liquidatable: effective <= threshold,
        insolvent: effective < 0,
        effective_collateral: effective,
        threshold,
        payable_pnl,
        pending_funding,
        pending_borrow
    }
```

The indices and risk state must be current at the assessment timestamp. The
same assessment object is reused by liquidation settlement so eligibility and
payment cannot use different prices or fee snapshots.

### 6.16 Evaluate ADL state

Evaluate each market side from its aggregate positive PnL relative to cash LP
equity:

```text
function evaluate_side_risk_state(side, market_config, price, cash_lp_equity):
    raw_side_pnl = calculate_raw_pnl(
        side.direction,
        side.size_open_interest,
        side.base_exposure,
        price
    )

    positive_pnl = max(raw_side_pnl, 0)

    if positive_pnl == 0:
        pnl_factor_bps = 0
    else if cash_lp_equity == 0:
        pnl_factor_bps = BPS
    else:
        pnl_factor_bps = mul_div_floor(
            positive_pnl,
            BPS,
            cash_lp_equity
        )

    if pnl_factor_bps >= market_config.hard_cap_pnl_factor_bps:
        next_state = HardCap
    else if pnl_factor_bps >= market_config.adl_pnl_factor_bps:
        next_state = ADL
    else if pnl_factor_bps >= market_config.warning_pnl_factor_bps:
        next_state = Warning
    else if side.risk_state != Normal
         and pnl_factor_bps >= market_config.recovery_pnl_factor_bps:
        next_state = Warning
    else:
        next_state = Normal

    return SideRiskAssessment {
        previous_state: side.risk_state,
        next_state,
        positive_pnl,
        pnl_factor_bps
    }
```

Applying a transition updates the stored side state and adjusts
`restricted_market_side_count` if the side crosses between `Normal` and a
restricted state. Two transitions additionally move the payout factor:

```text
entering HardCap from any other state:
    snapshot_hard_cap_factor(side, market_config, price, cash_lp_equity)

remaining in HardCap, when the side has grown past its band:
    if side_positive_pnl >= mul_div_floor(
           side.hard_cap_reference_pnl,
           BPS + global_config.hard_cap_relatch_band_bps,
           BPS
       ):
        snapshot_hard_cap_factor(side, market_config, price, cash_lp_equity)

leaving HardCap for any other state:
    side.hard_cap_payout_factor = INDEX_PRECISION
    side.hard_cap_reference_pnl = 0
```

The re-latch condition is one-directional: it fires only when the side's
positive PnL has *grown* past the band. A side whose profit falls while it
stays latched keeps its factor, because lowering the denominator would raise
the factor and pay later exits more than earlier ones for no reason the vault
benefits from. Recovery is what the state machine already handles, through
`recovery_pnl_factor_bps` and the transition out of `HardCap`.

No other transition touches it, and no settlement recomputes it. A side that
stays latched in `HardCap` across many settlements keeps the factor it was
given on entry (§6.5).

ADL execution uses one assessment snapshot for candidate eligibility, payable
PnL, keeper reward, and exposure removal.

#### 6.16.1 What a risk state restricts

A side's risk state answers one question: may this side take on more exposure?

```text
function side_accepts_new_exposure(side):
    return not ledger.paused
       and side.risk_state in { Normal, Warning }
```

A pause is folded into this one predicate rather than checked separately at
every call site, so pausing behaves as a vault-wide restricted state; §12.2
explains what follows from that.

This is the predicate §7.2 and §7.8 call "market still accepts new exposure",
and it is evaluated on the side the action would add to, after the risk state
has been refreshed from the action's own price snapshot.

The states mean:

| State | New exposure on this side | Meaning |
|---|---|---|
| `Normal` | Allowed | Aggregate profit on this side is a small fraction of LP equity |
| `Warning` | Allowed | Elevated, and the side cannot return to `Normal` until it falls below the recovery threshold |
| `ADL` | Blocked | Forced deleveraging of this side is permitted |
| `HardCap` | Blocked | Payouts on this side are additionally scaled by the side factor |

Two consequences are deliberate. `Warning` restricts nothing by itself: it
makes recovery sticky, keeping a side latched until its factor falls below
`recovery_pnl_factor_bps` so it cannot oscillate in and out of restriction on
small price moves. And the opposite side is never restricted by this side's
state, because opening against a restricted side reduces skew and reduces that
side's net aggregate PnL — the trade that resolves the condition. Blocking
both sides would leave closure as the only path back to `Normal`.

`restricted_market_side_count` counts every side that is not `Normal`, so a
nonzero count means at least one side is latched, not that one is blocking. It
is the cheap global reader that avoids scanning the market registry; the
blocking question is answered per side by `side_accepts_new_exposure`.

Candidate selection for ADL is specified with the user-facing operation in
§7.14 rather than hidden inside this pure assessment.

### 6.17 Release residual accounting dust

Dust is assigned by explicit rules rather than accumulated in an ownerless
bucket:

```text
function release_market_receiver_residue(market, ledger):
    require market.long.size_open_interest == 0
    require market.short.size_open_interest == 0

    residue = market.pending_receiver_funding
    require ledger.pending_receiver_funding_total >= residue
    market.pending_receiver_funding = 0
    ledger.pending_receiver_funding_total -= residue
    # With no position left in this market, the released residue has no
    # receiver owner and becomes LP residual equity.
```

Cumulative indices and the checkpoint timestamp remain unchanged. A side
whose open interest is zero has its fee snapshot sums written to zero at the
same point (§6.13.1).

When no position remains anywhere:

```text
function verify_no_final_receiver_residue(ledger):
    require ledger.open_position_count == 0
    require ledger.pending_receiver_funding_total == 0
```

Fee split residue goes to the protocol because protocol revenue is calculated
as the amount collected minus the floored LP share. Proportional
position reductions assign their rounding difference to the removed exposure,
and a final close removes every remainder. In a clean terminal vault, the final
LP withdrawal may receive all residual cash LP equity so virtual share
quantities cannot strand ownerless cash.

## 7. User-facing operations

### 7.0 Common predicates and terminal helpers

Every operation executes atomically and processes one action. A settlement
caller cannot submit an array or combine unrelated opens, closes,
liquidations, or ADL actions in one call.

The two operations that must run before any of the rest — initializing the
vault and registering a market — are specified last, in §7.18, because every
value they establish is defined by the sections in between.

`require keeper authorization` means the caller authenticates the address that
will receive the reward. `require keeper role` additionally requires that
address to hold `KEEPER` (§12.3). The role is required to settle a market or
limit entry and to execute take-profit, stop-loss, and ADL. A decrease or
close requires it only during its grace period:

```text
KEEPER_GRACE_SECONDS = 300

grace_elapsed(action) = now >= action.execute_after + KEEPER_GRACE_SECONDS

settle a decrease or close:
    require keeper authorization
    require grace_elapsed(action) or caller holds KEEPER
```

Liquidation, expired-entry cleanup, index checkpoints, and LP request
resolution require keeper authorization only.

Price-sensitive trader actions use these common predicates:

```text
fresh_for_commit = fill_observed_at > commit_observed_at
               and fill_observed_at > created_at          # §8.6
delay_satisfied  = now >= execute_after

entry_price_allowed(direction, price, acceptable_price):
    acceptable_price == 0
    or (direction == Long  and price <= acceptable_price)
    or (direction == Short and price >= acceptable_price)

exit_price_allowed(direction, price, acceptable_price):
    acceptable_price == 0
    or (direction == Long  and price >= acceptable_price)
    or (direction == Short and price <= acceptable_price)
```

An eligible untriggered limit or position trigger remains pending and pays no
reward. A market-style pending action normally uses its first eligible attempt
as its only attempt: an expected deterministic failure consumes the action,
pays the configured action reward, refunds any action escrow, and returns a
terminal failure result. The explicit `RequiresLiquidation` safety outcome
remains non-terminal. An unexpected invariant failure reverts and leaves the
action unchanged.

The terminal entry-failure helper is:

```text
function fail_entry_action(action, ledger, keeper, reward, reason):
    pay_keeper_from_escrow(action, ledger, keeper, reward)

    refund = action.escrowed_collateral
    action.escrowed_collateral = 0
    ledger.action_escrow_total -= refund
    deliver_to_owner(ledger, action.owner, refund)          # §6.12

    remove pending action
    refresh global borrow rate after checkpoint and claim changes
    store affected market and ledger
    emit terminal failure result(reason, reward, refund)

    return Failed
```

It never charges an opening fee or creates exposure.

The corresponding terminal helper for a decrease or close is:

```text
function fail_position_action(action, position, keeper, reward, reason):
    require position is not liquidatable

    payable_reward = min(
        reward,
        max(0, position.stored_collateral - min_collateral),
        max(0, effective_collateral - liquidation_threshold - 1)
    )

    if payable_reward > 0:
        pay_keeper_from_position(
            position, side, ledger, keeper, payable_reward
        )

    if action.escrowed_collateral > 0:
        refund complete action escrow to owner through deliver_to_owner

    clear position.pending_mutation_action_id
    remove pending action
    refresh market risk state and global borrow rate
    store position, market, and ledger
    emit terminal failure result(reason, payable_reward, refund)

    return Failed
```

If the position is already liquidatable, the attempted voluntary settlement
returns `RequiresLiquidation` without consuming the action or paying a reward.
That outcome is correct and stays non-terminal: the liquidation path will
remove the position and supersede the action.

An eligible attempt on a position that is *not* liquidatable is always
terminal. The reward is variable, the finality is not. The keeper receives
whatever the position can pay without dropping below minimum collateral or
into liquidation, which may be less than the configured reward and may be
zero; the action is consumed either way.

Refusing to terminate when the full reward is unpayable would leave an
eligible action pending while `pending_mutation_action_id` blocks every
further decrease or close on that position until its owner could cancel it
(§8.4). It would also break first-attempt finality: an action that survives an
eligible attempt is a free retry.

The variable cap is not exploitable. Suppressing the reward requires holding a
position at minimum collateral or at its liquidation threshold, one tick from
liquidation, which cannot be maintained as a strategy; the saving is at most
one fixed reward per action. Keepers may skip an action whose payable reward
is too small; once the grace period has passed the owner can settle it
themselves or cancel it to clear the slot (§8.4). No keeper reward is escrowed
at position-action creation.

### 7.1 Create a market-open order

```text
function create_market_open_order(owner, request):
    require owner authorization
    require not paused
    require side_accepts_new_exposure(target side)   # §6.16.1
    require request.size > 0
    require request.submitted_collateral > 0
    validate direction, acceptable price, and optional TP/SL prices

    execute_after =
        now + market.config.order_execution_delay_seconds
    require request.expires_at > execute_after
    require request.expires_at <= now + max_market_order_lifetime_seconds

    opening_fee = calculate_opening_fee(request.size, market.config)
    keeper_reward = global_config.keeper_open_reward

    require request.submitted_collateral
        >= opening_fee + keeper_reward + global_config.min_collateral
    require request.submitted_collateral
        >= global_config.keeper_expiry_reward

    require request.submitted_collateral
        - opening_fee
        - keeper_reward
        >= ceil(request.size * market.config.initial_margin_bps / BPS)

    commit_price = read_stamped_price(request.market_id)

    base_added = base exposure of request.size at commit_price   # §2.6
    require base_added > 0 and resulting risk units > 0
    require side.size_open_interest + request.size <= side size cap
        and side.base_exposure + base_added <= side base cap
        # else revert ExposureCapExceeded

    transfer_cash_from(
        owner,
        vault,
        request.submitted_collateral
    )

    action_id = consume_next_action_id()
    store PendingAction {
        action_id,
        owner,
        market_id: request.market_id,
        kind: MarketOpen,
        created_at: now,
        execute_after,
        commit_observed_at: commit_price.observed_at,
        payload: MarketOpen {
            direction: request.direction,
            size: request.size,
            submitted_collateral: request.submitted_collateral,
            acceptable_price: request.acceptable_price,
            expires_at: request.expires_at,
            take_profit: request.take_profit,
            stop_loss: request.stop_loss
        },
        escrowed_collateral: request.submitted_collateral
    }

    ledger.action_escrow_total += request.submitted_collateral
    emit market-open commitment
    return action_id
```

Creation performs structural and collateral checks but does not reserve vault
capacity, choose an execution price, collect an opening fee, pay a keeper, or
create a position.

The side caps are checked here against the open interest that stands at
creation, and again at settlement against the open interest that stands then
(§8.8). The creation check reserves nothing; it refuses an order that could
not fit, before its collateral is escrowed and before a failed settlement
would charge it a keeper reward. Orders pending on the same side are not
counted, so several can be accepted against the same remaining room and only
those that still fit at settlement succeed.

The market order is binding after creation. Its owner cannot cancel it before
execution or expiry.

### 7.2 Settle a market-open order

```text
function settle_market_open(action_id, keeper):
    require keeper role
    action = load pending MarketOpen action
    if now >= action.expires_at:
        return Expired without state change or reward
    if now < action.execute_after:
        return NotReady without state change or reward

    fill = read_stamped_price(action.market_id)

    if not fresh_for_commit(fill, action):
        return NotReady without state change or reward

    accrue_global_borrow(ledger, now)
    accrue_market_funding(ledger, market, now, global_config)
    evaluate and apply current market risk state

    reward = global_config.keeper_open_reward
    opening_fee = calculate_opening_fee(action.size, market.config)
    collateral_after_charges =
        action.escrowed_collateral - reward - opening_fee

    exposure = derive_added_exposure(
        action.direction,
        0,
        0,
        action.size,
        fill.price,
        market.config
    )
```

Run a complete preflight against the hypothetical post-settlement state:

```text
expected checks:
    entry_price_allowed(action.direction, fill.price,
                        action.acceptable_price)
    side_accepts_new_exposure(target side)          # §6.16.1
    collateral_after_charges >= min_collateral
    collateral_after_charges >= initial_margin(action.size)
    resulting global risk is within capacity
    resulting market side is within size and base caps
    resulting position is healthy after every charge
```

If any expected check fails, call `fail_entry_action` with
`keeper_open_reward`. The first eligible attempt is terminal.

`derive_added_exposure`'s positivity requirements are part of that preflight:
a committed size that moves no base exposure or no risk units at the fill
price fails as `SizeTooSmall`. Creation rejects dust against the commitment
price, but a fill that moved far enough can still round an admitted size to
zero, and a revert there would keep the commitment alive as a free retry.

On success:

```text
pay_keeper_from_escrow(action, ledger, keeper, reward)

action.escrowed_collateral -= opening_fee
ledger.action_escrow_total -= opening_fee
distribute_open_close_revenue(
    ledger,
    opening_fee,
    global_config
)

position_id = consume_next_position_id()
create zeroed position identity

position_collateral = action.escrowed_collateral
action.escrowed_collateral = 0
ledger.action_escrow_total -= position_collateral
add_position_collateral(position, side, ledger, position_collateral)

add_exposure(
    position,
    side,
    ledger,
    exposure.size_added,
    exposure.base_added,
    exposure.risk_added
)
ledger.open_position_count += 1

position.opened_at = now
position.pending_mutation_action_id = None

snapshot funding indices from current market indices
refresh market display and risk state
refresh_borrow_rate(ledger, physical_cash, global_config)
start_borrow_window(position, ledger)

if take-profit or stop-loss was requested:
    attach each trigger using:
        committed_at = now
        execute_after = now + current market delay
        commit_observed_at = fill.observed_at

remove pending action
store position, market, and ledger atomically
emit position-opened and action-settled results
return position_id
```

The successful fill observation becomes the commitment cursor for attached
exit triggers. They cannot use the same observation that opened the position.

### 7.3 Create a limit-open order

Limit creation performs the same authorization, collateral transfer, static
margin checks, and escrow accounting as market-open creation, substituting
`keeper_limit_order_reward` for `keeper_open_reward` and requiring escrow to
cover `keeper_expiry_reward` as well. It bounds `expires_at` by
`max_order_lifetime_seconds` rather than by the market-entry cap, because a
resting order is meant to rest (§8.5). It additionally requires a positive
trigger price and freezes the trigger direction relative to the authenticated
commit price:

```text
function create_limit_open_order(owner, request):
    validate, check side caps, and escrow exactly as market-open creation, except
    require request.expires_at <= now + max_order_lifetime_seconds
    require request.trigger_price > 0

    commit_price = read_stamped_price(request.market_id)

    trigger_above = request.trigger_price >= commit_price.price

    store PendingAction {
        kind: LimitOpen,
        commit_observed_at: commit_price.observed_at,
        execute_after: now + market delay,
        payload: LimitOpen {
            direction,
            size,
            submitted_collateral,
            acceptable_price,
            trigger_price,
            trigger_above,
            expires_at,
            take_profit,
            stop_loss
        },
        escrowed_collateral: submitted_collateral
    }
```

The owner can cancel this pending order. No capacity is reserved and no fee or
reward is collected at creation.

### 7.4 Settle a limit-open order

```text
function settle_limit_open(action_id, keeper):
    require keeper role
    action = load pending LimitOpen action
    if now >= action.expires_at:
        return Expired without state change or reward
    if now < action.execute_after:
        return NotReady without state change or reward

    fill = read_stamped_price(action.market_id)

    if not fresh_for_commit(fill, action):
        return NotReady without state change or reward

    trigger_crossed =
        if action.trigger_above:
            fill.price >= action.trigger_price
        else:
            fill.price <= action.trigger_price

    if not trigger_crossed:
        return Pending without state change or reward
```

Once triggered, checkpoint, preflight, and settle exactly like a market open,
with these substitutions:

```text
keeper reward = keeper_limit_order_reward
action kind    = LimitOpen
```

A triggered attempt that fails slippage, capacity, margin, exposure caps, or
another expected execution check is terminal. It pays the limit reward from
escrow, refunds the remainder, charges no opening fee, and creates no position.
An untriggered observation does not consume the order.

### 7.5 Cancel a limit order

```text
function cancel_limit_open(action_id, owner):
    require owner authorization
    action = load pending LimitOpen action
    require action.owner == owner
    require now < action.expires_at

    refund = action.escrowed_collateral
    action.escrowed_collateral = 0
    ledger.action_escrow_total -= refund

    remove pending action
    deliver_to_owner(ledger, owner, refund)

    emit action-cancelled result
    return refund
```

Cancellation is allowed only before expiry and before successful execution
removes the pending record. It pays no keeper reward and no opening fee.
Market-open orders do not expose this operation.

### 7.6 Clean up an expired order

Expiry uses one exact boundary:

```text
executable = now < expires_at
expired    = now >= expires_at
```

```text
function clean_expired_entry(action_id, keeper):
    require keeper authorization
    action = load pending MarketOpen or LimitOpen action
    require now >= action.expires_at

    reward = global_config.keeper_expiry_reward
    pay_keeper_from_escrow(action, ledger, keeper, reward)

    refund = action.escrowed_collateral
    action.escrowed_collateral = 0
    ledger.action_escrow_total -= refund

    remove pending action
    deliver_to_owner(ledger, action.owner, refund)

    emit action-expired result(reward, refund)
```

Expiry cleanup charges no opening fee and creates no position. Entry creation
must have guaranteed enough escrow for this reward.

### 7.7 Add collateral

A pure collateral addition is immediate because it adds no price exposure and
cannot exploit a stale execution price:

```text
function add_collateral(position_id, owner, amount):
    require owner authorization
    require amount > 0

    position = load position
    require position.owner == owner

    accrue_global_borrow(ledger, now)
    accrue_market_funding(ledger, market, now, global_config)

    transfer_cash_from(owner, vault, amount)
    add_position_collateral(position, side, ledger, amount)

    derive current health for reporting
    refresh_borrow_rate(ledger, physical_cash, global_config)
    store position, market, and ledger atomically
```

Because physical cash and the position claim increase by the same amount, cash
LP equity and the borrow rate ordinarily remain unchanged. The checkpoints
still preserve one consistent timestamp for health reporting.

This action charges no opening fee or keeper reward. It does not settle funding
or borrow, retake any index snapshot, or
restart the minimum-position-lifetime clock. A liquidatable owner may use this
path to rescue the position before a liquidation transaction succeeds.

### 7.8 Create and settle an increase

*Removed in `b42e5fe`.* Position mutations are decrease (§7.9) and close (§7.10) only. Neither escrows collateral, so a pending mutation has nothing to refund when it is superseded.

### 7.9 Create and settle a decrease

Creation records a binding market-style removal:

```text
function create_decrease(position_id, owner, size_removed, acceptable_price):
    require owner authorization
    position = load position
    require position.owner == owner
    require position.pending_mutation_action_id is None
    require 0 < size_removed < position.size
    removal = derive_partial_removal(position, size_removed, market.config)
        # rejects a survivor with zero base or zero risk units

    commit = read_stamped_price(position.market_id)
    action_id = consume_next_action_id()

    store Decrease action with size_removed, acceptable_price,
        commit.observed_at, and execute_after
    position.pending_mutation_action_id = action_id
    return action_id
```

Successful settlement:

```text
function settle_decrease(action_id, keeper):
    require keeper authorization
    load matching action and position
    require grace_elapsed(action) or keeper holds KEEPER    # §7.0
    if now < action.execute_after:
        return NotReady without state change or reward
    if now < position.opened_at + min_position_lifetime:
        return NotReady without state change or reward

    fill = read_stamped_price(position.market_id)
    if not fresh_for_commit(fill, action):
        return NotReady without state change or reward

    accrue global borrow and market funding to now
    evaluate and apply current market risk state
    calculate pending funding and borrow
    if position is liquidatable at this snapshot:
        return RequiresLiquidation without state change or reward

    if not exit_price_allowed(position.direction, fill.price, acceptable):
        return fail_position_action(
            action,
            position,
            keeper,
            keeper_decrease_reward,
            Slippage
        )

    removal = derive_partial_removal(
        position,
        action.size_removed,
        market.config
    )
    raw_pnl = calculate_raw_pnl(
        position.direction,
        removal.size_removed,
        removal.base_removed,
        fill.price
    )
    payable_pnl = calculate payable PnL for the removed exposure

    preflight full capitalization, keeper reward, closing fee,
        remaining health, minimum collateral, a non-zero surviving base and
        risk, and that cash LP equity covers the payable profit to be
        credited

    if an expected preflight check fails:
        return fail_position_action(
            action,
            position,
            keeper,
            keeper_decrease_reward,
            failed_check
        )
```

On success:

```text
senior = capitalize_for_surviving_mutation(
    position,
    side,
    ledger,
    market,
    pending_funding,
    pending_borrow,
    global_config
)

pnl_result = apply_payable_pnl(
    position,
    side,
    ledger,
    payable_pnl,
    cash_lp_equity
)
require pnl_result.uncollectible_loss == 0
require pnl_result.unpaid_profit == 0

reward = keeper_decrease_reward
pay_keeper_from_position(position, side, ledger, keeper, reward)

closing = calculate_closing_fee(
    max(payable_pnl, 0),
    pending_funding,
    pending_borrow,
    reward,
    market.config
)

closing_collected = min(closing.collectible, position.stored_collateral)
remove_position_collateral(position, side, ledger, closing_collected)
distribute_open_close_revenue(
    ledger,
    closing_collected,
    global_config
)

apply removal to position, side, and global risk aggregates

require surviving position collateral >= min_collateral
require surviving effective collateral > liquidation_threshold

snapshot funding indices for resulting size
refresh market display and risk state
refresh_borrow_rate(ledger, physical_cash, global_config)
start_borrow_window(position, ledger)

clear reverse reference
remove pending action
store state and emit decrease result
```

Realized residual profit remains position collateral. A separate immediate
collateral-withdrawal operation is not part of this decrease.

The dust rule is checked at creation. The removal split depends only on the
position's size and base, neither of which can change while the decrease holds
the position's one mutation slot, so the check is exact there rather than a
projection. A survivor with zero base exposure and zero risk units would pay no
borrow, could never be liquidated or deleveraged, and would keep its market
from ever emptying — blocking deregistration and any risk-factor change for
the price of one unit of size.

Three guards keep this path and the terminal path from diverging.
`uncollectible_loss == 0` enforces §6.5: a surviving position may never carry
a loss its collateral could not absorb, so the action reverts rather than
leaving the deficit attached. `unpaid_profit == 0` is its mirror: a surviving
position may not realize profit the vault could not pay, because unlike a
terminal settlement it has no result in which to report the shortfall and its
closing fee would be computed from profit that was never credited. The
decrease preflight therefore checks that cash LP equity covers the payable
profit, and the action takes the ordinary expected-failure path if it does
not. The `min` against stored collateral mirrors §6.10 so both paths debit the
same way; preflight already guarantees the fee is payable, so it is defence in
depth, not a licence to collect a partial fee where a full one was due.

### 7.10 Create and settle a voluntary close

Creation is identical to decrease creation except the action kind is `Close`
and no size is stored; it always targets the position's complete remaining
exposure at settlement.

```text
function create_close(position_id, owner, acceptable_price):
    require owner authorization and position ownership
    require position.pending_mutation_action_id is None

    commit = read_stamped_price(position.market_id)
    create Close action with commit cursor and execute-after timestamp
    set position.pending_mutation_action_id
```

A pending decrease or close that no keeper settled can be withdrawn by its
owner once the grace period has passed:

```text
function cancel_mutation(position_id):
    position = load position
    require owner authorization
    action = load the action named by position.pending_mutation_action_id
        # reverts ActionNotFound when there is none
    require grace_elapsed(action)                # else revert TooEarly

    position.pending_mutation_action_id = None
    remove pending action
    emit action-cancelled result with a zero refund
```

A decrease or close holds no escrow and reserves nothing, so cancellation
moves no cash and pays no reward. It frees the position's one mutation slot;
the owner may then commit a new decrease or close, which takes a new
commitment cursor and a new delay.

Settlement:

```text
function settle_close(action_id, keeper):
    require keeper authorization
    load matching action and position
    require grace_elapsed(action) or keeper holds KEEPER    # §7.0
    if now < action.execute_after:
        return NotReady without state change or reward
    if now < position.opened_at + min_position_lifetime:
        return NotReady without state change or reward

    fill = read_stamped_price(position.market_id)
    if not fresh_for_commit(fill, action):
        return NotReady without state change or reward

    accrue global borrow and market funding to now
    evaluate and apply current market risk state
    calculate pending funding and pending borrow
    calculate raw and payable PnL for the complete position

    assessment = evaluate liquidation from the same snapshot
    if assessment.liquidatable:
        return RequiresLiquidation without state change or reward

    if not exit_price_allowed(position.direction, fill.price, acceptable):
        return fail_position_action(
            action,
            position,
            keeper,
            keeper_close_reward,
            Slippage
        )

    reward = keeper_close_reward
    closing = calculate_closing_fee(
        max(payable_pnl, 0),
        pending_funding,
        pending_borrow,
        reward,
        market.config
    )

    settle_terminal_position with:
        reason = VoluntaryClose
        keeper reward = reward
        closing fee permitted = true

    clear pending action and all attached triggers
    refresh empty-market state if necessary
    release final receiver residue if no position remains
    refresh market risk state and global borrow rate
    store state and emit close result
```

A close at zero or negative payable price PnL pays no closing fee. Funding,
borrow, and the close keeper reward still settle. Any closing-fee amount not
collectible from current settlement profit is waived.

### 7.11 Execute take-profit

The owner may attach, replace, or remove a take-profit instruction without a
keeper:

```text
function set_take_profit(position_id, owner, trigger_price, acceptable_price):
    require owner authorization and position ownership
    require trigger_price > 0

    commit = read_stamped_price(position.market_id)
    position.take_profit = TriggerInstruction {
        trigger_price,
        acceptable_price,
        committed_at: now,
        execute_after: now + market delay,
        commit_observed_at: commit.observed_at
    }

function clear_take_profit(position_id, owner):
    require owner authorization and position ownership
    position.take_profit = None
```

Execution:

```text
function execute_take_profit(position_id, keeper):
    require keeper role
    load position and take-profit instruction
    if now < instruction.execute_after:
        return NotReady without state change or reward
    if now < position.opened_at + min_position_lifetime:
        return NotReady without state change or reward

    fill = read_stamped_price(position.market_id)
    if not fresh_for_commit(fill, instruction):   # created_at = committed_at
        return NotReady without state change or reward

    trigger_crossed =
        (position.direction == Long  and fill.price >= trigger_price)
        or
        (position.direction == Short and fill.price <= trigger_price)

    if not trigger_crossed:
        return Pending without state change or reward

    if not exit_price_allowed(position.direction, fill.price, acceptable):
        return Pending without state change or reward

    checkpoint, evaluate and apply current market risk state, then calculate
        complete-position funding, borrow, and PnL
    if position is liquidatable:
        return RequiresLiquidation without state change or reward
    calculate closing fee using keeper_tp_reward
    settle_terminal_position with reason TakeProfit and closing fee permitted
    invalidate any pending voluntary mutation and refund its escrow
    remove the position and both attached triggers
    perform market, residue, risk-state, and borrow-rate cleanup
    emit take-profit result
```

The execution pays only `keeper_tp_reward`, not a close reward in addition.

### 7.12 Execute stop-loss

Setting and clearing stop-loss uses the same commitment record as take-profit.
Its trigger direction is reversed:

```text
stop_loss_crossed =
    (position.direction == Long  and fill.price <= trigger_price)
    or
    (position.direction == Short and fill.price >= trigger_price)
```

```text
function execute_stop_loss(position_id, keeper):
    require keeper role
    require delay, fresh observation, and trigger, each with the same
        non-terminal outcome as take-profit
    if the minimum position lifetime has not elapsed:
        return NotReady without state change or reward
    if the exit slippage bound is not satisfied:
        return Pending without state change or reward
    checkpoint, evaluate and apply current market risk state, then calculate
        complete-position funding, borrow, and PnL
    if position is liquidatable:
        return RequiresLiquidation without state change or reward
    calculate closing fee using keeper_sl_reward
    settle_terminal_position with reason StopLoss and closing fee permitted
    invalidate any pending voluntary mutation and refund its escrow
    remove the position and both attached triggers
    perform market, residue, risk-state, and borrow-rate cleanup
    emit stop-loss result
```

A losing stop-loss pays no closing fee. A stop-loss can close in profit—for
example, after the trigger was moved above entry—and then pays the normal
closing fee. It pays only `keeper_sl_reward`.

### 7.13 Liquidate a position

Liquidation is open to any account, needs no keeper role, and needs no prior
trader commitment or execution delay:

```text
function liquidate(position_id, keeper):
    require keeper authorization
    load position, market, ledger, and physical cash

    now = authoritative timestamp
    accrue_global_borrow(ledger, now)
    accrue_market_funding(ledger, market, now, global_config)

    price = read_stamped_price(position.market_id)
    evaluate and apply market risk state from this snapshot

    assessment = evaluate_liquidation(
        position,
        market,
        ledger,
        price,
        physical_cash,
        global_config
    )

    require assessment.liquidatable

    settle terminal funding, PnL, and borrow in priority order
    pay keeper_liquidation_reward from remaining position value,
        using LP residual cash for any gap, capped at what exists
    charge no closing fee

    remove complete position exposure and state
    invalidate its pending voluntary mutation and refund any action escrow
    clear attached TP and SL instructions
    reset empty-market state if necessary
    release final receiver residue if no position remains
    refresh market risk state and global borrow rate

    emit liquidation result including:
        effective collateral
        threshold
        keeper reward from position
        keeper reward from LP backstop
        unpaid keeper reward, if the two sources could not cover it
        bad debt and unpaid senior amounts
```

The same price, pending-fee snapshot, and liquidation assessment are used for
eligibility and settlement. The function cannot reassess with a later or
different price midway through the action.

### 7.14 Execute automatic deleveraging

ADL is also a forced action with no trader commitment or execution delay:

```text
function execute_adl(position_id, keeper):
    require keeper role
    load position, market, ledger, and physical cash

    now = authoritative timestamp
    accrue global borrow and market funding
    price = read_stamped_price(position.market_id)

    side_assessment = evaluate_side_risk_state(
        position.side,
        market.config,
        price,
        cash_lp_equity
    )
    require side_assessment.next_state is ADL or HardCap

    position_raw_pnl = calculate raw PnL using the same snapshot
    require position_raw_pnl > 0

    calculate pending funding and borrow
    liquidation_assessment = evaluate_liquidation using the same snapshot
    if liquidation_assessment.liquidatable:
        return RequiresLiquidation without state change or reward

    apply side risk transition
    calculate position payable PnL using the same snapshot

    settle complete position with:
        reason = ADL
        keeper reward = keeper_adl_reward
        reward source = payable position value or stored collateral
        closing fee permitted = false

    remove complete exposure and position state
    invalidate pending voluntary mutation and refund its escrow
    clear attached triggers
    reset empty-market and receiver residue when applicable
    evaluate resulting side risk state
    refresh global borrow rate
    emit ADL result
```

The caller supplies one candidate position. The action processes only that
position. ADL pays no liquidation or close reward in addition to its own fixed
reward.

Candidate selection is deliberately unranked. Any position on the restricted
side with positive raw PnL is eligible, and the protocol does not require the
keeper — an account holding the `KEEPER` role — to pick the largest winner, the most leveraged one, or any particular
order. Ranking would mean either sorting positions on chain, whose cost grows
with the number of traders and which §4.1 rules out for exactly that reason,
or an eligibility rule elaborate enough to need its own accounting. Neither is
worth it here.

What bounds the mechanism is the state gate, not the selection. `require
side_assessment.next_state is ADL or HardCap` is re-evaluated from the current
book on every call, so each execution that removes profitable exposure lowers
the side's PnL factor, and once it falls below `adl_pnl_factor_bps` no further
ADL is permitted on that side. A keeper cannot keep taking positions after the
condition has cleared, and cannot use ADL against a side that was never
restricted.

The accepted cost is fairness between winners: a keeper may take a small
profitable position while a larger one remains open, so being deleveraged is
not proportional to how much of the liability a trader represents. The
protection a trader has is the state gate and the fixed, capped reward, not a
queue position.

### 7.15 Register or change a referrer

*Removed in `5fad1d6`* with the referral program.

### 7.16 Claim referral revenue

*Removed in `5fad1d6`* with the referral program.

### 7.17 Deposit and withdraw LP liquidity

LP actions use a separate delayed FIFO request lifecycle because their share
price depends on a synchronized mark of every active market.

Create a deposit request:

```text
function request_lp_deposit(owner, assets):
    require owner authorization
    require assets > keeper_lp_resolve_reward
    require LP requests are currently allowed      # not paused (§12.2)

    transfer collateral from owner into LP request escrow
        (held by the request contract, not the vault)

    request_id = consume next LP request ID
    store pending Deposit request {
        owner,
        escrowed_amount: assets,
        requested_at: now,
        execute_after: now + lp_request_delay_seconds
    }

    return request_id
```

Create a withdrawal request:

```text
function request_lp_withdrawal(owner, shares):
    require owner authorization
    require shares > 0
    require LP requests are currently allowed      # not paused (§12.2)

    reward = keeper_lp_resolve_reward               # fixed now

    transfer shares from owner into LP request escrow
    transfer reward, in collateral, from owner into LP request escrow

    request_id = consume next LP request ID
    store pending Withdrawal request {
        owner,
        escrowed_amount: shares,
        reward,
        requested_at: now,
        execute_after: now + lp_request_delay_seconds
    }

    return request_id
```

Escrowed shares remain in total supply until successful settlement. Both
kinds of request record the resolve reward in force at creation, so a later
configuration change cannot reprice a queued request.

A withdrawal prepays its reward in collateral because its escrow is shares.
Every request therefore pays whoever resolves it, whatever its size and
whatever its outcome: a request for a single share costs its owner one full
reward, so the queue cannot be filled with requests that are free to make and
unpaid to clear.

Only the FIFO head can resolve:

```text
function resolve_next_lp_request(executor):
    require executor authorization
    request = load request[next_lp_request_to_resolve]
    require request is Pending

    if now < request.execute_after:
        return NotReady without state change or reward
    if vault or protocol is paused:                 # §12.2
        return NotReady without state change or reward

    read every active market's price in this transaction (§12.7.2)
    accrue global borrow and every active market to one timestamp
    derive physical cash, claims, LP equity, synchronized marked NAV,
        free capital, utilization, and risk states
```

Resolution is open to any account and pays the request's recorded reward on
every terminal outcome. A deposit pays it from its asset escrow before
conversion; a withdrawal pays it from the collateral it prepaid at creation.
The reward is what makes prompt resolution somebody's job.

No LP depends on a third party to get their request resolved. `executor` is
any authenticated account, including the request's own owner. Because only the
FIFO head is resolvable, an owner queued behind others clears the queue by
calling the operation once per request ahead of theirs, collecting each
reward on the way, so the manual path funds itself. The keeper reward exists
to make that path unnecessary, not to make it exclusive.

No round-assignment rule pins a request to one specific price round. The
property such a rule would protect is real — whoever picks the settlement
moment picks the NAV, and a withdrawing LP who can choose the moment exits at
an inflated share price and leaves the mark-to-market loss with the LPs who
stay — but it is the same problem as a trader choosing the observation that
fills a market order, and it has the same answer everywhere in this
specification: a mandatory delay fixes the earliest possible moment, and a
fixed reward that any account may take makes someone other than the owner
settle at the first opportunity, so the party with an interest in waiting does
not control the timing. LP resolution needs no role, so here that someone can
be anyone.

The residual exposure is that the guarantee rests on such a resolver existing,
not on a rule naming one round. With a delay measured in hours or a day, the
window in which to act is wide.

Successful deposit settlement uses the pre-deposit state:

```text
resolve_reward = request.reward        # fixed at creation; below the escrow
deposit_assets = request.escrowed_amount - resolve_reward

conversion_assets = marked_vault_nav + 1          # §2.3
conversion_shares = share_supply + SHARE_SCALE

shares_to_mint = mul_div_floor(
    deposit_assets,
    conversion_shares,
    conversion_assets
)

if vault_shortfall > 0
   or any active market side is in ADL or HardCap
   or not deposit_eligible
   or shares_to_mint == 0:
    fail_lp_request(request, executor, reason)

transfer resolve_reward from escrow to the executor
transfer remaining asset escrow into the vault
mint shares_to_mint to owner
mark request Settled and advance FIFO pointer
refresh global borrow rate
```

The reward is deducted before conversion, so the depositor mints shares for
the assets that actually reach the vault and no share is minted against value
paid to the executor.

The conversion uses the same `marked_vault_nav` a withdrawal does. It counts
each losing side's loss and every side's accrued borrow and funding, up to
the collateral behind them, so a deposit does not buy a share of value that
existing LPs have already earned and are about to collect (§2.3).

`deposit_eligible` is the rule `min_deposit_nav_factor_bps` exists for, and it
is a guard on the conversion arithmetic rather than a judgement about market
conditions:

```text
if share_supply == 0:
    deposit_eligible = true
else if cash_lp_equity == 0:
    deposit_eligible = false
else:
    deposit_eligible =
        marked_vault_nav * BPS
            >= cash_lp_equity * min_deposit_nav_factor_bps
```

Minting divides by `marked_vault_nav + 1`. As NAV falls toward zero with
shares still outstanding, that denominator collapses and a deposit of any size
mints an unbounded number of shares, diluting every existing holder to
nothing. The virtual offsets `+1` and `+ SHARE_SCALE` keep the arithmetic
defined, not fair. At the initial `1,000`, deposits stop once what traders are
owed, net of what they owe, reaches nine tenths of cash LP equity, which is the
regime where the conversion actually degenerates.

The gate is set close to that regime on purpose, because every basis point of
extra conservatism here is paid for in the worst possible state. A deposit adds
LP equity and therefore lowers every side's PnL factor — the direction the
vault wants in exactly the conditions that make this gate bind. A value like
`8,000` would stop deposits once the net amount owed to traders reached a
fifth of cash equity, which four winning sides sitting at `4.9%` approach
while every one of them is
merely in `Warning` and nothing is restricted: the vault would refuse rescue
capital in a state it is not even treating as an emergency, for an arithmetic
margin it does not need. The depositor is already protected without the gate,
because marked NAV deducts trader profit before conversion, so
depositing into a vault under stress is priced rather than subsidized. The gate
exists to keep the denominator away from zero, and nothing more.

The first deposit into an empty vault is exempt because there are no holders
to dilute. A vault with shares outstanding and no cash equity accepts no
deposit at all; it is recapitalized by governance or not at all, and this
operation is not the path for it.

Successful withdrawal settlement uses the pre-withdrawal state:

```text
assets_to_pay = mul_div_floor(
    withdrawal_shares,
    marked_vault_nav + 1,
    share_supply + SHARE_SCALE
)

if assets_to_pay > free_lp_capital
   or post-withdraw utilization > max_withdraw_utilization_bps
   or vault_shortfall > 0
   or any active market side is in ADL or HardCap
   or cash_lp_equity - assets_to_pay < min_equity_clear_of_adl:
    fail_lp_request(request, executor, reason)

transfer request.reward from LP request escrow to the executor

burn complete escrowed shares
transfer assets_to_pay from vault to the request router
deliver_or_hold(owner, assets_to_pay)                      # §12.1
mark request Settled and advance FIFO pointer
refresh global borrow rate
```

The payout is priced on marked NAV and limited by cash. Marked NAV counts
value still held as trader collateral (§2.3), so it can exceed cash LP equity
while traders are net losing; every bound in the check above is on cash, and a
withdrawal that would take more than free LP capital fails rather than being
paid in part.

The owner receives every asset the withdrawal releases. The reward was
prepaid, is paid before the vault is called, and never comes from the vault
or from LP equity. A withdrawal that would burn the entire share supply
outside a clean terminal vault also fails.

A withdrawal removes LP equity, and LP equity is the denominator of every
side's PnL factor, so paying one out pushes every side closer to restriction.
It is refused while the vault is short of its claims, while any active side is
in `ADL` or `HardCap`, and when the payout itself would put a side there:

```text
min_equity_clear_of_adl =
    max over active sides with positive_pnl > 0 of
        floor(positive_pnl * BPS / adl_pnl_factor_bps) + 1
```

§6.16 places a side in `ADL` or above exactly when
`floor(positive_pnl * BPS / equity) >= adl_pnl_factor_bps`, so this is the least
equity that keeps every side out. Checking only the state before the payout let
one large withdrawal latch a side into `HardCap` on its way out and haircut
every trader on it — to the benefit of the LPs who stayed. `Warning` does not block it, for the same reason it
does not block new exposure (§6.16.1): it is a latch that makes recovery
sticky, not a stop.

A deposit is refused in the same two states, for a different reason. It adds
LP equity, which lowers every side's factor, and on that argument an earlier
revision did not gate it. But in `HardCap` what LPs owe a side depends on the
order its positions settle, so the share price can be wrong by several percent
of the pool in either direction, and a deposit large enough to lift the side
out of `HardCap` restores the winners' full payout at its own expense (§2.3.2
case 4). In `ADL` the marked value includes a closing fee that forced
deleveraging then waives (case 3). A deposit queued behind
`lp_request_delay_seconds` is not timely rescue capital in any case: forced
deleveraging is what resolves these states, and the request can be made again
once it has. `Warning` blocks neither kind of request.

A failed resolution is an expected terminal outcome, not a revert:

```text
function fail_lp_request(request, executor, reason):
    if request.kind == Deposit:
        reward = request.reward        # fixed at creation
        transfer reward from escrow to the executor
        deliver_or_hold(owner, remaining collateral escrow)    # §12.1
    else:
        reward = request.reward        # prepaid at creation, already paid
        return the complete escrowed shares to the owner

    mark request Failed
    advance the FIFO pointer
    emit the terminal result(reason, reward)
```

A failed *withdrawal* still pays its prepaid reward and returns every escrowed
share: no share is taken from an LP's stake for an outcome they did not
cause, and the executor is paid for clearing the head of the queue either
way.

If the head cannot resolve at all — for example while a live market has no
fresh price — the pause authority may skip it once it has been resolvable for
a day. A skipped request is refunded in full: a deposit's collateral, or a
withdrawal's shares and its prepaid reward.

Failing rather than reverting is what keeps the queue moving. Only the FIFO
head is resolvable, so a `require` here would let one unsatisfiable request —
a withdrawal larger than free capital, or any request while a side is latched
— block every LP behind it for as long as that condition held.

There is no `Expired` outcome: a request that is not yet resolvable stays
`Pending` and is retried, and a request that becomes resolvable either settles
or fails. There are no partial fills and no persistent withdrawal cash
claims. In a clean terminal vault, the final LP
may withdraw all residual cash LP equity so conversion rounding cannot strand
ownerless assets.

### 7.18 Initialize the vault and register a market

These are the two operations that must exist before any other can be called,
and they are the only ones the configuration authority performs on the
economic state.

```text
function initialize_vault(authority, config, vault_asset, share_token,
                          oracle, authorities):
    require not ledger.initialized

    validate the complete global configuration under §10.3.1
    require decimals(vault_asset) == 7          # §12.1
    require decimals(share_token) == 13

    store the configuration and the four authorities
    ledger.borrow_index            = 0
    ledger.borrow_index_remainder  = 0
    ledger.current_borrow_rate     = base_borrow_rate_bps_day
                                     * INDEX_PRECISION
    ledger.last_global_checkpoint  = now
    every claim total                = 0
    ledger.total_risk_units          = 0
    ledger.open_position_count       = 0
    ledger.restricted_market_side_count = 0
    next_position_id = next_action_id = next_lp_request_id = 1
    next_lp_request_to_resolve       = 1
    active_market_ids                = empty
    ledger.paused                    = false
    ledger.state_version             = STATE_VERSION
    ledger.initialized               = true
```

The global borrow clock starts at the moment of initialization, so the first
position opened does not inherit index growth from an epoch that had no
positions in it. The rate starts at the base rate because utilization is zero.

```text
function register_market(authority, market_id, market_config):
    require configuration authority
    require ledger.initialized
    require market_id is not already registered
    require len(active_market_ids) < max_active_markets

    validate market_config under §10.3.2
    require the resulting sum of hard-cap factors over every active
        market side stays within global_hard_cap_factor_limit_bps

    for each side in { Long, Short }:
        size_open_interest      = 0
        base_exposure           = 0
        stored_collateral_total = 0
        risk_units              = 0
        risk_state              = Normal
        hard_cap_payout_factor  = INDEX_PRECISION
        hard_cap_reference_pnl  = 0

    both funding indices     = 0
    pending_receiver_funding = 0
    current_payer_side       = None
    current_payer_rate       = 0
    last_funding_checkpoint  = now

    append market_id to active_market_ids
    emit market-registered result
```

A market's funding indices start at zero and its checkpoint starts at the
moment of registration. An empty book accrues no funding; the first position
makes its side the paying side at the maximum rate from the moment it opens
(§4.13).

Removing a market is the mirror and is permitted only from a fully quiet
state:

```text
function deregister_market(authority, market_id):
    require configuration authority
    require both sides have zero size_open_interest and zero base_exposure
    require market.pending_receiver_funding == 0
    require both sides are Normal

    remove market_id from active_market_ids
    clear any pending configuration proposal for market_id    # §12.3
```

Its cumulative indices and checkpoint timestamp are retained, not reset, so a
later re-registration cannot rewind an index that a historical position was
priced against.

Pending orders need no check. Zero open interest means no position exists, so
no decrease, close or trigger can be pending; a pending open on a deregistered
market fails at settlement as `MarketPaused` and its escrow is refunded.

**Implementation note (`10c845d`).** `register_market` and `deregister_market`
are entered through the MarketGovernor (§12.3): `propose_market_config` for a
brand-new market installs it at once, and `deregister_market` forwards to the
PositionManager's governor-only entry point. The PositionManager still enforces
every check above at install, including the market count and the hard-cap sum.
Re-registering a deregistered market is a timelocked change, not an immediate
registration.

## 8. Order lifecycle and failure behavior

This section defines whether an action remains live, terminates, pays a keeper,
or reverts. These rules are part of the economic design: allowing a trader to
retry only after unfavourable observations would give the trader a free option.

### 8.1 Order states

Trader actions use these logical states:

| State | Stored? | Meaning |
|---|---|---|
| `Pending` | Yes | The commitment can still become executable |
| `NotReady` | No; action remains `Pending` | Execution delay, minimum position lifetime, or fresh-observation requirement is not yet satisfied |
| `WaitingForTrigger` | No; action remains `Pending` | A limit, TP, or SL trigger has not crossed |
| `Executed` | Terminal result | The requested economic mutation completed |
| `Failed` | Terminal result | An eligible market-style attempt failed an expected deterministic check |
| `Cancelled` | Terminal result | The owner cancelled a pending limit entry, or a decrease or close left unsettled past its grace period |
| `Expired` | Terminal result | A keeper cleaned an entry after its expiry boundary |
| `Superseded` | Terminal result | Liquidation or ADL removed the referenced position first |

Only `Pending` is stored as an executable action record. A terminal transition
removes that record, consumes its ID permanently, clears any reverse reference,
distributes all escrow, and emits the terminal result. Historical terminal
states do not remain executable storage objects.

Eligibility is a predicate, not a stored state:

```text
eligible =
      now >= execute_after
  and fill_observed_at > commit_observed_at
  and fill_observed_at > created_at
  and, for expiring entries, now < expires_at
  and, for actions that remove exposure,
      now >= position.opened_at + min_position_lifetime
```

The first, second and fourth clauses are timing gates that a later call can
satisfy, so failing one yields `NotReady`. None of them is an execution
attempt, none consumes the action, and none pays a reward — calling a
decrease, close, take-profit, or stop-loss before the minimum position
lifetime has elapsed is a settlement that is not due yet, and it must not
revert.

The expiry clause is different in direction. An expired entry never becomes
ready, so failing it yields `Expired` rather than `NotReady`, and the only
operation it admits is the cleanup path of §7.6.

The principal transitions are:

```text
Pending
  ├─ delay, lifetime, or fresh observation missing ────> Pending
  ├─ conditional trigger not crossed ─────────────────> Pending
  ├─ eligible successful execution ───────────────────> Executed
  ├─ eligible market-style expected failure ──────────> Failed
  ├─ valid owner cancellation of limit entry ─────────> Cancelled
  ├─ owner cancellation of a mutation past its grace ─> Cancelled
  ├─ keeper cleanup at or after entry expiry ─────────> Expired
  └─ referenced position removed by forced action ────> Superseded
```

Attached TP and SL instructions follow the same pending/triggered/executed
concept but are stored inside the position rather than as independent pending
action records.

### 8.2 Market-order lifecycle

Market-style commitments include:

- market-open entries;
- partial decreases; and
- voluntary full closes.

They are binding after creation. The owner cannot cancel them merely because
the market moved unfavourably: for the whole period in which only a keeper
may settle a decrease or close, its owner cannot withdraw it.

A market-open entry remains pending until execution or expiry. A position
mutation has no expiry. It remains pending until settlement, forced-position
cleanup, or — once `KEEPER_GRACE_SECONDS` have passed since it became
executable without a keeper settling it — cancellation by its owner (§8.4).

The first eligible ordinary execution attempt that is not displaced by
liquidation and can safely fund its configured reward is terminal:

```text
if not delay_satisfied
   or not lifetime_satisfied
   or not fresh_for_commit:
    remain Pending
    pay no reward

else if expected execution checks fail:
    transition to Failed
    pay the action's keeper reward
    refund action escrow
    charge no opening or closing fee

else:
    transition to Executed
    perform complete settlement
```

`RequiresLiquidation` is the only non-terminal safety exception for position
mutations. Every other eligible attempt terminates; when the position cannot
pay the full failure reward, the reward is reduced rather than the action
preserved (§7.0).

The action cannot survive a failed eligible attempt and retry against a later
price. This applies even when the expected failure is economically harmless,
because selective retries would make the commitment optional after the trader
has seen the outcome.

If a referenced position is already liquidatable, an ordinary position-action
attempt is not treated as a chargeable expected failure. It returns
`RequiresLiquidation`, remains pending, and pays nothing. The liquidation call
then removes the position and supersedes the action.

### 8.3 Limit-order lifecycle

A limit-open entry is a resting conditional commitment:

```text
Pending
  ├─ too early or no post-commit observation ──────────> Pending
  ├─ observed price has not crossed trigger ───────────> Pending
  ├─ crossed and all execution checks pass ────────────> Executed
  ├─ crossed but expected execution check fails ───────> Failed
  ├─ owner cancellation before expiry ─────────────────> Cancelled
  └─ keeper cleanup at or after expiry ────────────────> Expired
```

An untriggered check is not an execution attempt and pays no reward. Once the
trigger is crossed on an eligible observation, the attempt becomes terminal:
slippage, capacity, margin, market-state, or exposure-cap failure cannot leave
the order resting for another observation.

The owner may cancel only while:

```text
action exists and now < expires_at
```

Cancellation refunds all escrow and pays no fee or keeper reward. At
`now >= expires_at`, execution and owner cancellation are closed; the expiry
cleanup path pays the keeper reward and refunds the remainder.

### 8.4 Voluntary position-action lifecycle

An open position can have at most one ordinary pending mutation:

```text
pending_mutation_action_id =
    None
    or one Decrease or Close action ID
```

Creation fails if this reference is already occupied. This prevents two
commitments from assuming the same starting size, collateral, and debt
baselines. The reference is cleared only by execution, terminal expected
failure, forced-position cleanup, or owner cancellation after the grace
period.

A decrease or close carries no cash escrow because its payment source is the
existing position. Both use the per-market delay and post-commit observation
gate.

At the first eligible attempt:

- a successful action performs its accounting and removes the pending record;
- an expected deterministic failure pays the action-specific reward from the
  position, refunds added-collateral escrow, and removes the record;
- if paying the ordinary failure reward would violate minimum collateral or
  make the unchanged position liquidatable, the reward is capped at what the
  position can pay, possibly zero, and the action still terminates;
- an unexpected failure reverts and preserves the action; and
- liquidation or ADL can supersede the action without paying its ordinary
  action reward.

Who may settle changes once, at a fixed boundary:

```text
grace_ends = execute_after + KEEPER_GRACE_SECONDS      # 300 seconds

now <  grace_ends:  only an account holding KEEPER may settle
now >= grace_ends:  any account may settle, and the owner may cancel
```

Before the boundary the trader cannot choose which observation fills their
own exit, and cannot withdraw a commitment after seeing the price move. After
it, a keeper has had `KEEPER_GRACE_SECONDS` of executable time and did not
act, and leaving a position must not depend on one: the owner may settle the
action themselves, with every other gate of §7.9 and §7.10 unchanged, or
cancel it and free the slot. Cancellation moves no cash and pays no reward.

The cost of the fallback is stated plainly: past the boundary the owner holds
the timing choice that the keeper role otherwise removes. It is reached only
when no keeper settled an executable action for five minutes.

TP and SL may coexist with the one ordinary mutation because they are attached
conditional exits. If a TP, SL, liquidation, or ADL removes the position first,
the ordinary mutation is superseded and any added-collateral escrow is fully
refunded.

### 8.5 Delay and expiry boundaries

Every trader-requested price-sensitive action freezes its market delay at
creation:

```text
execute_after = created_at + order_execution_delay_seconds_at_creation
```

The configured market value is validated from 1 through 30 seconds and starts
at 5 seconds. Updating the market later does not move an existing action's
boundary.

Delay uses an inclusive boundary:

```text
too_early = now < execute_after
delay_satisfied = now >= execute_after
```

An action that removes exposure has a second, independent timing gate. Unlike
`execute_after`, it is not frozen at creation: it is read from the position at
settlement. A position's size never grows, so in practice the gate runs from
`opened_at`.

```text
lifetime_satisfied =
    now >= position.opened_at + min_position_lifetime
```

The gate is measured from `opened_at` and applies uniformly to decrease,
close, take-profit, and stop-loss, including against a position's own
attached stop-loss.

The alternative — exempting the risk-reducing stop-loss from the re-lock —
was considered and rejected. Exempting stop-loss alone leaves take-profit as
the obvious churn bypass unless it is exempted too, and exempting both turns
open, take-profit just above entry, exit into a way around the minimum
lifetime entirely. Keeping one rule for all four exits is the simpler
invariant, and the exposure it leaves is bounded by `min_position_lifetime`
and covered by liquidation.

Both gates are inclusive and both are non-terminal. A decrease, close,
take-profit, or stop-loss that is submitted before either boundary returns
`NotReady`; it does not revert, does not consume the action, and pays no
reward.

Market and limit entries additionally freeze `expires_at`, which must be
strictly later than `execute_after`. Its upper bound differs by kind:

```text
market entry: expires_at <= now + max_market_order_lifetime_seconds
limit entry:  expires_at <= now + max_order_lifetime_seconds
```

A resting limit order is supposed to wait, so a week is the point of it. A
market order is not: its purpose is to execute at the next qualifying
observation, and an entry that is still live hours later is a limit order
without a trigger — which this protocol already offers, with a trigger. Sharing
one bound let a trader take the limit order's lifetime for a commitment that
was never meant to rest, and §12.8.1's keeper assumption was carrying the
difference. `300` seconds is sixty times the default execution delay, wide
enough for keeper latency and for a slow source to publish (§12.7.4), and short
enough that the option §8.5 describes below has no material value.

Expiry uses:

```text
executable = now < expires_at
expired = now >= expires_at
```

At exactly `expires_at`, execution is forbidden and expiry cleanup is allowed.
There is no timestamp at which both can succeed.

The delay is necessary but insufficient. A delayed action without a newer
qualifying observation remains `NotReady` indefinitely, except that an entry
can still reach expiry.

The upper bound on `expires_at` keeps expiry reachable and bounds an option
the trader would otherwise hold. Between `execute_after` and `expires_at` an
entry order is a standing right to be filled at a price inside its bound, and
nothing obliges a keeper to settle it at the first qualifying observation.
Only an account holding `KEEPER` may settle an entry (§7.0), so the trader
cannot act as their own keeper and wait; a prompt keeper normally closes the
window (§1.7), but that is an assumption about operations rather than a rule.
`max_market_order_lifetime_seconds` is the rule for a market entry, and
`max_order_lifetime_seconds` for a limit entry, capping how long the option
runs if no keeper appears.

A position mutation has no expiry. Its holder already owns the position, so
waiting to close is not a right the commitment granted them; the grace-period
rule of §8.4 is what keeps an unsettled one from holding the position's slot
indefinitely.

### 8.6 Fresh-price requirement

Creation stores the observation time of the authenticated price available when
the trader commits, alongside the commitment's own ledger time:

```text
commit_observed_at
created_at
```

Settlement obtains the feed's current observation and requires:

```text
fill_observed_at > commit_observed_at
fill_observed_at > created_at
```

Equality fails in both. A transaction timestamp, block number, or elapsed
delay cannot replace the observation stamp because none proves that the price
contains information created after commitment.

The two comparisons do different work. The first rejects the very observation
the trader committed against. The second is the one that makes the rule true:
a feed stamps a price with the moment it was **sampled** and publishes it
later, so an observation can be newer than every stamp on chain at commit time
and still have been sampled before the commitment. A trader who has watched
the market move commits in that gap and fills at a price they already knew.
Comparing against `commit_observed_at` alone accepted exactly that observation;
comparing against `created_at` rejects it, whatever the feed's publication lag.

The observation stamp is the oldest source timestamp contributing to the
accepted aggregate, as the feed reports it. A stamp later than the ledger's
current time is refused as unavailable: the age test below would read it as
perfectly fresh, and as a commitment cursor it would hold every fill `NotReady`
until the clock caught up.

If no qualifying observation exists:

- the action remains pending;
- no keeper reward is paid;
- no escrow moves;
- no fee is charged; and
- no exposure or index snapshot changes.

TP and SL instructions record a new commitment cursor and commitment time when
attached or replaced. Triggers attached during an entry fill use that fill's
observation and the fill's ledger time, so they require a later observation
before closing the new position.

Freshness relative to the commitment is one of two tests an observation must
pass. The second is absolute age, and its boundary is inclusive:

```text
acceptable = now - observed_at <= max_price_age_seconds
too_old    = now - observed_at >  max_price_age_seconds
```

An observation exactly `max_price_age_seconds` old is still acceptable, which
is what "how old the observation may be" means in §10.1. The two tests are
independent and neither substitutes for the other: a strictly newer
observation can still be too old to act on if the feed has since gone quiet,
and an observation well inside the age bound is still not fresh for a
commitment made against it.

Failing the age test is not a terminal outcome. Unlike the conditions of §8.9
it is a property of the feed rather than of the action, it applies equally to
every action in the protocol at that instant, and it clears by itself when the
feed publishes again. Refusing the call leaves the action, its escrow, and its
cursor exactly as they were; terminating it would consume a commitment for an
outage the trader did not cause. Read-only accounting and fee quotes refuse on
the same bound, so a quote never reports a value the protocol would decline to
act on.

### 8.7 Slippage failure

The acceptable-price predicate protects the trader independently of any
trigger:

| Action | Direction | Accepted fill |
|---|---|---|
| Open | Long | `price <= acceptable_price` |
| Open | Short | `price >= acceptable_price` |
| Decrease or close | Long | `price >= acceptable_price` |
| Decrease or close | Short | `price <= acceptable_price` |

An acceptable price of zero disables the bound.

For a market-style pending action, slippage failure on the first eligible
observation is terminal. The keeper receives the action reward, entry or added
collateral is refunded as applicable, and the action cannot retry.

For a limit entry, the trigger and slippage checks are separate. A missing
trigger leaves the order pending. Once triggered, slippage failure is terminal.

TP and SL are standing conditional instructions rather than market-style
one-attempt commitments. If the trigger is crossed but the exit slippage bound
does not pass, the instruction remains attached and no reward is paid. It may
execute on a later qualifying observation.

### 8.8 Capacity failure

Pending opens do not reserve risk capacity, market-side size, or
base exposure. They also do not affect funding skew or open interest before
successful settlement.

Order creation refuses an entry that would exceed its side's size or base cap
against the open interest standing at creation (§7.1). That check reverts the
creation with `ExposureCapExceeded`; it is not a settlement outcome, nothing
is escrowed, and no reward is paid. It reserves nothing, so the caps are
checked again at settlement.

Capacity is evaluated from the post-fee, post-reward, post-mutation state:

```text
total_risk_units_after * BPS
    <= cash_lp_equity_after * risk_capacity_limit_bps
```

Market-side size and base caps are checked at the same time.

For a market or triggered limit entry, insufficient capacity is an expected
terminal failure:

- pay the open or limit keeper reward from escrow;
- refund the remainder;
- charge no opening fee;
- create no position; and
- remove the pending order.

Concurrent pending orders can each appear individually fillable. Atomic
settlement means the first successful transaction consumes capacity and later
transactions reassess against the resulting state.

### 8.9 Expected terminal failure and transaction reversion

An expected terminal failure is a valid business outcome, not a transaction
error. Examples include:

- slippage outside a committed bound;
- unavailable global capacity;
- a market-side exposure cap;
- a market side in `ADL` or `HardCap`, which blocks new risk on that side
  (§6.16.1);
- insufficient post-charge initial margin;
- insufficient post-action maintenance for a surviving position;
- a committed size that rounds to zero base exposure or risk units at the fill
  price; and
- another deterministic validation that can legitimately change between
  creation and settlement.

The transaction completes successfully while recording `Failed`, paying the
keeper, refunding escrow, and removing the action. A revert would undo all four
effects and incorrectly leave the trader with a free retry.

These conditions are not terminal attempts:

- execution delay not elapsed;
- minimum position lifetime not elapsed;
- no qualifying post-commit observation;
- an untriggered limit, TP, or SL;
- a TP or SL whose standing exit-price bound does not pass; and
- a voluntary position action displaced by liquidation eligibility.

They leave the action unchanged and pay nothing. An eligible attempt whose
keeper reward the position cannot fully fund is not in this list: it
terminates with a reduced reward (§7.0).

Unexpected conditions revert atomically. These include invalid authorization,
a settlement caller without the keeper role where §7.0 requires it, wrong
action kind, nonexistent state, arithmetic overflow, negative pending
index deltas, aggregate mismatches, claim underflow, an invalid oracle proof,
or failure of a required token transfer. Reversion preserves the action,
escrow, claims, indices, position, and physical cash exactly as they were before
the call.

### 8.10 Refund behavior

Every escrowed unit has one terminal destination:

| Outcome | Opening fee | Keeper reward | Owner refund | Position collateral |
|---|---:|---:|---:|---:|
| Successful entry | Collected | Open or limit reward | `0` | Remaining escrow |
| Expected entry failure | `0` | Open or limit reward | Remaining escrow | `0` |
| Owner limit cancellation | `0` | `0` | Complete escrow | `0` |
| Entry expiry cleanup | `0` | Expiry reward | Remaining escrow | `0` |

Refunds always go to the owner frozen in the action. The settlement caller
cannot redirect them. A refund the owner cannot receive is held for them as an
unclaimed payout (§12.1); it never reverts the transition it belongs to.

An escrow-bearing record is removed only after its accounting reaches zero.
The individual escrow debit, `action_escrow_total` debit, keeper transfer, and
refund transfer are one atomic transition.

### 8.11 Keeper payment on terminal attempts

Exactly one keeper-reward field is selected per call:

| Outcome | Reward |
|---|---|
| Successful or expected-failed market entry | `keeper_open_reward` |
| Successful or expected-failed triggered limit entry | `keeper_limit_order_reward` |
| Successful or expected-failed decrease | `keeper_decrease_reward` |
| Successful or expected-failed voluntary close | `keeper_close_reward` |
| Successful TP | `keeper_tp_reward` |
| Successful SL | `keeper_sl_reward` |
| Entry expiry cleanup | `keeper_expiry_reward` |
| Successful liquidation | `keeper_liquidation_reward` |
| Successful ADL | `keeper_adl_reward` |
| Settled or failed LP request resolution | `keeper_lp_resolve_reward` |

No reward is paid for creation, a not-ready call, an untriggered conditional
order, owner cancellation of a limit entry or of a mutation, TP/SL slippage waiting, forced cleanup of a different
pending action, or a reverted transaction.

Cleanup performed inside liquidation or ADL is not a second keeper action. The
caller receives only the liquidation or ADL reward, not the reward of the
superseded voluntary action or an expiry reward.

Entry and expiry rewards come from action escrow. Decrease, close,
TP, and SL rewards come from position value. ADL uses payable position value or
collateral. Liquidation alone may draw on LP residual equity for a price-gap
shortfall, and only as far as that equity reaches.

### 8.12 Liquidation and ADL precedence

Forced safety actions do not require a trader commitment, execution delay, or
post-commit observation. They use one authenticated current-price snapshot and
the current accrued indices.

Precedence is:

```text
individual position is liquidatable
    => liquidation before every voluntary mutation, TP, SL, or ADL

position is not liquidatable and its side requires forced deleveraging
    => ADL may supersede voluntary position actions and triggers

otherwise
    => eligible voluntary action may settle normally
```

When liquidation or ADL removes a position:

```text
1. Mark the forced action as the position's terminal cause.
2. Remove complete position exposure and collateral state.
3. Clear TP and SL instructions.
4. Remove the ordinary pending mutation, if present.
5. Refund its complete added-collateral escrow, if any.
6. Clear the reverse pending-action reference.
7. Pay only the forced action's keeper reward.
```

A pending entry has no position to liquidate and is not directly superseded.
It still rechecks market state, margin, and capacity if it later becomes
eligible.

All races are resolved by atomic ordering. If voluntary settlement completes
first, the later forced call finds no eligible position. If liquidation or ADL
completes first, the later voluntary call finds no pending action or position.

### 8.13 Duplicate and replay prevention

The following rules prevent double settlement:

- Position IDs and action IDs are monotonically increasing and never reused.
- One pending action record exists for one action ID.
- One position stores at most one ordinary pending mutation reference.
- A terminal transition removes the pending record and clears its reverse
  reference in the same transaction.
- A second call using a consumed ID fails before any transfer or reward.
- Two keepers racing for one action cannot both be paid; only the first
  committed terminal transaction finds the pending record.
- Limit cancellation, expiry cleanup, and execution all consume the same
  record, so only one can win. The same holds for a mutation's settlement and
  its owner cancellation.
- At exact expiry, only cleanup is valid.
- TP and SL are cleared when either one fully closes the position, so both
  cannot execute.
- A full close removes every remaining size, base-exposure, and risk-unit
  remainder.

Events are evidence of terminal outcomes but are not replay authorization. The
presence of live authoritative state is always required before settlement.

### 8.14 One action per settlement call

Each public settlement call accepts exactly one action or position identifier.
There is no array input, mixed-action dispatcher, per-call batch limit, partial
batch result, duplicate-within-batch rule, or cross-action ordering policy.

Internal cleanup caused by the selected action does not violate this rule. For
example, liquidation may clear the position's pending close and triggers, but
it remains one liquidation action and pays one liquidation reward.

LP request resolution likewise processes only the FIFO head. Keepers optimize
through transaction selection and submission strategy rather than protocol
batch semantics. A general batch interface can be considered separately in the
future; it is not part of this specification.

## 9. Safety and accounting invariants

The rules in this section are the non-negotiable properties of the system.
They apply across every successful state transition, regardless of which
public operation caused it. A transition that cannot preserve them must not
commit.

Some properties are absolute accounting identities. Others are admission or
settlement conditions: they must hold when a new state is accepted, but a
later price movement can make the live position unhealthy or push utilization
above its admission limit. That later economic change is handled by
liquidation, ADL, and withdrawal restrictions; it is not an accounting
failure.

### 9.1 Cash ownership conservation

Physical vault cash is the only authoritative cash balance. Accounting labels
may divide its ownership, but cannot create or destroy it.

In a solvent state:

```text
physical_cash = cash_lp_equity + non_lp_claims

non_lp_claims =
      position_collateral_total
    + pending_receiver_funding_total
    + action_escrow_total
    + protocol_claimable_total
    + unclaimed_payout_total
```

Every cash transition has two matching sides:

- a transfer into the vault increases physical cash and exactly one ownership
  label, unless it is an unsolicited transfer that belongs to LP residual;
- a transfer out decreases physical cash and the payer's ownership label by
  the same amount; and
- an internal relabelling changes ownership labels without changing physical
  cash.

If `non_lp_claims > physical_cash`, the system reports:

```text
vault_shortfall = non_lp_claims - physical_cash
cash_lp_equity = 0
```

It must not conceal the deficit with a negative unsigned balance, a fabricated
cash counter, or an untracked receivable.

For each aggregate claim:

```text
position_collateral_total = sum(position.stored_collateral)
action_escrow_total       = sum(pending_action.escrowed_collateral)
unclaimed_payout_total    = sum(unclaimed_payout[owner])
```

The protocol total and guaranteed receiver-funding total must likewise equal
the obligations created by their respective accounting paths.

### 9.2 Fee distribution conservation

Only a fee actually collected from escrow or position value can be
distributed. For every collected opening or closing fee:

```text
collected_fee = lp_amount + protocol_amount
```

For every collected borrow payment:

```text
collected_borrow = lp_amount + protocol_amount
```

All configured percentage shares use the collected amount as their base.
Floor rounding is applied to the LP share, and the protocol
receives the exact remainder. Therefore the split cannot over-distribute and
cannot leave unowned fee dust.

LP revenue creates no explicit claim. Removing the collected amount from the
trader-owned label, then adding only the protocol label, leaves the LP share
in residual equity. The protocol claim total increases by exactly its
calculated amount. Keepers receive no percentage of fee
revenue, and no keeper reserve exists.

### 9.3 Funding conservation

Funding is a risk-balancing transfer, not protocol revenue. It never invokes
opening-fee, closing-fee, borrow-fee, or keeper distribution.

Over each funding interval one rate applies to both sides, each on its own
size:

```text
payer accrual    = payer_size    * index_delta / INDEX_PRECISION
receiver accrual = receiver_size * index_delta / INDEX_PRECISION
LP share         = payer accrual - receiver accrual
```

The paying side is the side with more size (§3.4.1), so `payer_size >=
receiver_size` and the LP share is never negative: what the earning side is
owed is always covered by what the paying side owes for the same interval.

The corresponding rules are:

- payer obligations round up;
- receiver credits round down;
- the receiver claim is recognized when it accrues, not when a receiver later
  touches a position, and it is recognized out of LP residual equity;
- collecting funding from a payer leaves the amount in LP residual equity,
  where it restores the cash set aside for the receiver claim and, beyond
  that, is the LP share; and
- no uncollected payer amount is recorded as protocol revenue.

No amount can be counted simultaneously as a receiver credit and LP revenue:
the receiver claim is an explicit non-LP claim from the moment it accrues, and
LP revenue is only ever the residual.

### 9.4 Receiver-funding guarantees

Once funding owed to receivers accrues, it is a senior explicit liability:

```text
pending_receiver_funding_total >= 0
pending_receiver_funding_total = sum(market.pending_receiver_funding)
```

Moving receiver funding into a position must decrease
that position's `market.pending_receiver_funding` and the global total, then
increase position collateral by the same whole-cash amount. Both claim totals
must be sufficient before the move, and neither may underflow.

That sufficiency is a property of the arithmetic, not a check that may fail in
normal operation. Every checkpoint recognizes
`ceil(receiver_size * index_delta / INDEX_PRECISION)` for the side that earns
in it (§6.2), where `receiver_size` is the sum of the sizes of exactly the
positions whose earning index advanced by `index_delta`. Each position's
credit is rounded down **once, from its own index delta** (§4.4), so it is at
most the sum of its exact shares of those checkpoints. Summing over positions:

```text
sum(receiver credits taken) <= sum(receiver liability recognized)
```

Two things make the bound hold and neither may be weakened. The liability
rounds up while credits round down, and a credit is rounded once from the
delta: rounding it at both ends of its window instead breaks the bound by up
to one unit per receiver window. The check in `credit_received_funding` is
therefore unreachable rather than merely defensive, and may not be replaced by
a clamp that hides a deficit.

Funding owed is collected before negative PnL, borrow, keeper rewards,
closing fees, and trader payout. If a forced terminal settlement cannot
collect it from the payer, LP residual equity has already absorbed the part
that was guaranteed to receivers. The receiver's earned credit is not reduced
retroactively.

When one market's complete book is empty and no receiver in that market can
remain entitled to its final residue, empty-book cleanup releases that market's
unassignable amount to LPs and reduces the global total by the same amount. It
may not erase a whole-cash receiver claim belonging to a live or settling
position.

### 9.5 Index monotonicity

Every cumulative borrow and funding index is unsigned and monotonic:

```text
next_index >= previous_index
```

Elapsed time must be non-negative. A position index snapshot must never exceed
the current cumulative index from which pending value is derived. A negative raw pending delta indicates corrupted state, incorrect
checkpoint ordering, or a decreasing index and must revert before a clamp can
hide it.

Market skew may move in either signed direction. That does not permit any
cumulative payment index to decrease. Directional funding uses one index per
paying side; it does not reverse an existing index to represent a change of
paying side.

### 9.6 No retroactive rate changes

Time is always accrued under the rate and exposure state that governed the
elapsed interval:

```text
1. accrue global borrow to now using the stored old borrow rate
2. accrue affected market funding to now using the stored old exposure state
3. settle the position's completed index window
4. apply the cash, claim, or exposure mutation
5. refresh utilization-dependent borrow rate from the resulting state
6. take new position index snapshots
```

Refreshing a rate before accruing elapsed time would reprice history and is
forbidden. Mutating exposure before checkpointing funding would assign past
funding to exposure that did not yet exist, or remove exposure that did exist,
and is likewise forbidden.

Configuration changes follow the same boundary. The old value prices time up
to the configuration checkpoint; the new value applies only afterward.

### 9.7 Exposure aggregate correctness

Every market and global exposure aggregate equals the sum of its live
positions after each completed mutation. At minimum:

```text
global.total_risk_units = sum(position.risk_units)

market.long_size  = sum(size of live long positions)
market.short_size = sum(size of live short positions)

market.long_base  = sum(base_exposure of live long positions)
market.short_base = sum(base_exposure of live short positions)

side.funding_snapshot_sum = sum(size * funding_paid_snapshot of the side's live positions)
side.borrow_snapshot_sum  = sum(risk_units * borrow_index_snapshot of the side's live positions)
```

Opening adds exactly the exposure derived for the added size.
Partial decrease removes proportional base exposure using the specified
rounding rule and re-derives risk units from resulting size. Full close,
liquidation, and ADL remove every remaining unit of size, base exposure, and
risk assigned to the position, so no terminal dust remains in market
aggregates.

Pending actions and escrow are not exposure. They affect no open-interest,
base, risk-unit, funding-skew, or capacity aggregate before successful
settlement.

### 9.8 Risk-capacity enforcement

Every successful open must satisfy the post-settlement capacity
condition using the resulting claims, LP equity, fees, keeper reward, and
exposure:

```text
total_risk_units_after * BPS
    <= cash_lp_equity_after * risk_capacity_limit_bps
```

Per-market size and base-exposure caps must pass in the same projected state.
They are also checked when an entry order is created (§7.1), which refuses an
order that could not fit but reserves nothing. No pending action reserves
capacity. Competing actions are checked in atomic
settlement order, so a later action can fail even if it appeared fillable when
created.

LP withdrawal must also preserve its withdrawal utilization limit and all
required risk backing. A price move, newly recognized liability, or cash
change can make live utilization exceed the admission limit after the fact.
That state blocks additional risk and LP withdrawal as defined; it does not
rewrite already-open positions or imply that the original admission check was
skipped.

### 9.9 Position-health consistency

The same effective-collateral formula and the same checkpointed price-and-fee
snapshot must be used for previews, admission checks, liquidation eligibility,
and final settlement decisions:

```text
effective_collateral =
      stored_collateral
    + funding_received
    - funding_owed
    - borrow_due
    + payable_pnl
```

An open must leave the resulting position at or above initial
margin after all entry charges. A partial decrease must pay every
completed senior obligation and leave the survivor with at least minimum
collateral and maintenance margin. Index snapshots cannot be retaken while any old
window obligation remains unpaid.

A collateral-only addition does not retake funding or borrow snapshots. It
changes collateral and health only.

If an unchanged position is already liquidatable, or paying an ordinary
failed-action keeper reward would make it unsafe, voluntary settlement cannot
use the LP backstop. Liquidation takes precedence.

### 9.10 Liquidation-reward safety

Liquidation eligibility uses:

```text
maintenance = ceil(size * maintenance_margin_bps / BPS)

liquidation_threshold = max(
    maintenance,
    keeper_liquidation_reward
)

liquidatable = effective_collateral <= liquidation_threshold
```

Every newly accepted surviving position must also satisfy:

```text
stored_collateral >= min_collateral
min_collateral > keeper_liquidation_reward
```

Together, these rules create a liquidation opportunity while the configured
fixed reward should still be present. They do not claim that insolvency is
impossible: a discontinuous price move or delayed settlement can jump through
the threshold. Liquidation therefore pays from remaining position collateral
first and uses LP residual equity only for the reward gap.

The payment is best-effort at that second step, and deliberately so. The
reward is capped at position collateral plus whatever cash LP equity exists,
so a keeper can receive less than the configured amount, or nothing, when both
sources are empty. The liquidation completes regardless.

Promising the full reward unconditionally was not implementable and was worse
than useless. A protocol cannot pay out of LP equity that is zero, and the
earlier formulation turned that impossibility into a revert — which would have
blocked liquidation precisely in the state where an unliquidated position is
most dangerous, and left the position accruing borrow against a vault that had
already run out of cash. Capping the payment keeps the risk-removal path open
at all times; the incentive degrades before the mechanism does.

The bound in the other direction is unchanged and absolute. The keeper
receives at most the configured fixed liquidation reward, never a percentage
of collateral, size, target health, or trader loss. Any unpaid remainder is
reported in the liquidation result as forgone keeper revenue; it creates no
claim, no receivable, and no bad debt. A liquidation that reverts pays
nothing.

### 9.11 Escrow isolation

Action escrow is an explicit trader-owned claim until its terminal
distribution. While pending it:

- is included in `action_escrow_total`;
- is excluded from cash LP equity and free risk capacity;
- is not position collateral;
- earns no position PnL or funding;
- pays no opening or closing fee; and
- cannot be used by a different action or position.

Every escrow-bearing terminal transition satisfies exactly one of these
identities:

```text
successful entry:
    escrow_before =
      keeper_reward_paid_from_escrow
        + opening_fee_collected
        + initial_position_collateral

expected entry failure or entry expiry:
    escrow_before = keeper_reward_paid_from_escrow + owner_refund

owner limit cancellation:
    escrow_before = owner_refund

successful increase with added collateral:
    escrow_before = amount_converted_to_position_collateral

failed or superseded increase with added collateral:
    escrow_before = owner_refund

action.escrowed_collateral_after = 0
```

The individual escrow and `action_escrow_total` decrease by identical amounts.
The action record cannot be removed while positive escrow remains attached.
Refunds always use the owner stored at commitment; the caller cannot redirect
them.

Entry keeper rewards are read from active configuration rather than frozen in
the action. Their global bounds against `min_collateral`, together with the
minimum escrow checked at entry creation, guarantee that a valid open, limit,
or expiry reward remains payable after a later configuration update.

### 9.12 No opening fee on failed entry

An opening fee is collected only after an entry passes every
execution check and is committed successfully.

For an expected failed market entry or triggered limit entry:

```text
opening_fee_collected = 0
position_created = false
keeper_reward = configured action reward
owner_refund = escrow - keeper_reward
```

For an owner-cancelled limit entry, both the opening fee and keeper reward are
zero and the complete escrow is refunded. For expiry cleanup, the opening fee
is zero; only the expiry reward is deducted.

### 9.13 Closing-fee boundaries

Closing fees apply only to voluntary decreases, voluntary closes, TP, and SL.
Liquidation and ADL never charge them.


The fee is calculated by `calculate_closing_fee` in §6.9, which is the single
normative statement of the formula; §3.2 explains the profit share and its
cap. This section states only what must be true of the result, whatever
arithmetic produced it:

```text
0 <= collected_closing_fee <= payable_price_pnl
```

The fee can reduce the current settlement's remaining price profit to zero,
but cannot consume original collateral, previously stored profit, or added
collateral. Funding received is not fee revenue either, but under §3.2.3's
source-attribution rule it offsets senior items before they reduce eligible
price profit, so a funding credit can leave more of the price profit
collectible than the senior items alone would. Any nominal amount above the
collectible boundary is waived immediately, creates no claim, and is not bad
debt.

### 9.14 Single settlement and keeper payment

One pending action ID can reach a terminal state only once. The pending record,
its reverse position reference, all escrow, and the selected keeper payment
are consumed or cleared in one atomic transition.

Each successful or expected-terminal settlement selects exactly one keeper
reward. Internal cleanup does not add rewards. In particular:

- liquidation or ADL that supersedes a pending mutation pays only the forced-
  action reward;
- expiry cleanup pays only the expiry reward;
- TP or SL pays only its own reward when it executes successfully; and
- not-ready, untriggered, owner-cancelled, superseded, and reverted calls pay
  no ordinary action reward.

Monotonic non-reused IDs and record removal prevent replay. Two callers racing
for the same action cannot both succeed or both be paid.

### 9.15 Rounding direction

The per-quantity rounding directions are tabulated once, in §2.11. That table
is normative; this section states the properties the table exists to produce,
so a change to one direction can be checked against them.

Rounding never favours the trader over the vault, with the single documented
exception of a partial reduction's base split, which is a conservation rule
rather than a direction rule because the two portions always sum to the
pre-reduction base (§2.11).

The borrow index's division carries its remainder between checkpoints. A
funding checkpoint floors its index delta and rounds the receivers' liability
up (§4.5). A terminal exposure removal clears the position's proportional
remainder so aggregate dust cannot survive its owner.

No payer floor, fee cap, or `max` operation may be applied before checking for
an invalid negative raw accrual.

### 9.16 Atomic reversion

An unexpected failure changes nothing. All state writes and token transfers in
one operation are atomic, including:

- index, timestamp, and remainder updates;
- position collateral and aggregate-collateral updates;
- exposure aggregates and risk state;
- pending-action records and reverse references;
- escrow, protocol, and receiver-funding claims;
- keeper payments, trader refunds, payouts, and LP transfers; and
- events describing the outcome.

If authorization, oracle proof, arithmetic, aggregate consistency, claim
sufficiency, or token transfer fails, the operation reverts to its exact prior
state and pays nobody. A revert is not a terminal business outcome and does not
consume the pending action.

Expected execution failures are deliberately different: they commit the
defined `Failed` result, keeper payment, refund, and record removal. Treating an
expected failure as a revert would preserve a free retry and violate the order
lifecycle.

### 9.17 Settlement does not move the share price

Marked vault NAV (§2.3) already counts what every open position would hand
over or receive if it settled now. At an unchanged price and timestamp, an
operation that settles existing claims therefore leaves marked NAV per share
where it was, within the rounding of §2.3:

```text
for decrease, close, take-profit, stop-loss, liquidation, ADL,
    an index checkpoint, and a claim or refund of cash already owed:

    marked_vault_nav_after == marked_vault_nav_before
```

`marked_vault_nav` here is the figure an LP settlement computes, with every
index accrued to the current time and every risk state re-evaluated (§7.17).
The read-only `accounting_snapshot` does neither. It reads stored indices and
stored states, so between checkpoints it trails the settlement figure by what
has accrued since each market's last one.

The exceptions are exactly the cases §2.3.2 lists, and each moves the price
by the amount stated there and no more:

- settling a position past bankruptcy lowers NAV by its shortfall, including
  any liquidation reward LP equity had to fund (§3.9);
- settling a position on a side that holds both winners and losers, whichever
  of the two it is, raises NAV by the LP share of the closing fee the net
  figure had not counted;
- a close that charges less closing fee than the side figure assumed
  (liquidation, ADL, or the per-position cap of §3.2) lowers NAV by the LP
  share of the difference; and
- a settlement that takes a side into or out of `HardCap` moves NAV by the
  haircut on the profit still open on that side.

New revenue is not a pre-existing claim and is not an exception: an opening
fee raises NAV by its LP share when the position opens, and a
recapitalization or an unsolicited transfer raises it by the amount received.

An LP deposit or withdrawal changes NAV and share supply together. The value
of each share held by the LPs who stay does not fall, and rises only by
rounding.

This is the property an LP request timed around another party's settlement
would need to violate, and it is why §2.3 counts losses and accrued dues as
well as profit. It is tested against a valuation that walks every position,
which holds the contract's figure to the bounds of §2.3.2 in every state a
random walk over the protocol reaches.

## 10. Configuration reference

Configuration separates vault-wide policy from market-specific risk and fee
policy. Every amount is stored at `PRICE_PRECISION`, every percentage is in
basis points, and every duration is in whole seconds unless stated otherwise.

Initial values are activation policy, not immutable constants. An authorized
configuration change may alter them only after validation and any required
checkpoint. Changing a parameter never repairs or excuses an already-invalid
accounting state.

### 10.1 Global parameters

Global parameters affect the complete vault.

#### 10.1.1 Position, borrow, and funding policy

| Parameter | Unit | Initial value | Meaning |
|---|---:|---:|---|
| `min_collateral` | Cash | `10,000,000` (`$1.00`) | Minimum stored collateral for every surviving position |
| `min_position_lifetime` | Seconds | `60` | Time after open before voluntary exposure removal |
| `max_price_age_seconds` | Seconds | `60` | Oldest observation any action accepts (§8.6); must cover the feed's publication cadence (§12.7.4) |
| `max_order_lifetime_seconds` | Seconds | `604,800` | Longest permitted limit-entry lifetime, one week (§8.5) |
| `max_market_order_lifetime_seconds` | Seconds | `300` | Longest permitted market-entry lifetime, five minutes (§8.5) |
| `risk_capacity_limit_bps` | Bps | `8,500` | Maximum admitted risk units relative to cash LP equity |
| `base_borrow_rate_bps_day` | Bps/day on risk units | `25` | Borrow rate at zero utilization |
| `max_variable_borrow_bps_day` | Bps/day on risk units | `250` | Maximum utilization-dependent addition to the borrow rate |

#### 10.1.2 Revenue policy

| Parameter | Unit | Initial value | Meaning |
|---|---:|---:|---|
| `fee_lp_revenue_share_bps` | Bps | `9,000` | LP share of collected opening and closing fees |
| `borrow_lp_revenue_share_bps` | Bps | `9,000` | LP share of collected borrow |

The protocol percentage is derived rather than configured:

```text
open_or_close_protocol_share =
    BPS - fee_lp_revenue_share_bps

borrow_protocol_share =
    BPS - borrow_lp_revenue_share_bps
```

With the initial values, opening and closing fees pay LPs `90%` and the
protocol `10%`, with integer residue going to the protocol. Borrow pays LPs `90%` and the protocol `10%`.

#### 10.1.3 Keeper rewards

Every action has an independent fixed reward:

| Parameter | Initial value | Ordinary payment source |
|---|---:|---|
| `keeper_open_reward` | `2,500,000` (`$0.25`) | Entry escrow |
| `keeper_limit_order_reward` | `2,500,000` (`$0.25`) | Entry escrow |
| `keeper_decrease_reward` | `2,500,000` (`$0.25`) | Position value |
| `keeper_close_reward` | `2,500,000` (`$0.25`) | Position value |
| `keeper_tp_reward` | `2,500,000` (`$0.25`) | Position value |
| `keeper_sl_reward` | `2,500,000` (`$0.25`) | Position value |
| `keeper_expiry_reward` | `2,500,000` (`$0.25`) | Entry escrow |
| `keeper_liquidation_reward` | `2,500,000` (`$0.25`) | Position value, then LP residual as far as it reaches |
| `keeper_adl_reward` | `2,500,000` (`$0.25`) | Affected position value |
| `keeper_lp_resolve_reward` | `2,500,000` (`$0.25`) | Deposit escrow, or collateral a withdrawal prepays at creation |

Equal initial values make each successful action equally attractive to a
keeper. The independent fields allow later tuning without coupling unrelated
actions. No percentage keeper reward, keeper fee share, keeper reserve, or
user-selected execution budget exists.

#### 10.1.4 LP and bounded-operation policy

| Parameter | Unit | Initial value | Meaning |
|---|---:|---:|---|
| `config_timelock_seconds` | Seconds | `172,800` | Delay between proposing and applying a parameter change (§12.3) |
| `max_active_markets` | Count | `8` | Maximum active markets included in synchronized vault operations |
| `global_hard_cap_factor_limit_bps` | Bps | `10,000` | Maximum sum of configured side hard-cap factors across active markets |
| `hard_cap_relatch_band_bps` | Bps | `2,500` | Growth in a latched side's positive PnL that triggers a fresh hard-cap snapshot (§6.5) |
| `max_withdraw_utilization_bps` | Bps | `8,000` | Maximum post-withdrawal utilization |
| `min_deposit_nav_factor_bps` | Bps | `1,000` | Minimum marked-NAV-to-cash-equity factor for an ordinary LP deposit |
| `KEEPER_GRACE_SECONDS` | Seconds | `300` | Compile-time constant, not configuration: how long an executable decrease or close is keeper-only (§8.4) |
| `lp_request_delay_seconds` | Seconds | Profile-specific | Delay before an LP request becomes resolvable |

The initial LP request delays are operational profiles:

| Profile | `lp_request_delay_seconds` |
|---|---:|
| Local development | `60` |
| Public test environment | `3,600` |
| Production environment | `86,400` |

The delay is explicit at activation and may be overridden by policy. It is not
inferred from the network or transaction cadence.

### 10.2 Per-market parameters

Each market independently configures its fees, funding response, margin,
capacity bounds, forced-risk thresholds, and trader-action delay.

#### 10.2.1 Fees, funding, and risk units

| Parameter | Unit | Initial value | Meaning |
|---|---:|---:|---|
| `open_fee_bps` | Bps of size | `0` | Opening fee on opens |
| `close_pnl_fee_bps` | Bps of positive payable PnL | `1,000` | Closing fee as a share of profit (`10%`) |
| `max_funding_rate_bps_day` | Bps/day on position size | `80` | Funding rate at full skew, paid by the larger side and earned by the smaller |
| `market_risk_factor_bps` | Bps of position size | `1,000` | Portion of notional converted into risk units |

`open_fee_bps = 0` keeps opening free at activation while retaining the full
accounting path. Neither opening nor closing fee uses market skew.

#### 10.2.2 Margin and side-risk thresholds

| Parameter | Unit | Initial value | Meaning |
|---|---:|---:|---|
| `initial_margin_bps` | Bps of position size | `500` | Required effective collateral after opening or adding risk |
| `maintenance_margin_bps` | Bps of position size | `250` | Ordinary health floor and one component of liquidation eligibility |
| `recovery_pnl_factor_bps` | Bps of cash LP equity | `250` | Threshold below which a restricted side can recover |
| `warning_pnl_factor_bps` | Bps of cash LP equity | `400` | Threshold that latches the side into warning |
| `adl_pnl_factor_bps` | Bps of cash LP equity | `500` | Threshold permitting ADL |
| `hard_cap_pnl_factor_bps` | Bps of cash LP equity | `600` | Threshold and payout factor for hard-cap settlement |

The PnL-factor thresholds apply independently to each market side. The global
hard-cap-factor limit bounds their aggregate configuration across the active
market registry.

#### 10.2.3 Exposure limits and execution delay

| Parameter | Unit | Initial value | Meaning |
|---|---:|---:|---|
| `max_long_size_open_interest` | Notional | `1,000,000,000,000,000` | Long-side size ceiling |
| `max_short_size_open_interest` | Notional | `1,000,000,000,000,000` | Short-side size ceiling |
| `max_long_base_exposure` | Base units | `1,000,000,000,000,000,000` | Long-side base ceiling |
| `max_short_base_exposure` | Base units | `1,000,000,000,000,000,000` | Short-side base ceiling |
| `order_execution_delay_seconds` | Seconds | `5` | Delay for trader-requested price-sensitive actions |

At seven-decimal notional precision, the initial size ceiling is
`$100,000,000` per side. Exposure ceilings are admission bounds, not targets.

### 10.3 Parameter validation

Validation occurs both when configuration is activated and when an individual
market is added or updated. The declared widths in §2.1.1 make "fits its
formulas" checkable rather than aspirational: every product on the way to a
division is formed in 256-bit and its quotient is range-checked on the way
back to 128 bits, so validation's job is to bound the inputs that feed those
products, not to re-derive their headroom.

The bounds that exist for arithmetic rather than economic reasons are the
duration cap in §2.1.1 and the ceilings on size and base exposure in §10.2.3.
A configuration that satisfies every rule below cannot overflow any formula in
this specification.

#### 10.3.1 Global validation

```text
min_collateral > 0
min_collateral > keeper_liquidation_reward
every keeper reward <= min_collateral

0 <= min_position_lifetime  <= 86,400
0 <  max_price_age_seconds  <= 86,400
0 <  max_order_lifetime_seconds <= 2,592,000
60 <= max_market_order_lifetime_seconds <= max_order_lifetime_seconds

0 < risk_capacity_limit_bps <= BPS
0 <= max_withdraw_utilization_bps <= BPS
0 <= min_deposit_nav_factor_bps <= BPS

0 <= base_borrow_rate_bps_day <= BPS
0 <= max_variable_borrow_bps_day <= BPS

fee_lp_revenue_share_bps <= BPS
borrow_lp_revenue_share_bps <= BPS

max_active_markets > 0
0 < global_hard_cap_factor_limit_bps <= BPS
0 < hard_cap_relatch_band_bps <= BPS
lp_request_delay_seconds > 0
config_timelock_seconds > 0
```

All fixed keeper rewards must be non-negative cash amounts. The three entry-
escrow bounds ensure a later valid reward increase cannot exceed the minimum
collateral already required from every pending entry. Entry creation still
adds action-specific checks against the order's actual escrow:

```text
market entry escrow >= keeper_open_reward
limit entry escrow  >= keeper_limit_order_reward
expiring entry escrow >= keeper_expiry_reward
```

The complete entry checks also include opening fee, minimum collateral, and
initial margin.

For every active-market set:

```text
active_market_count <= max_active_markets

sum(hard_cap_pnl_factor_bps for every active market side)
    <= global_hard_cap_factor_limit_bps
```

#### 10.3.2 Per-market validation

```text
0 <= open_fee_bps <= BPS
0 <= close_pnl_fee_bps <= BPS

0 <= max_funding_rate_bps_day <= BPS
0 < market_risk_factor_bps <= BPS

0 < maintenance_margin_bps <= initial_margin_bps <= BPS

0 <= recovery_pnl_factor_bps
recovery_pnl_factor_bps
    < warning_pnl_factor_bps
    < adl_pnl_factor_bps
    < hard_cap_pnl_factor_bps
    <= BPS

0 < max_long_size_open_interest  <= 10,000,000,000,000,000
0 < max_short_size_open_interest <= 10,000,000,000,000,000
0 < max_long_base_exposure       <= 1,000,000,000,000,000,000
0 < max_short_base_exposure      <= 1,000,000,000,000,000,000

1 <= order_execution_delay_seconds <= 30
```

#### 10.3.3 Configuration-update boundaries

A parameter update is proposed and applied in two phases separated by
`config_timelock_seconds`, with the exemptions listed in §12.3. Each phase
follows these rules:

1. Authenticate the configuration authority.
2. Validate the complete proposed configuration and every cross-parameter
   relationship.
3. Accrue each affected time-based accumulator to the update timestamp using
   the old parameter.
4. Store the new parameter only after that checkpoint.
5. Refresh any forward-looking derived rate or risk state.
6. Emit the old and new values with the effective timestamp.

Fields affecting borrow accrual include the base rate, variable rate, and any
value that changes cash LP equity or admitted risk. A change to the maximum
funding rate requires the affected market to checkpoint before replacement. Threshold changes recompute
the affected risk state from one authenticated snapshot.

Changing `market_risk_factor_bps` additionally requires both sides of the
market to have zero open interest and zero risk units.

The following values are frozen when an action is created:

| Value | Frozen for |
|---|---|
| `execute_after` derived from `order_execution_delay_seconds` | Each pending trader action and attached TP/SL instruction |
| `commit_observed_at` | Each pending trader action and attached TP/SL instruction |
| `expires_at`, bounded at creation by the lifetime cap for its kind | Each expiring entry order |
| `reward` of an LP request | Each pending deposit or withdrawal request |

A later configuration update does not rewrite these stored values. Other fee,
reward, margin, capacity, and risk parameters are read from active
configuration when settlement occurs. A pending action therefore guarantees
its committed trader inputs and timing cursor, not an immutable future
governance configuration.

Entry orders do not snapshot keeper rewards. They use the active open, limit,
or expiry reward at terminal settlement. The global bounds against
`min_collateral`, combined with the entry's minimum escrow requirement, ensure
that any valid later reward remains payable. If the active opening fee, reward,
margin, or capacity policy leaves insufficient collateral to create a healthy
position, the entry follows the normal terminal expected-failure path: pay the
active action reward, refund the remainder, charge no opening fee, and create
no position.

### 10.4 Deployment defaults

The complete initial parameter set is:

```text
GLOBAL
min_collateral                       = 10,000,000       # $1.00
min_position_lifetime                = 60              # 1 minute
max_price_age_seconds                = 60              # 1 minute
max_order_lifetime_seconds           = 604,800         # 7 days, limit entries
max_market_order_lifetime_seconds    = 300             # 5 minutes, market entries
risk_capacity_limit_bps              = 8,500           # 85%
base_borrow_rate_bps_day             = 25
max_variable_borrow_bps_day          = 250
fee_lp_revenue_share_bps             = 9,000           # 90%
borrow_lp_revenue_share_bps          = 9,000           # 90%
config_timelock_seconds              = 172,800         # 48 hours
max_active_markets                   = 8
global_hard_cap_factor_limit_bps     = 10,000
hard_cap_relatch_band_bps            = 2,500           # 25%
max_withdraw_utilization_bps         = 8,000           # 80%
min_deposit_nav_factor_bps           = 1,000           # 10%

KEEPER REWARDS
keeper_open_reward                   = 2,500,000        # $0.25
keeper_limit_order_reward            = 2,500,000        # $0.25
keeper_decrease_reward               = 2,500,000        # $0.25
keeper_close_reward                  = 2,500,000        # $0.25
keeper_tp_reward                     = 2,500,000        # $0.25
keeper_sl_reward                     = 2,500,000        # $0.25
keeper_expiry_reward                 = 2,500,000        # $0.25
keeper_liquidation_reward            = 2,500,000        # $0.25
keeper_adl_reward                    = 2,500,000        # $0.25
keeper_lp_resolve_reward             = 2,500,000        # $0.25

PER MARKET
open_fee_bps                         = 0                # 0% of size added
close_pnl_fee_bps                    = 1,000            # 10% of payable PnL
max_funding_rate_bps_day             = 80
market_risk_factor_bps               = 1,000            # 10% of notional
initial_margin_bps                   = 500              # 5%
maintenance_margin_bps               = 250              # 2.5%
recovery_pnl_factor_bps              = 250              # 2.5%
warning_pnl_factor_bps               = 400              # 4%
adl_pnl_factor_bps                   = 500              # 5%
hard_cap_pnl_factor_bps              = 600              # 6%
max_long_size_open_interest          = 1,000,000,000,000,000
max_short_size_open_interest         = 1,000,000,000,000,000
max_long_base_exposure               = 1,000,000,000,000,000,000
max_short_base_exposure              = 1,000,000,000,000,000,000
order_execution_delay_seconds        = 5

lp_request_delay_seconds  BY DEPLOYMENT PROFILE
local development                    = 60               # 1 minute
public test environment              = 3,600            # 1 hour
production environment               = 86,400           # 1 day
```

Parameters this protocol does not have are absent rather than present and set
to zero: there are no skew-tiered opening or closing fees, no size-based
closing fee, no minimum borrow charge, no funding memory or smoothing
parameter, no keeper revenue share, no keeper reserve, no user execution
budget, no percentage liquidation or ADL reward, no maximum ADL reward, and no
insolvency-touch reward.

## 11. End-to-end examples

These examples use the initial parameters unless a different rate is stated.
Dollar values are displayed to seven decimal places where rounding matters.

Common values are:

```text
PRICE_PRECISION                    = 10,000,000
BPS                                = 10,000
market_risk_factor_bps             = 1,000       # 10% of size
initial_margin_bps                 = 500         # 5% of size
maintenance_margin_bps             = 250         # 2.5% of size
open_fee_bps                       = 0
close_pnl_fee_bps                  = 1,000       # 10% of payable PnL
every keeper reward                = $0.25
```

Each example begins from a valid solvent state. Unmentioned funding is zero,
prices are authenticated, delays and minimum lifetimes have elapsed, and the
relevant action uses a qualifying post-commit price observation.

### 11.1 Successful leveraged market open

A trader commits a `$100,000` BTC long with `$5,100` submitted collateral.
The commitment price is `$49,900`, its acceptable maximum is `$50,100`, and a
keeper later settles it at `$50,000`.

At creation:

```text
submitted collateral transferred to vault = $5,100.00
action_escrow_total increase               = $5,100.00
position exposure created                  = $0
risk capacity reserved                     = $0
```

At settlement:

```text
fill price       = $50,000 <= $50,100 acceptable maximum
base exposure    = floor($100,000 / $50,000) = 2 BTC
risk units       = floor($100,000 * 10%)      = $10,000

opening fee      = ceil($100,000 * 0%) = $0.00
open reward      = $0.25

position collateral = $5,100.00 - $0.00 - $0.25
                    = $5,099.75

initial margin       = ceil($100,000 * 5%)
                    = $5,000.00

$5,099.75 >= $5,000.00                      => margin passes
post-settlement risk units pass capacity    => capacity passes
```

The action escrow becomes zero, the keeper receives `$0.25`, and `$5,099.75`
is relabelled as position collateral. The position snapshots its funding and
borrow indices at settlement. With the opening fee set to zero,
LP and protocol opening-fee revenue are both zero.

### 11.2 Market open rejected by slippage

The same trader commits the same long and transfers `$5,100`. The acceptable
maximum remains `$50,100`, but the first eligible fill is `$50,200`:

```text
fill price = $50,200 > $50,100 acceptable maximum
result     = terminal expected failure

opening fee       = $0.00
keeper reward     = $0.25
owner refund      = $5,100.00 - $0.25 = $5,099.75
position created  = no
exposure added    = $0
risk units added  = $0
```

The action record and its complete escrow label are removed. The keeper and
refund transfers total the original `$5,100`, so no cash or claim is stranded.
The failed action cannot retry at another price.

### 11.3 A small profitable close

A `$100,000` position has `$5,000` stored collateral and closes with `$30` of
positive payable price PnL. It has no funding. It was open for 15 minutes at
`25` bps/day on `$10,000` risk units:

```text
borrow due = ceil(
    $10,000 * 25 / 10,000 * 900 / 86,400
) = $0.2604167

close reward = $0.25
```

The closing-fee calculation is:

```text
nominal fee = ceil($30 * 10%) = $3.00

profit after senior items =
    $30.00 - $0.2604167 - $0.25
  = $29.4895833

collected closing fee = min($3.00, $29.4895833)
                      = $3.00
```

Final settlement is:

```text
starting collateral      $5,000.0000000
+ payable PnL                $30.0000000
- borrow                      $0.2604167
- keeper reward               $0.2500000
- closing fee                 $3.0000000
------------------------------------------------
trader payout             $5,026.4895833
```

The fee is a tenth of the price profit however small that profit is, and a
close with no price profit pays none.

The collected closing fee splits as:

```text
LP residual       = floor($3.00 * 90%) = $2.70
protocol claim    =                    = $0.30
```

The borrow splits into `$0.2343750` for LP residual and `$0.0260417` for the
protocol.

### 11.4 A large profitable close

A `$100,000` position with `$5,000` stored collateral closes after one day
with `$2,000` of payable price PnL. The borrow rate was a constant `87.5`
bps/day on its `$10,000` risk units:

```text
borrow due = $10,000 * 0.875% = $87.50
close reward = $0.25

nominal fee = $2,000 * 10% = $200.00

profit after senior items = $2,000 - $87.50 - $0.25
                          = $1,912.25
collected closing fee     = min($200, $1,912.25)
                          = $200.00
```

Final payout:

```text
$5,000 + $2,000 - $87.50 - $0.25 - $200 = $6,712.25
```

The closing fee distributes:

```text
LP residual       = $180.00
protocol claim    =  $20.00
```

Borrow separately distributes `$78.75` to LP residual and `$8.75` to the
protocol. The keeper receives no share of borrow.

### 11.5 Losing close

A `$100,000` position has `$5,000` stored collateral, `$1,000` of payable
price loss, `$25` of borrow due, and no funding:

```text
starting collateral      $5,000.00
- payable price loss      $1,000.00
- borrow                     $25.00
- close reward                $0.25
- closing fee                 $0.00
-------------------------------------
trader payout             $3,974.75
```

The closing fee is zero because payable price PnL is negative. The position
still pays borrow and the fixed close reward. Collected borrow distributes
`$22.50` to LP residual and `$2.50` to the protocol.

### 11.6 Increase and borrow-window reset

*Removed in `b42e5fe`* together with position increase.

### 11.7 Partial decrease

A long position entered at `$50,000` with:

```text
size               = $100,000
base exposure      = 2 BTC
risk units         = $10,000
stored collateral  = $10,000
```

The trader decreases `25%`, removing `$25,000` of size at a `$52,000` fill.
The proportional removal is:

```text
base removed       = 0.5 BTC
base remaining     = 1.5 BTC
risk removed       = $2,500
risk remaining     = $7,500
payable PnL removed = 0.5 * ($52,000 - $50,000)
                    = $1,000
```

At this checkpoint the complete old position window contains:

```text
funding received              = $10.00
funding owed                  =  $7.00
borrow due                    =  $1.00
decrease reward               =  $0.25
```

The closing fee on the removed portion is:

```text
nominal fee = $1,000 * 10% = $100.00

profit after senior items =
    $1,000 + $10 - $7 - $1 - $0.25
  = $1,001.75

collected closing fee = $100.00
```

Capitalization and mutation leave:

```text
starting stored collateral      $10,000.00
+ funding received                  $10.00
- funding owed                       $7.00
- borrow                             $1.00
+ realized payable PnL            $1,000.00
- decrease reward                    $0.25
- closing fee                      $100.00
--------------------------------------------
resulting stored collateral      $10,901.75
resulting size                   $75,000.00
```

No cash is paid out during the decrease; residual realized profit remains
position collateral. The old funding and borrow windows are fully settled.
The surviving `$7,500` of risk exposure starts a new borrow window with
nothing owed.

### 11.8 Funding payer and receiver

A market has `$400,000` of long size and `$100,000` of short size, unchanged
for one day. Its skew is `0.6` and longs pay. With an `80` bps/day maximum
funding rate:

```text
rate = 80 * 0.6^2 = 28.8 bps/day

longs pay    = $400,000 * 0.288% = $1,152.00
shorts earn  = $100,000 * 0.288% =   $288.00
LPs keep     = $1,152 - $288     =   $864.00
```

The `$288` became a receiver claim as it accrued; the `$864` is never a claim
and reaches LP residual equity when the longs pay.

Assume both sides close flat after one day and the borrow rate was `87.5`
bps/day on risk units:

```text
long risk units   = $40,000
long borrow       = $40,000 * 0.875% = $350.00
long close reward = $0.25
long net cost      = $1,152 + $350 + $0.25
                   = $1,502.25

short risk units   = $10,000
short borrow       = $10,000 * 0.875% = $87.50
short funding received                  = $288.00
short close reward                      = $0.25
short net funding benefit = $288 - $87.50 - $0.25
                          = $200.25
```

Both closes have zero price PnL, so both closing fees are zero. Funding sends
`$288` to the receiver and `$864` to LP residual; it sends nothing to the
protocol or keeper. The combined `$437.50` borrow payment separately
sends `$393.75` to LP residual and `$43.75` to the protocol.

### 11.9 Liquidation after a violent price movement

A `$10,000` position has `$500` stored collateral. Its maintenance margin and
liquidation threshold before a gap are:

```text
maintenance margin = $10,000 * 2.5% = $250.00
fixed liquidation reward            =   $0.25
liquidation threshold = max($250, $0.25) = $250.00
```

A violent price move produces `$501` of payable loss before a keeper can act.
The position also has `$1` of borrow due and no funding:

```text
effective collateral = $500 - $501 - $1 = -$2.00
-$2.00 <= $250.00                         => liquidatable
```

Forced settlement applies the priority order:

```text
position collateral available                  $500.00
negative PnL requested                          $501.00
negative PnL collected                          $500.00
uncollectible negative PnL reported               $1.00

borrow requested                                  $1.00
borrow collected                                  $0.00
uncollected borrow                                 $1.00  # forgone revenue

liquidation reward                                 $0.25
paid from position                                 $0.00
paid from LP residual                              $0.25

closing fee                                        $0.00
trader payout                                      $0.00
```

The position and all its exposure are removed. The keeper remains willing to
perform the liquidation because the fixed reward is guaranteed even though the
price jumped through the intended collateral buffer. The uncollected borrow
does not become a protocol claim.

### 11.10 Automatic deleveraging

Cash LP equity is `$1,000,000`, and one market side has `$80,000` of aggregate
positive PnL. Its PnL factor is `8%`, above the `6%` hard-cap threshold:

```text
hard-cap value     = $1,000,000 * 6%      = $60,000
side payout factor = $60,000 / $80,000    = 0.75
```

That factor is stored on the side at the moment it latches into `HardCap`,
along with the `$80,000` denominator it was measured against. Neither moves
again until the side's positive PnL grows past `$100,000` — the `2,500` bps
band of §6.5 — or the side leaves `HardCap`.

A position selected for ADL has `$5,000` stored collateral and `$10,000` raw
positive PnL. It owes `$25` of borrow and no funding:

```text
raw position PnL       = $10,000.00
payable position PnL   = $10,000 * 0.75 = $7,500.00
ADL keeper reward      = $0.25
closing fee            = $0.00

trader payout = $5,000 + $7,500 - $25 - $0.25
              = $12,474.75
```

Now suppose a second position on the same side, identical in every respect,
is deleveraged immediately afterwards. The first settlement moved cash LP
equity twice: down `$7,500` for the profit credited to the position label, and
up `$22.50` for the borrow collected, of which `$2.50` became a protocol
claim. The side's aggregate positive PnL fell by the `$10,000` of raw profit
that left with the position:

```text
cash LP equity   = $1,000,000 - $7,500 + $22.50 = $992,522.50
hard-cap value   = $992,522.50 * 6%             =    $59,551.35
side positive    = $80,000 - $10,000            =    $70,000.00
recomputed factor = $59,551.35 / $70,000        =     0.8507336
```

A factor recomputed at this point would pay the second trader
`$8,507.3357142`, against the `$7,500` the first received for an identical
position — a difference of over `$1,000` decided by nothing but which one a
keeper reached first. The stored snapshot is what makes both receive `$7,500`.

It is the band, not the snapshot, that keeps the side's total payout near the
`$60,000` measured when it latched. A frozen factor bounds the side only at the
instant of latching: if the price keeps running, raw aggregate profit grows and
every position still pays `0.75` of a larger number, so `$200,000` of side
profit would pay out `$150,000` against a `$60,000` cap.

With the band, the side re-latches the moment its positive PnL reaches
`$100,000`. Suppose it does so with cash LP equity down to `$950,000` after the
payouts already made:

```text
hard-cap value     = $950,000 * 6%        = $57,000
side payout factor = $57,000 / $100,000   = 0.57
reference PnL      = $100,000
```

Every position on the side now scales at `0.57` instead of `0.75`, and the next
re-latch waits for `$125,000`. The running exposure is held to `1.25x` the cap
value measured at the most recent latch, and each crossing measures against an
LP equity that the previous band's payouts have already reduced.

ADL removes the complete position, pays only the fixed ADL reward from its
value, charges no closing fee, and clears its pending mutation and triggers.
The side risk state is recalculated after exposure is removed, and if that
recalculation takes the side out of `HardCap` the stored factor returns to one
whole.

### 11.11 Expired-order cleanup

A trader transfers `$5,100` for an entry order. It remains unexecuted until
its exact expiry boundary. At `now == expires_at`, execution and owner
cancellation are closed, while keeper cleanup is permitted:

```text
entry collateral held as action escrow = $5,100.00
active expiry reward                    =     $0.25

opening fee collected                   =     $0.00
keeper receives                         =     $0.25
owner refund                            = $5,099.75
position created                        = no
```

The keeper transfer and owner refund equal the complete escrow. The action and
escrow claim are removed, no exposure or fee revenue is created, and the order
cannot later execute. A valid later reward increase would use the new active
expiry reward, bounded by `min_collateral`, with the remainder refunded in the
same way.

## 12. Operational contract

Sections 2 through 11 define the economics. This section defines what the
surrounding system must provide for those economics to hold: the token the
vault holds, what pausing means, who may change what, how state survives an
upgrade, how failures are reported, what the protocol emits, what it requires
of the oracle, and what it assumes rather than guarantees.

Reentrancy is not treated here. The host rejects an attempt to re-enter a
contract already on the call stack, so the ordering rules in §4.9 and §6.10 —
accrue before mutate, credit before collect — exist for accounting
correctness, not as a reentrancy defence, and must not be weakened on the
grounds that reentrancy is impossible.

### 12.1 Collateral and share token requirements

The vault holds exactly one collateral token, `vault_asset`, and its balance is
the sole authority for physical cash (§2.2). That makes the token part of the
trust boundary, so its properties are requirements rather than assumptions.

```text
decimals(vault_asset) == 7
```

Every cash amount in this specification is stated at `PRICE_PRECISION = 10^7`
and compared directly against the token balance. A token with different
decimals would make every claim wrong by a power of ten, and no conversion
factor is permitted, because §2.2 forbids maintaining a second authoritative
cash counter that a conversion would amount to. Seven decimals is also the
Stellar convention, so this is a check rather than a constraint.

The token must further satisfy:

- **No transfer fee.** §9.1 requires a transfer into the vault to increase
  physical cash and exactly one ownership label by the same amount. A token
  that delivers less than it debits breaks that identity on the first deposit.
- **No rebasing and no balance change outside transfers.** An unsolicited
  increase is tolerated and belongs to LPs (§2.2), but a decrease the vault did
  not authorize creates a silent shortfall against claims it has already
  recognized.
- **No supply or precision change after activation.**

A transfer **to** a participant can fail for reasons the vault cannot inspect,
and not all of them belong to the issuer. On Stellar a classic account can hold
the asset only through a trustline: the issuer can deauthorize it, and the
holder can remove it at will once its balance is zero. A Stellar Asset Contract
transfer to an account with no authorized trustline fails.

A payment that reverts its settlement hands the recipient a veto over that
settlement, and the recipient is often the party the settlement is against:

- an owner who stops receiving makes their own liquidation revert for as long
  as any residual collateral would be paid to them, turning a maintenance-
  margin liquidation into bad debt;
- a refund that reverts undoes the terminal failure it belongs to and keeps
  the commitment alive as a free retry (§8.2); and
- an LP whose withdrawal payout reverts blocks the FIFO head, and with it every
  LP queued behind them, permanently.

So every payment to a position owner, action owner, or LP is **delivered or
held**. The transfer is attempted; if it fails, the amount becomes an explicit
claim — `unclaimed_payout_total` in the position manager's claim equation
(§2.5), or a balance the request router holds outside the vault for LP
payouts — and the owner withdraws it later with `claim_payout` or
`claim_lp_payout`. The settlement completes either way (§6.12's
`deliver_to_owner`).

Keeper rewards and self-initiated claims stay plain transfers. The keeper and
the claimant name the address they are paid at, and one who cannot receive
fails only their own call, which any other keeper can make instead.

The LP share token is a separate token controlled by the vault:

```text
decimals(share_token) == 13        # 7 collateral decimals + SHARE_SCALE
mint and burn authority == vault only
```

Shares are ordinary transferable tokens. A holder who acquires shares outside
the request queue still redeems them through it, so the FIFO delay, the
free-capital bound, and the withdrawal gates of §7.17 apply to every holder
identically. A secondary market may therefore price shares below their marked
value whenever the queue is long or withdrawals are gated; that discount is
information about the queue, not a claim against the vault.

### 12.2 Pause semantics

The rule is:

**A pause stops the vault taking on risk. It never stops anyone shedding it.**

That single principle decides every operation, and it is implemented through
one existing predicate rather than a check scattered across the call sites:

```text
function side_accepts_new_exposure(side):
    return not ledger.paused
       and side.risk_state in { Normal, Warning }
```

A pause is therefore a vault-wide restricted state, and every path that adds
exposure already knows what to do. A pending market open or limit open that
becomes eligible during a pause takes the ordinary
expected-failure route of §8.9: it terminates, pays its action reward, refunds
its escrow, charges no opening fee, and creates no position. A pause drains
the pending risk-adding queue rather than freezing it, so no order waits for
an unpause that may never come.

| Operation | While paused |
|---|---|
| Create any entry order | Rejected at creation |
| Settle a pending entry | Terminates as an expected failure |
| Cancel a limit order, clean up an expired order | Allowed |
| Add collateral | Allowed |
| Decrease, close, take-profit, stop-loss | Allowed, under the caller rules of §7.0 |
| Cancel a decrease or close past its grace period | Allowed |
| Liquidation, ADL | Allowed |
| Create or resolve an LP request | Rejected; pending requests wait (vault pause or protocol pause) |
| Disable a market / enable a market | Allowed / `unpause_authority` only |
| Claim protocol revenue | Rejected |
| Global and market checkpoints | Always run |

`require LP requests are currently allowed` in §7.17 means `not paused`, and
nothing else: every other gate, the side risk states included, is evaluated
when the request resolves. The vault's own pause and the
protocol's pause both hold LP requests; a resolution attempted during either
returns `NotReady` and changes nothing. An earlier revision failed pending
requests during a vault pause instead, charging each deposit the resolve reward
for an outage its owner did not cause.
Pending LP requests are safe to leave waiting precisely because the `Expired`
outcome no longer exists: the queue resumes where it stopped, with every
request's escrow intact.

Two entries in that table need their reasons stated. Protocol revenue claims
are blocked because the same authority can generally pause; leaving both
available at once creates a pause-and-drain path that costs nothing to close.

Accrual never pauses. The global borrow index, every market's funding index,
and both checkpoint clocks advance across a pause exactly as they would
otherwise, and §4.7 already states this for borrow. That is only fair because
exits stay open: a trader who does not want to keep paying borrow through an
incident can close, and a position that becomes unhealthy can still be
liquidated. A pause that blocked exits while continuing to charge for time
would be charging for a service it had withdrawn.

### 12.3 Authorization and governance

Four authorities appear in the storage model. They are distinct roles and
should be distinct keys.

| Authority | May |
|---|---|
| `configuration_authority` | Propose and cancel parameter changes, register and deregister markets (all through the MarketGovernor) |
| `pause_authority` | Set `paused` and disable a market; may not clear either |
| `unpause_authority` | Clear `paused` and re-enable a market |
| `oracle_authority` | Propose and cancel a replacement price feed (`configuration_authority` may also cancel one, so revoking a compromised oracle key is enough to stop its proposal) |
| `protocol_recipient` | Claim accumulated protocol revenue |
| `KEEPER` | Settle market and limit entries, take-profit, stop-loss, and ADL; settle a decrease or close during its grace period (§7.0) |

`KEEPER` is an allowlist of settlement callers, not an authority over funds
or configuration. It decides who may choose the settling observation where
that choice has value to the party who would otherwise make it. Liquidation,
expired-entry cleanup, index checkpoints, and LP request resolution need no
role, and a decrease or close stops needing one `KEEPER_GRACE_SECONDS` after
it becomes executable (§8.4).

Pausing and unpausing are split on purpose. Pausing is a safety action whose
worst case is lost volume, so it should sit behind a fast key that can act
without ceremony. Unpausing re-admits risk, so it belongs with the slower
authority alongside configuration.

Parameter changes are two-phase and delayed:

```text
propose_configuration(authority, proposal):
    validate the complete proposal under §10.3
    store it with effective_at = now + config_timelock_seconds

apply_configuration(proposal_id):                  # permissionless
    require effective_at <= now <= effective_at + config_timelock_seconds
    checkpoint every accumulator the change affects, under the old value
    store the new values
    emit old and new values with the effective timestamp

cancel_configuration(authority, proposal_id):
    remove the proposal
```

**Where this lives.** Proposals, timelocks, lapse windows, and the
conservative fast path live in a separate **MarketGovernor** contract, split
out of the PositionManager in `10c845d` to fit the network's contract-size
limit. The PositionManager keeps the live configuration, because every
settlement reads it. It accepts changes only through governor-only
`install_global_config`, `install_market_config`, `install_price_feed`, and
`deregister_market`, each carrying the `actor` who triggered the change so
events still name a person. The governor's address is fixed in the
PositionManager's constructor. The PositionManager re-validates every
install: §10.3's per-config checks, plus the market-count and hard-cap-sum
bounds over the whole market set. A compromised governor can therefore
install only configurations the PositionManager would itself accept. The
governor runs the per-config checks again at proposal time, so an invalid
proposal fails up front instead of lapsing at apply.

Applying is permissionless — the authorization happened at proposal and the
delay is the protection — so a proposal must also **lapse**. One that nobody
applied within `config_timelock_seconds` of becoming effective expires; without
that bound a proposal validated against a book and an intent that no longer
exist would remain a standing capability for anyone to land at the moment of
their choosing. The proposing authority can also withdraw a proposal at any
time before it is applied.

At most one proposal of each kind is pending — one global, one per market —
and a newer decision always displaces an older one. A change that installs at
once under the exemptions below removes the pending proposal of the same kind
as it does so, and deregistering a market removes that market's pending
proposal. Otherwise a delayed proposal written against the old configuration
could later be applied over the conservative change that was made after it, or
onto a market that no longer exists.

A price feed change follows the same two phases under `oracle_authority`. The
feed decides every fill and every liquidation, so repointing it is not one of
the exemptions below: an instant switch would let a single key reprice the
whole book. The cost is stated rather than hidden — replacing a failed provider
waits out the timelock, during which §12.7.3's outage behaviour applies.

An upgrade can change anything a configuration change can, so every
contract's upgrade timelock is at least `config_timelock_seconds`. That
includes the MarketGovernor: upgrading it must never be a faster path to new
configuration than proposing it; a shorter
upgrade delay would be a way around the configuration delay. The configuration
manager, which owns roles rather than economic state, cannot read that value
and relies on its own minimum.

The delay exists because almost every parameter here can move value between
parties who cannot react instantly. Raising `close_pnl_fee_bps` taxes open
positions at settlement; lowering `hard_cap_pnl_factor_bps` reduces payouts on
a side that is already restricted; changing `maintenance_margin_bps` makes
positions liquidatable that were not. A timelock does not prevent any of that,
but it makes it observable in advance, which is the difference between a
governance action and a surprise.

```text
config_timelock_seconds initial value: 172,800   # 48 hours
```

`config_timelock_seconds` itself cannot be set below one day, so a single
delayed proposal cannot make every later change effectively instant.

Two categories are exempt, and only these two: setting `paused`, and any
change that is validated to move an **admission** bound in the more
conservative direction — lowering an exposure ceiling, lowering
`risk_capacity_limit_bps`, raising `initial_margin_bps`. Those bind only when
new risk is admitted. Registering a brand-new market also installs at once,
since it has no positions to affect; re-registering a market that was
deregistered waits out the timelock like any other change to a known market. `maintenance_margin_bps` is not exempt in either
direction: raising it is conservative for the vault and is also the change that
makes open positions liquidatable on the spot. A protocol that must wait 48 hours to become safer has the
timelock pointed the wrong way. Every exempt change still checkpoints under
the old value first, and still emits.

Nothing in this specification grants an authority the ability to move position
collateral, escrow, or LP equity directly. There is no
administrative transfer, no forced position closure outside liquidation and
ADL, and no path from any authority to a trader's funds other than the
economics defined in sections 3 and 6.

### 12.4 Storage lifetime, upgrade, and migration

§5.14 requires that no live position, pending action, escrow, or protocol
claim disappears through storage expiry. On Soroban that
is a statement about storage type and TTL, so it is made concrete here.

| State | Storage | TTL |
|---|---|---|
| Global ledger, configuration, authorities | Instance | Extended on every operation |
| Position, pending action, LP request | Persistent | Extended on every touch |
| Market configuration and accounting | Persistent | Extended on every touch |
| Unclaimed payout balance (§12.1) | Persistent | Extended on every touch |

Nothing economic is stored as temporary. Every persistent entry must be
extendable permissionlessly, because a position whose owner has gone quiet
must still be liquidatable. Any account can extend any entry with the
network's `ExtendFootprintTTL` operation, so the contracts expose no
extension entry points of their own. An implementation that lets an entry expire has destroyed a claim,
which no rule in §9 permits.

`state_version` is the migration guard:

```text
STATE_VERSION = the version this build understands

every operation:
    require ledger.state_version == STATE_VERSION
```

An upgrade that changes any stored layout ships with a migration that is the
only operation permitted to run against the previous version, and that
advances the ledger's own `state_version` when it completes. The guard is the
value every operation reads, so recording the new version anywhere else leaves
the vault rejecting every operation forever. Until it has run, every other
entry point rejects. This is deliberately blunt: a half-migrated vault whose
aggregates no longer equal the sum of their records violates §5.11, and there
is no safe way to keep trading through that.

A migration that cannot complete in one transaction must be resumable and must
leave the vault rejecting operations until it finishes. It may not interleave
with settlement.

### 12.5 Error taxonomy

Errors are part of the interface. A caller that cannot distinguish "your price
bound was missed" from "the oracle has too few sources" cannot report anything
useful, and a front end that guesses will guess wrong.

Each contract owns a disjoint numeric range, assigned once and never reused:

| Range | Owner |
|---|---|
| `1–99` | Position manager |
| `100–199` | Vault |
| `200–299` | *Vacant* — the deleted oracle router's range |
| `300–399` | Configuration manager |
| `400–499` | Request router |

The request router takes a range of its own rather than sharing the vault's.
`resolve_next` calls straight into the vault, so one range across both would
make a returned code ambiguous between the two halves of the LP path —
precisely the collision disjoint ranges exist to prevent. `200–299` stays
empty rather than being recycled: a code that once meant one thing and later
means another is worse than a gap, because old clients and old logs keep
resolving it the old way.

Two rules follow:

1. **A code is never reused across contracts.** Disjoint ranges make a raw
   code globally unambiguous without needing to know which contract produced
   it. Two contracts numbering from `1` would each own a code `9`, and a
   caller receiving it could not tell a rejected price bound from a loss of
   oracle quorum — two conditions with opposite remedies.
2. **A cross-contract error is wrapped, never passed through.** When the
   position manager calls the external price feed and the call fails, it
   returns its own error — `PriceUnavailable` or `StalePrice` — rather than
   whatever the feed raised. Propagating the inner code unchanged is what
   makes a foreign code look native, and the feed is a third party whose
   numbering this protocol does not control at all.

Codes are grouped by cause so a caller can react to a class without
enumerating every member:

| Class | Meaning for the caller |
|---|---|
| Authorization | The caller is not who this operation requires |
| Not found | The identifier does not exist or was already consumed |
| State | The vault or market is in a state that forbids this operation, including paused |
| Validation | The arguments are structurally invalid |
| Oracle | No qualifying price: the feed had none, or its latest observation is too old |
| Accounting | An invariant from §9 would be violated; always a bug or corruption |
| Arithmetic | Overflow or a failed narrowing check from §2.1.1 |

The `Accounting` and `Arithmetic` classes must never be reachable through
ordinary use. If either can be triggered by a well-formed call, that is a
defect in this specification or its implementation, not a user error.

Expected terminal failures are not errors. Slippage, insufficient capacity, an
exposure cap, and a blocked market side all complete successfully and record
`Failed` with a reason (§8.9). They appear in results, not in error codes.

The exposure cap is the one condition with both forms, because it is checked
twice. At settlement it is the `Failed` reason above. At order creation it
reverts with the position manager's `ExposureCapExceeded` (code `34`), a
`State` error: nothing was committed, so there is nothing to terminate.

### 12.6 Emitted results

Every terminal outcome emits exactly one structured event. Events are the only
durable record of a terminal state — §5.6 removes the pending record and §5.14
removes the position — so an off-chain consumer that misses an event cannot
reconstruct it from state.

Every event carries a common envelope:

```text
EventHeader {
    event_version
    ledger_timestamp
    market_id            # absent for vault-wide events
    actor                # the caller credited with the action
}
```

The required events and the fields a consumer cannot do without:

| Event | Required fields |
|---|---|
| `ActionCommitted` | action id, kind, owner, payload, `execute_after`, `commit_observed_at`, escrow |
| `ActionSettled` | action id, kind, resulting position id, fill price, `fill_observed_at`, keeper reward |
| `ActionFailed` | action id, kind, reason, keeper reward paid, owner refund |
| `ActionCancelled` / `ActionExpired` | action id, refund, keeper reward |
| `PositionOpened` | position id, owner, direction, size, base exposure, collateral, entry price |
| `PositionChanged` | position id, size and base delta, realized payable PnL, every senior item collected (funding as one `funding_paid` amount), closing fee, resulting state |
| `PositionClosed` | position id, reason, payable PnL, profit the vault could not pay, senior items (funding as one `funding_paid` amount), closing fee, payout, unpaid amounts |
| `Liquidated` | position id, effective collateral, threshold, reward from position, reward from LP, unpaid reward, bad debt |
| `Deleveraged` | position id, side factor before and after, payout factor applied, payable PnL, reward |
| `FundingCheckpoint` | market, payer side, index delta, amount newly owed to receivers, elapsed seconds |
| `MarketCheckpoint` | market, both funding indexes (`long_pays_index`, `short_pays_index`), side aggregates |
| `BorrowCheckpoint` | index delta, rate applied, rate after |
| `RiskStateChanged` | market, side, previous state, next state, PnL factor |
| `RevenueDistributed` | source, collected amount, LP and protocol shares |
| `PayoutDeferred` / `PayoutClaimed` | owner, amount — a payout or refund held under §12.1, and its later withdrawal |
| `LpRequestCreated` / `LpRequestResolved` | request id, owner, kind, amount, reward; execute-after on creation; status and settled amount on resolution |
| `DepositSettled` / `WithdrawalSettled` | owner, assets, shares, share supply and marked NAV after the settlement |
| `ConfigurationProposed` / `ConfigurationApplied` | field, old value, new value, effective timestamp |
| `PriceFeedProposed` / `PriceFeedChanged` | feed address, effective timestamp |
| `ProposalCancelled` | which proposal: global, market, or price feed |

Three requirements make these usable rather than decorative:

- Amounts are emitted as **collected**, never as nominal. A waived closing fee
  and an uncollected borrow are reported as what they were, zero collected,
  with the waived amount separate. This mirrors §3.7: shares are calculated
  from what was collected, and an indexer that sums nominal fees will not
  reconcile against the ledger.
- Every event that changes cash ownership carries enough to reproduce the
  change. The sum of an event's parts equals the amount it moved, so §9.1 is
  checkable from the event stream alone.
- `event_version` is bumped whenever a field's meaning changes, never silently
  reused. Consumers pin the version they understand.

### 12.7 Oracle interface

The protocol owns no oracle. It reads a third-party price feed, and every
price-sensitive rule in this specification rests on two things that feed
supplies: a price, and an **observation stamp** saying when the data behind
that price was sampled. §8.6's fresh-price guarantee is a comparison between
such a stamp and the commitment it settles.

Source aggregation — median, quorum, deviation rejection — is the provider's
concern and is not specified here. What stays in this protocol is what only it
can decide: how old a price may be before an action refuses it, that a
non-positive or future-dated price is never a price, and the per-action price
bounds a trader sets.

#### 12.7.1 Required read interface

The interface is the SEP-40 subset the protocol uses:

```text
PriceData {
    price       # i128 at PRICE_PRECISION
    timestamp   # when the data behind the price was sampled
}

lastprice(symbol) -> Option<PriceData>
decimals()        -> u32               # must equal PRICE_DECIMALS
```

A provider whose entry point differs is bridged by a thin adapter contract;
the adapter is deployment wiring, not protocol. `decimals` is checked when a
feed is proposed and again when the proposal is applied (§12.3).

`read_stamped_price` is the single price primitive named throughout sections 7
and 8 — at commitment, at settlement, and on the forced paths alike. It
refuses, as unavailable:

- a missing price, or a feed call that fails;
- a non-positive price; and
- a stamp later than the ledger's current time;

and, as stale, a stamp older than `max_price_age_seconds` (§8.6).

The stamp must be the **sampling** time, never the time the value was served.
§8.6 no longer depends on the feed publishing promptly — comparing the fill
against `created_at` rejects any observation sampled before the commitment,
however late it lands — but a feed that re-stamped a retained value with the
time it served it would still claim information it does not have.

On the forced paths, §7.13 and §7.14 use one snapshot for both eligibility and
settlement, so the age bound is the whole of the freshness protection there. A
keeper able to settle against a momentary adverse print can liquidate against
it for as long as that print stays inside `max_price_age_seconds`.

#### 12.7.2 Synchronized LP marks

LP accounting marks every active market at one timestamp (§4.9). The protocol
does not rely on a separately published round for this: the LP settlement
transaction reads each active market's price itself, so every mark shares that
transaction's ledger time. The active-market registry bound of §5.1 is what
keeps that loop inside a transaction budget.

The cost is a liveness dependency across markets. A stale or missing price for
**any** active market with open exposure refuses every LP resolution until it
returns, because a NAV that silently omitted a market would misprice every
share. A market with no exposure contributes nothing at any price and is
skipped. Positions in
the other markets continue to trade and liquidate normally.

#### 12.7.3 Failure behaviour, and what it costs

A refused read reverts the calling operation.

For trader actions a revert is the correct outcome and costs little: the
action stays pending, nothing is charged, and it settles when prices return.
The only difference from a `NotReady` return is that a revert emits nothing,
so an off-chain consumer sees an unexplained failed transaction rather than a
reason.

For forced actions the cost is real. Liquidation and ADL both need a price,
and both revert without one, so **during a feed outage the protocol cannot
reduce risk while borrow and funding keep accruing** (§4.7). Positions that
should have been liquidated are liquidated later, at whatever price returns,
with the interim accrual still owed and LP equity absorbing whatever the
collateral no longer covers.

A provider-side guard that rejects the aggregate — sources disagreeing past a
deviation bound, quorum lost — blocks every open and every close together.
This specification states the requirement and does not prescribe the
provider's mechanism:

> A risk-reducing operation must not be blocked by a guard whose purpose is to
> protect risk-adding operations.

#### 12.7.4 Configuration

| Value | Requirement |
|---|---|
| Feed price decimals | Exactly `7`, matching `PRICE_PRECISION`; checked at proposal and at apply |
| `max_price_age_seconds` | Governed (§10.1.1); must cover the feed's publication cadence |
| Feed address | Changed only through the timelocked proposal of §12.3 |

`max_price_age_seconds` is the one to choose deliberately. It bounds how old
the data behind an accepted price can be, so on the forced paths it is the real
width of the window a keeper can choose a price from. Set it below the feed's
publication cadence and every action refuses between publications; set it far
above and a quiet feed's last print stays actionable long after the market has
moved.

### 12.8 Stated assumptions and residual risks

Some properties of this design are not guaranteed by any rule in it. They hold
because of how the surrounding world behaves, or they do not hold at all and
the exposure is accepted. Each entry names what is assumed, what happens if
the assumption fails, and what bounds the damage.

#### 12.8.1 An allowlisted keeper settles promptly

Whoever chooses *when* to settle also chooses *which price* settles, and the
protocol never names a mandatory observation. Where that choice is worth
something to the trader — an entry, a take-profit, a stop-loss, a decrease or
close — only an account holding `KEEPER` may make it (§7.0). The trader
cannot settle their own action at the observation they prefer.

That is a rule about who, not about when. Nothing obliges a keeper to settle
at the first qualifying observation, and the design assumes the allowlisted
keepers do so and have no position in the outcome. If a keeper is slow, an
entry runs as an option until its deadline: the lifetime caps of §8.5 — five
minutes for a market entry, a week for a limit one — bound it. If a keeper is
absent, an exit is not trapped: after `KEEPER_GRACE_SECONDS` anyone may settle
a decrease or close and its owner may cancel it (§8.4), at the cost that the
owner then holds the timing choice. If a keeper is dishonest, it can pick
among the observations inside `max_price_age_seconds` for every action it is
allowed to settle; the allowlist is the only thing that addresses that, which
makes the set of `KEEPER` holders the assumption most worth monitoring.

Take-profit, stop-loss, and ADL have no fallback caller. Without a keeper they
do not execute; the position stays open and its holder exits by an ordinary
close. Liquidation never depends on the allowlist: any account may perform it
and take the reward.

The fixed `$0.25` reward is the whole incentive. It is not indexed to position
size, gas price, or urgency, so it is a bet that settling remains profitable
at the smallest position the vault admits. Liquidating a maximum-leverage
position near its threshold pays the same as settling a resting limit order.
If that stops being true, the failure is silent: keepers simply stop, and the
first visible symptom is unliquidated positions rather than an error.

#### 12.8.2 Fills happen at the oracle price, with no spread

A trader opens and closes at the aggregated oracle mid. There is no spread, no
price impact, and no size-dependent execution penalty, so a large position
costs the same per unit as a small one.

This is a deliberate simplification and it has a cost: the vault is the
counterparty to every trade at a price it did not quote. Adverse selection —
traders systematically taking the side that is about to be right — is not
priced at execution at all. It is priced afterwards, and only in aggregate, by
funding on directional imbalance (§3.4) and borrow on consumed capacity
(§3.3).

The execution delay and fresh-observation rule (§1.13) are what keep this from
being exploitable at the tick level, by ensuring a trader cannot commit after
seeing a move and settle against the price they already saw. They do not
address a trader who is simply better informed over minutes or hours. That
exposure sits with LPs and is compensated by fee and borrow revenue, not
eliminated.

#### 12.8.3 Funding is measured and charged on size

Skew, and therefore who pays and at what rate, is derived from each side's
position size (§3.4.1), and both the payer's obligation and the receiver's
credit are per unit of position size (§3.4.4). One quantity answers both
questions, which is what makes the receivers' total always covered by the
payers' total (§9.3).

What size does not measure is the price risk LPs carry. That depends on base
exposure, and the two differ whenever the sides entered at different average
prices: a market can be balanced in size while LPs are net exposed in base, or
the reverse. Funding therefore tracks the imbalance of committed notional, not
the vault's exact directional exposure. The base-exposure caps (§10.2.3) and
the side PnL thresholds (§6.5) bound that exposure directly; funding is not
relied on to do so.

#### 12.8.4 The oracle answers, and the token behaves

Liquidation and ADL both require a price and both revert without one, while
borrow and funding keep accruing (§12.7.3). Nothing here bounds the length of
an outage or the loss it can produce; the mitigations are operational.

A participant who cannot receive the collateral token — a frozen, deauthorized,
or removed trustline — no longer blocks anything: their payouts are held as
claims (§12.1). What is still trusted is the token's behaviour toward the vault
itself: an issuer that freezes the vault's own balance halts every outgoing
transfer the protocol makes.

#### 12.8.5 Liquidations keep up, so side totals price a share

LP shares are valued from side aggregates (§2.3), which equal a
position-by-position valuation as long as no position has lost more than its
own collateral. That holds while liquidation keeps up: a position is
liquidatable at its maintenance requirement, any account may liquidate it,
and the reward is paid first. If the price crosses the whole maintenance
buffer before anyone does, the share price is too high by that position's
shortfall until it is liquidated, and an LP withdrawal settled in that window
is overpaid at the expense of the LPs who stay. §2.3.2 gives this case and
the two smaller ones, and §2.3.3 the rules that avoid it and why they are
worse.

#### 12.8.6 What is genuinely guaranteed

For contrast, these hold regardless of keeper behaviour, oracle availability,
or market conditions, because they are properties of the arithmetic:

- cash ownership conservation (§9.1) — labels divide physical cash, never
  create it;
- fee distribution conservation (§9.2) — only collected amounts are
  distributed, and the split sums exactly;
- index monotonicity (§9.5) — no cumulative index decreases, and a negative
  pending amount reverts rather than being clamped;
- no retroactive repricing (§9.6) — elapsed time is always charged at the rate
  that was in force;
- exposure aggregate correctness (§9.7) — every aggregate, the fee snapshot
  sums included, equals the sum of its records after each transition;
- single settlement (§9.14) — one action reaches a terminal state once and
  pays one reward; and
- atomic reversion (§9.16) — an unexpected failure changes nothing.

A reader deciding how much to rely on a given behaviour should check which of
these two lists it belongs to.
