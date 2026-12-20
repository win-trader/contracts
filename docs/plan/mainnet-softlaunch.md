# Mainnet soft launch

A first mainnet deployment with real USDC at toy size, before the audit is
complete: $1 minimum collateral, 3x leverage, bets of at most $5 of
collateral ($15 of size), $150 of open interest per side per market, and
$500–$1,000 of LP capital seeded by the operator. Its purpose is to run every path (commit, settle, TP/SL, liquidation, LP queue,
feed outage) against mainnet fees and latency before the limits go up.

Parameters: [`deployments/mainnet-softlaunch.env`](../../deployments/mainnet-softlaunch.env).

## Before

1. The reviewed commit is tagged, and `make repro` hashes are recorded in
   `docs/audit/README.md`.
2. Testnet ran the same commit end to end: the cex-feed with both publishers,
   the ported indexer and keeper, and the app. Every keeper path executed at
   least once (market and limit open, decrease, close, TP, SL, liquidation,
   expiry, LP deposit and withdrawal).
3. Measured on testnet: XLM fee per publisher round and per keeper call. Set
   `KEEPER_REWARD` above the keeper's fee and `ORACLE_PUSH_ON_STALE_SEC` for an
   affordable publisher budget (two publishers × 86,400 / heartbeat
   transactions a day).

### Testnet run, 2026-12-09

Tag `v0.4.1`, deployed fresh with the parameters in
`mainnet-softlaunch.env` (LP delay shortened to 300 s), both publishers, the
indexer and the keeper. Executed at least once: LP deposit and withdrawal,
market open, limit open, decrease, close, take-profit, stop-loss,
liquidation, ADL, expired-order cleanup and `update_indices`. Liquidation and
ADL were forced by publishing a ±20% XLM price from both publisher keys.

