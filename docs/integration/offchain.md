# Off-chain integration surface

What the `offchain` indexer and keeper must target, for the contracts at the
commit that last updated this file. Regenerate the event table from the
source after any change to an event.

## Status of `offchain`

Ported on `offchain` branch `feat/contract-rewrite-port` (@win-trader/data
0.19.0, migration 0030): the indexer handles every event below, and the keeper
simulates each candidate call (liquidations first) and submits only what the
contract would execute, with an instruction leeway capped at the network
limit. The `app` port is on its own `feat/contract-rewrite-port` branch. Both
need `@win-trader/config` 0.4.0 and `@win-trader/bindings` 0.3.0 from npm.

**The soft-launch change set.** `offchain` is ported on branch
`feat/softlaunch-port` (@win-trader/data 0.20.0, migration 0031) and needs
`@win-trader/bindings` 0.4.0 and `@win-trader/protocol-math` 0.2.0, none of
them published yet. `app` is not ported.

- Keeper: its account needs the `KEEPER` role; nothing else changes in what
  it calls. A second account can hold the role as a backup
  (`KEEPER_BACKUP_ADDR` at deploy). Not done: an alert on a decrease or close
  unsettled after 300 s.
- Indexer (done): `mktchk`, `posclose` and `posdec` payloads; `GlobalConfig`
  without `min_borrow_fee_seconds` and `funding_half_life_seconds`;
  `MarketConfig` without `close_size_fee_bps` and `instant_weight_bps`;
  `markets` carries `long_pays_index` and `short_pays_index`; `trades` has one
  `funding_paid`. `vault_state.vault_nav` is now the one figure that prices
  deposits and withdrawals (spec §2.3). Migration 0031 drops the
  old columns, so an app built on @win-trader/data 0.19 fails against it.
- App (not done): funding shown to a trader is `fundingRate`/`fundingPerDay`
  from `@win-trader/protocol-math` (the larger side pays, the smaller earns
  the same rate); the closing fee is `close_pnl_fee_bps` of profit and nothing
  on a loss; a withdrawal needs the resolve reward in USDC; a new
  `cancel_mutation(position_id)` for an exit unsettled after 300 s; order
  creation can now revert with `ExposureCapExceeded` (34); the share price for
  deposits and withdrawals alike is `vault_nav / share supply` from the
  contract, which counts trader losses and accrued fees, so the app must not
  derive its own. The polled `accounting_snapshot` uses stored indices and
  trails the settlement figure by the fees accrued since each market's last
  checkpoint; `vault_nav` on `DepositSettled` and `WithdrawalSettled` is the
  settlement figure. A deposit, like a withdrawal, now resolves as `Failed`
  (refunded, less the resolve reward) while any side is in `ADL` or
  `HardCap`.

## Contracts and registry keys

`deployments/<network>.json` / `@win-trader/config` (0.4.0):

| Key | Contract |
|---|---|
| `configManager` | ConfigManager: roles, admin transfer, upgrade timelock |
| `governor` | MarketGovernor: config proposals and timelocks |
| `positionManager` | PositionManager: positions, actions, live config, events for trading |
| `vault` | Vault: cash and `sLP` |
| `requestRouter` | RequestRouter: LP deposit and withdrawal queue |
| `oracleRouter` | The price feed: `cex-feed` off local (SEP-40 `lastprice(Asset)`, `decimals()`; read as `Asset::Other(market)`). The Binance and KuCoin publishers call `set_prices(publisher, observed_at, [{symbol, price}])` (every symbol in one transaction; stamped `min(observed_at, ledger time)`) on it; `source_price(publisher, symbol)` shows each one's last push |
| `mockToken`, `oracle` | Local and testnet only |

Index events from all of `configManager`, `governor`, `positionManager`,
`vault`, `requestRouter`, and `oracleRouter` (the cex-feed). Decode them with the specs in
`@win-trader/bindings` 0.4.0 (`config-manager`, `market-governor`,
`position-manager`, `vault`, `request-router`, `cex-feed`); every event's schema is also
in the deployed contract's ABI.

## Keeper entry points

The caller signs as `keeper` and receives the reward. Rows marked **KEEPER**
need the `KEEPER` role in the ConfigManager (`deploy.sh` grants it to the
`keeper` identity); the rest are open to anyone.

| Work | Call | Notes |
|---|---|---|
| Market open | `PM.settle_market_open(keeper, action_id)` | **KEEPER.** `NotReady` until the execution delay passes and a price newer than the commit exists |
| Limit open | `PM.settle_limit_open(keeper, action_id)` | **KEEPER.** `Pending` until the trigger crosses |
| Expired entry | `PM.clean_expired_entry(keeper, action_id)` | Pays the expiry reward |
| Decrease / close | `PM.settle_decrease` / `PM.settle_close(keeper, action_id)` | **KEEPER** until `execute_after + 300 s`, then anyone; from then the owner may also `PM.cancel_mutation(position_id)` (emits `actcancel`, refund 0). `RequiresLiquidation` means liquidate first; the action survives |
| Take-profit / stop-loss | `PM.execute_take_profit` / `PM.execute_stop_loss(keeper, position_id)` | **KEEPER.** `Pending` outside the bound |
| Liquidation | `PM.liquidate_position(keeper, position_id)` | Reverts `PositionHealthy` if not liquidatable |
| ADL | `PM.execute_adl(keeper, position_id)` | **KEEPER.** Only on an `Adl`/`HardCap` side, profitable positions only |
| Index checkpoint | `PM.update_indices(caller, market)` | No reward |
| LP queue | `RR.resolve_next(executor)` | Pays the reward fixed when the request was made (`LpRequest.reward`), on success and on failure. A withdrawal prepays it: `request_withdrawal` pulls `lp_resolve_reward()` of the asset from the owner along with the shares, so the app must check the owner holds it |
| Stuck LP head | `RR.skip_head(caller)` (PAUSER) | Refunds the head in full once it has been resolvable for a day; for a head `resolve_next` cannot settle |
| Due config proposals | `governor.apply_global_config` / `apply_market_config` / `apply_price_feed` | Permissionless once due; lapse one timelock later |
| Due publisher-set change | `feed.apply_sources(caller)` | Permissionless once due; lapses one timelock later |
| Storage TTL | Network `ExtendFootprintTTL` operation | No contract entry point |

**Submit with an instruction leeway.** `resolve_next` passed simulation but
failed at submission with `ResourceLimitExceeded` on a local network, and
succeeded with `--instruction-leeway 1000000`. On testnet, every settlement, liquidation, and LP resolution went through with a 2M leeway. Accrual covers more elapsed
time by the time the transaction lands than when it was simulated. Add a
leeway to every settlement, liquidation, and LP resolution, or the LP queue
head can fail repeatedly (THREAT_MODEL D-1).

## Events