The app (app PR #214) ran against the same deployment: every read route of
its API answered, the terminal, vault, leaderboard and profile pages showed
the deployment's figures, and an order built by its order form was accepted
on chain and settled by the keeper. That order was signed outside the
browser; a wallet signing in the browser is not yet checked.

Fee charged per call, in XLM:

| Call | XLM |
|---|---|
| `settle_market_open`, `settle_limit_open` | 0.116–0.176 (average 0.134) |
| `resolve_next` | 0.015–0.047 |
| `settle_decrease`, `settle_close`, take-profit, stop-loss, liquidation, ADL | 0.003 |
| `clean_expired_entry` | 0.002 |
| `update_indices` (no reward; one per market with open interest per minute) | 0.0012 |
| Publisher round, per publisher | 0.0009 |

An open costs forty times a close because whoever settles it prepays 46 days
of storage rent for the new position (`SHARED_BUMP`); 98% of the fee is rent.
At XLM = $0.124 the $0.02 reward is 0.161 XLM, so an open roughly breaks even
and every other rewarded call earns about 0.16 XLM. Above roughly $0.15 per
XLM an open costs the keeper more than its reward; an open and its close
together stay profitable up to roughly $0.29.

### Mainnet deployment, 2026-12-20

Deployed from the `v0.4.1` contract source with the parameters in
`mainnet-softlaunch.env`; addresses are in
[`deployments/mainnet.json`](../../deployments/mainnet.json) and ship in
`@win-trader/config` 0.4.2. The code hash of all six contracts on chain
equals the `v0.4.1` hash recorded in `docs/audit/README.md`. The deploy cost
the admin account 335 XLM in fees and rent, against 216 XLM for the same
deploy on testnet; fund the admin with 400 XLM or more.

Deployed with stellar CLI 28.1.0, which no longer accepts
`keys generate --no-fund`; `provision-keys.sh` was changed accordingly.

## Accounts

Ten accounts, each a separate key, all funded with XLM:

| Account | Holds | Hot? |
|---|---|---|
| admin | ADMIN; deploys | Hardware/multisig after deploy |
| upgrader | UPGRADER | Cold |
| pauser | PAUSER (also cancels upgrades) | Warm: the kill switch |
| unpauser | UNPAUSER | Cold |
| oracle | ORACLE (feed proposals) | Cold |
| protocol | PROTOCOL | Cold |
| binance-oracle, kucoin-oracle | cex-feed publishers | Hot, on the publisher host |
| keeper | KEEPER (granted by `deploy.sh`): the only account that settles opens, take-profit, stop-loss and ADL; earns rewards | Hot, on the backend host |
| keeper backup (optional) | KEEPER, granted when `KEEPER_BACKUP_ADDR` is set at deploy. Without it nobody can run ADL or settle opens and triggers while the keeper is down | Hot, on a different host from the keeper |
| LP | the operator's seed USDC | Wallet |

`deploy.sh` refuses a mainnet run if any role equals admin or UPGRADER equals
PAUSER, and refuses a publisher equal to admin.

Generate every key fresh for mainnet. Testnet keys have sat in Coolify, some
of them as build arguments of old images; none of them may hold a mainnet role.

### Multisig for the cold roles

A role is an ordinary Stellar account, and Soroban's `require_auth` on an
account checks its signers against the account's medium threshold. So the
cold roles (admin, upgrader, unpauser, oracle, protocol) become native
multisig accounts with no contract change. The pauser stays a single key: the
kill switch has to work alone, and a pause cannot take funds. The keeper and
the publishers stay single hot keys.

After the deploy, for each cold role (2-of-3 shown; `ROLE` is the account's
address, `role` its key on the deploy machine, `S1`–`S3` the signers'
addresses, e.g. two Ledgers and an offline backup):

```bash
# 1. The role's own key adds the signers and requires a weight of two for
#    everything. It keeps a weight of two itself, so it still works alone.
stellar tx new set-options --source-account role --signer $S1 --signer-weight 1 --network mainnet
stellar tx new set-options --source-account role --signer $S2 --signer-weight 1 --network mainnet
stellar tx new set-options --source-account role --signer $S3 --signer-weight 1 \
  --master-weight 2 --low-threshold 2 --med-threshold 2 --high-threshold 2 --network mainnet

# 2. Two of the signers retire the role's own key. The role's key does not
#    sign this, so it only goes through if the signers really can sign.
stellar tx new set-options --source-account $ROLE --master-weight 0 --build-only --network mainnet > tx.xdr
stellar tx sign --sign-with-ledger --network mainnet < tx.xdr > tx1.xdr    # signer 1
stellar tx sign --sign-with-key s2 --network mainnet < tx1.xdr > tx2.xdr   # signer 2
stellar tx send --network mainnet < tx2.xdr
```

Until step 2 lands the role's own key can undo everything, so a wrong signer
address cannot lock the account. Check the account on Horizon
(`/accounts/ROLE`: three signers of weight 1, thresholds 2, the account's own
key at weight 0), then have the third signer sign something with one of the
other two, and delete the role's key from the deploy machine.

To act as a multisig role, build the transaction, simulate it (which adds the
Soroban resources and fee), let two signers sign the envelope, then submit:

```bash
stellar contract invoke --source-account $ROLE --build-only --network mainnet \
  --id <contract> -- <function> ... \
  | stellar tx simulate --source-account $ROLE --network mainnet > tx.xdr
stellar tx sign --sign-with-ledger --network mainnet < tx.xdr > tx1.xdr   # signer 1
stellar tx sign --sign-with-key s2 --network mainnet < tx1.xdr > tx2.xdr  # signer 2
stellar tx send --network mainnet < tx2.xdr
```

The role is the transaction source, so the envelope signatures authorize the
call. Sign with exactly two: one signature is refused (`TxBadAuth`), and so is
a third (`TxBadAuthExtra`). A built transaction expires with its time bounds;
collect the signatures within a few minutes, or rebuild.

Both sequences were run on testnet with stellar CLI 27.0.0 and throwaway keys:
the setup, the retirement signed by two signers, and a contract call signed
by the third signer and the first.

## Deploy

```bash
cd contracts
set -a; source deployments/mainnet-softlaunch.env; set +a
NETWORK_KEY=mainnet bash scripts/deploy.sh   # builds with `make repro` (Docker); asks you to type MAINNET
```

To deploy through a provider whose URL carries an API key, put
`RPC_URL=https://...` in the git-ignored `.env.mainnet`, next to the keys.
`deploy.sh`, `add-market.sh` and `upgrade.sh` read it from there; `RPC_URL` in
the environment wins, and with neither the public endpoint is used.

The services read the same variable: `RPC_URL` in the environment of the
keeper, the indexer and the publishers replaces the public endpoint from
`@win-trader/config`. The app's browser bundle always uses the public one.

This build is for a fresh deployment only. Stored layouts changed (market
sides gained the fee snapshot sums) and no migration ships with it, so an
existing deployment, testnet included, is redeployed and not upgraded.

Run `scripts/deploy.sh` directly: `make deploy-mainnet` first runs the host
`make optimize`, which requires stellar CLI 27.0.0. The script verifies the
WASM hashes, wiring, roles, and a price per market, then writes
`packages/config/addresses.json` and `deployments/mainnet.json`.

Then, in order:

1. Start the publishers (`oracles`, `NETWORK=mainnet`) and wait until
   `cex-feed.lastprice` returns a price for every market.
2. Publish `@win-trader/config` with the mainnet addresses; roll it into
   `offchain`, `oracles`, and `app`.
3. Start the indexer and keeper (`offchain`, `NETWORK=mainnet`).
4. Deposit the LP seed ($500–$1,000) through the request router and let the
   keeper resolve it.
5. Deploy the app with a warning on every page that takes funds (trading and
   LP deposits): the contracts are not audited, and deposits are at the
   user's own risk. Nothing on-chain limits LP deposits.
6. The app's order form caps a bet at $5 of collateral. The contracts have no
   per-position limit: a direct caller can open up to the side's remaining
   open interest. An order that does not fit under the cap is refused when
   it is submitted.
   The app's withdrawal form must check the LP holds the resolve reward
   (`KEEPER_REWARD`, $0.02 here) in USDC: a withdrawal prepays it.
7. Open, close, and liquidate a $1 position yourself before telling anyone.

## Watch

- Publisher lag: either publisher silent for 30 s stops all settlement
  (K-1, D-2). Alert on it.
- Keeper: failed submissions, `ResourceLimitExceeded`, XLM balance.
- Indexer lag vs. the RPC's latest ledger.
- `BadDebt`, `PayoutDeferred`, and `RiskStateChanged` events.
- Vault cash vs. claims (`accounting_snapshot`).

## Kill switch

PAUSER calls `pause` on the PositionManager (and the vault for LP flows). A
pause stops the protocol taking on risk and never stops anyone shedding it
(spec §12.2): pending opens fail with a refund, while closes, decreases, TP/SL
and liquidations keep working. A compromised publisher: `cex-feed.remove_publisher` (ORACLE or
ADMIN) stops pricing immediately; replace it through `propose_sources`
(one-day timelock).

## Raising limits

`governor.propose_market_config` with higher `max_*_size_open_interest` or
lower `initial_margin_bps` waits `config_timelock_seconds` (one day here), then
anyone applies it. Lowering caps or raising `initial_margin_bps` applies
immediately, and only when nothing else in the market config changes. Every
other change, a higher maintenance margin included, waits the timelock.

Do not raise any limit before both of these are done:

- The audit of the deployed commit is complete and its findings are resolved.
  The deployed commit differs from the one the auditor first read: the
  closing fee is a share of profit only, the minimum borrow charge is gone,
  funding follows live skew, settlement needs the KEEPER role, LP shares are
  priced on one marked value that counts trader losses and accrued fees, and
  withdrawals prepay their reward.
- The price feed has a defence against both sources moving together (K-1): a
  third-party provider, more publishers, or a bound on the move between
  consecutive prices. The two publishers also run on separate hosts by then.