| Contract | Topic | Event | Data format | Extra topics | Data fields |
|---|---|---|---|---|---|
| cex-feed | `srcprop` | `SourcesProposed` | vec |  | header, publishers, config, effective_at |
| cex-feed | `srcset` | `SourcesChanged` | vec |  | header, publishers, config |
| cex-feed | `srccancel` | `SourcesProposalCancelled` | vec |  | header |
| config-manager | `role` | `RoleChange` | vec |  | role, account, is_grant |
| config-manager | `upgtl` | `UpgradeTimelockUpdate` | vec |  | timelock_seconds |
| config-manager | `adminprop` | `AdminProposed` | vec |  | proposer, new_admin |
| config-manager | `admincxl` | `AdminProposalCancelled` | vec |  | canceller |
| market-governor | `cfgprop` | `ConfigurationProposed` | vec |  | header, market, effective_at |
| market-governor | `feedprop` | `PriceFeedProposed` | vec |  | header, price_feed, effective_at |
| market-governor | `cfgcancel` | `ProposalCancelled` | vec |  | header, market, price_feed |
| position-manager | `actcancel` | `ActionCancelled` | map | action_id | header, owner, refund |
| position-manager | `actcommit` | `ActionCommitted` | map | action_id | header, owner, kind, created_at, execute_after, commit_observed_at, escrowed_collateral, expires_at |
| position-manager | `actexpire` | `ActionExpired` | map | action_id | header, owner, keeper, reward, refund |
| position-manager | `actfail` | `ActionFailed` | map | action_id | header, owner, kind, reason, keeper, reward, refund |
| position-manager | `actsettle` | `ActionSettled` | map | action_id | header, owner, kind, position_id, fill_price, fill_observed_at, keeper_reward |
| position-manager | `actsuper` | `ActionSuperseded` | map | action_id | header, position_id, owner, refund |
| position-manager | `baddebt` | `BadDebt` | vec |  | header, position_id, amount |
| position-manager | `borrowchk` | `BorrowCheckpoint` | vec |  | header, elapsed, index_delta, rate_applied, index_after |
| position-manager | `colladd` | `CollateralAdded` | map | position_id | header, owner, amount, stored_collateral |
| position-manager | `fundchk` | `FundingCheckpoint` | map | market | header, payer_side, index_delta, receiver_owed, elapsed |
| position-manager | `cfgglobal` | `GlobalConfigUpdated` | map |  | header, config |
| position-manager | `mktchk` | `MarketCheckpoint` | map | market | header, long_pays_index, short_pays_index, current_payer_side, current_payer_rate, borrow_index, current_borrow_rate, timestamp |
| position-manager | `cfgmarket` | `MarketConfigUpdated` | map | market | header, config |
| position-manager | `mktstatus` | `MarketStatusChanged` | vec |  | header, disabled |
| position-manager | `pause` | `PauseChanged` | vec |  | header, paused |
| position-manager | `paydefer` | `PayoutDeferred` | vec |  | header, owner, amount |
| position-manager | `payclaim` | `PayoutClaimed` | vec |  | header, owner, amount |
| position-manager | `posclose` | `PositionClosed` | map | position_id | header, owner, reason, size, price, raw_pnl, payable_pnl, collateral_payout, bad_debt, unpaid_profit, closing_fee, keeper_reward, keeper_from_lp_backstop, keeper_unpaid, effective_collateral, liquidation_threshold, payout_factor, funding_paid, borrow_paid, funding_received, loss_collected |
| position-manager | `posdec` | `PositionDecreased` | map | position_id | header, owner, size_removed, price, raw_pnl, payable_pnl, stored_collateral, closing_fee, keeper_reward, funding_paid, borrow_paid, funding_received, loss_collected |
| position-manager | `posopen` | `PositionOpened` | map | position_id | header, owner, is_long, size, base_exposure, stored_collateral, price, take_profit, stop_loss |
| position-manager | `feedset` | `PriceFeedChanged` | vec |  | header, price_feed |
| position-manager | `protclaim` | `ProtocolClaimed` | vec |  | header, recipient, amount |
| position-manager | `recap` | `Recapitalized` | vec |  | header, contributor, amount |
| position-manager | `revsplit` | `RevenueSplit` | vec |  | header, position_id, source, collected, lp_share, protocol_share |
| position-manager | `riskstate` | `RiskStateChanged` | vec |  | header, is_long, previous_state, next_state, pnl_factor_bps |
| position-manager | `tpsl` | `TpSlUpdated` | map | position_id | header, owner, take_profit, stop_loss |
| request-router | `lpreq` | `LpRequestCreated` | vec |  | request_id, owner, kind, amount, reward, execute_after |
| request-router | `lpres` | `LpRequestResolved` | vec |  | request_id, owner, kind, status, settled_amount, reward |
| request-router | `lpdefer` | `LpPayoutDeferred` | vec |  | owner, amount |
| request-router | `lpskip` | `LpRequestSkipped` | vec |  | request_id, caller |
| request-router | `lpclaim` | `LpPayoutClaimed` | vec |  | owner, amount |
| shared | `upgprp` | `UpgradeProposed` | vec |  | wasm_hash, eta |
| shared | `wired` | `Wired` | vec |  | target, address, caller |
| shared | `migrated` | `Migrated` | vec |  | version, operator |
| shared | `upgcan` | `UpgradeCancelled` | vec |  | caller |
| vault | `lpdep` | `DepositSettled` | map |  | owner, assets, shares, share_supply, vault_nav |
| vault | `lpwd` | `WithdrawalSettled` | map |  | owner, shares, assets, share_supply, vault_nav |
| vault | `cfglp` | `LpConfigUpdated` | map |  | config |
| vault | `pause` | `PauseChanged` | vec |  | paused |

`UpgradeProposed`, `UpgradeCancelled`, and `Migrated` (`shared`) are emitted by
every upgradeable contract; `Wired` by the PositionManager (`set_vault`) and the
vault (`set_request_router`). Most PositionManager events carry an `EventHeader`
(`event_version`, `ledger_timestamp`, `market`, `actor`) as their first field;
`market` is `"vault"` for protocol-wide events.
