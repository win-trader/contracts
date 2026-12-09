import { Buffer } from "buffer";
import { Address } from "@stellar/stellar-sdk";
import {
  AssembledTransaction,
  Client as ContractClient,
  ClientOptions as ContractClientOptions,
  MethodOptions,
  Result,
  Spec as ContractSpec,
} from "@stellar/stellar-sdk/contract";
import type {
  u32,
  i32,
  u64,
  i64,
  u128,
  i128,
  u256,
  i256,
  Option,
  Timepoint,
  Duration,
} from "@stellar/stellar-sdk/contract";
export * from "@stellar/stellar-sdk";
export * as contract from "@stellar/stellar-sdk/contract";
export * as rpc from "@stellar/stellar-sdk/rpc";

if (typeof window !== "undefined") {
  //@ts-ignore Buffer exists
  window.Buffer = window.Buffer || Buffer;
}




export const CexFeedError = {
  600: {message:"Unauthorized"},
  601: {message:"NotPublisher"},
  610: {message:"InvalidConfig"},
  611: {message:"InvalidPrice"},
  620: {message:"NoPendingSources"},
  621: {message:"SourcesTimelockNotElapsed"},
  622: {message:"SourcesProposalExpired"}
}




export type Key = {tag: "ConfigManager", values: void} | {tag: "TimelockSeconds", values: void} | {tag: "Publishers", values: void} | {tag: "Config", values: void} | {tag: "PendingSources", values: void} | {tag: "Price", values: readonly [string, string]};


export interface FeedConfig {
  /**
 * Largest one-sided distance of any fresh source from the median.
 */
max_deviation_bps: u32;
  /**
 * A source older than this is ignored.
 */
max_source_age_seconds: u64;
  /**
 * Fewer fresh sources than this and `lastprice` returns `None`.
 */
min_sources: u32;
}


export interface SourcePrice {
  price: i128;
  symbol: string;
}


export interface PendingSources {
  config: FeedConfig;
  effective_at: u64;
  publishers: Array<string>;
}

/**
 * SEP-40 asset identifier. Markets are quoted as `Other(market symbol)`.
 */
export type Asset = {tag: "Stellar", values: readonly [string]} | {tag: "Other", values: readonly [string]};


export interface PriceData {
  price: i128;
  timestamp: u64;
}


export interface StampedPrice {
  observed_at: u64;
  price: i128;
}


export interface Market {
  config: MarketConfig;
  current_payer_rate: i128;
  current_payer_side: PayerSide;
  last_funding_checkpoint: u64;
  long: MarketSide;
  /**
 * Cumulative funding per unit of size paid by longs and earned by shorts.
 */
long_pays_index: i128;
  pending_receiver_funding: i128;
  short: MarketSide;
  /**
 * Cumulative funding per unit of size paid by shorts and earned by longs.
 */
short_pays_index: i128;
}

export type Trigger = {tag: "None", values: void} | {tag: "Attached", values: readonly [TriggerInstruction]};


export interface LpConfig {
  lp_request_delay_seconds: u64;
  max_withdraw_utilization_bps: u32;
  min_deposit_nav_factor_bps: u32;
}


export interface Position {
  base_exposure: i128;
  borrow_index_snapshot: i128;
  funding_earned_snapshot: i128;
  funding_paid_snapshot: i128;
  id: u64;
  is_long: boolean;
  market: string;
  opened_at: u64;
  owner: string;
  pending_mutation_action_id: Option<u64>;
  risk_units: i128;
  size: i128;
  stop_loss: Trigger;
  stored_collateral: i128;
  take_profit: Trigger;
}


export interface LpRequest {
  amount: i128;
  execute_after: u64;
  id: u64;
  kind: LpRequestKind;
  owner: string;
  request_time: u64;
  /**
 * The resolve reward fixed when the request was made.
 */
reward: i128;
  status: LpRequestStatus;
}

export type PayerSide = {tag: "None", values: void} | {tag: "Long", values: void} | {tag: "Short", values: void};

export type RiskState = {tag: "Normal", values: void} | {tag: "Warning", values: void} | {tag: "Adl", values: void} | {tag: "HardCap", values: void};

export type ActionKind = {tag: "MarketOpen", values: void} | {tag: "LimitOpen", values: void} | {tag: "Decrease", values: void} | {tag: "Close", values: void};


export interface MarketSide {
  base_exposure: i128;
  /**
 * Sum over the side's positions of `risk_units * borrow_index_snapshot`.
 */
borrow_snapshot_sum: i128;
  /**
 * Sum over the side's positions of `size * funding_paid_snapshot`.
 * `size_open_interest * pays_index` less this is the funding the side
 * has accrued and not yet paid (spec §4.4).
 */
funding_snapshot_sum: i128;
  hard_cap_payout_factor: i128;
  hard_cap_reference_pnl: i128;
  risk_state: RiskState;
  risk_units: i128;
  size_open_interest: i128;
  stored_collateral_total: i128;
}


export interface OpenPayload {
  acceptable_price: i128;
  expires_at: u64;
  is_long: boolean;
  size: i128;
  stop_loss: i128;
  submitted_collateral: i128;
  take_profit: i128;
}


export interface ClosePayload {
  acceptable_price: i128;
  position_id: u64;
}


export interface GlobalConfig {
  base_borrow_rate_bps_day: i128;
  borrow_lp_revenue_share_bps: u32;
  config_timelock_seconds: u64;
  fee_lp_revenue_share_bps: u32;
  global_hard_cap_limit_bps: u32;
  hard_cap_relatch_band_bps: u32;
  keeper_rewards: KeeperRewards;
  max_active_markets: u32;
  max_market_order_lifetime: u64;
  max_order_lifetime_seconds: u64;
  max_price_age_seconds: u64;
  max_variable_borrow_bps_day: i128;
  min_collateral: i128;
  min_position_lifetime: u64;
  risk_capacity_limit_bps: u32;
}


export interface MarketConfig {
  adl_pnl_factor_bps: u32;
  close_pnl_fee_bps: u32;
  hard_cap_pnl_factor_bps: u32;
  initial_margin_bps: u32;
  maintenance_margin_bps: u32;
  market_risk_factor_bps: u32;
  max_funding_rate_bps_day: i128;
  max_long_base_exposure: i128;
  max_long_size_open_interest: i128;
  max_short_base_exposure: i128;
  max_short_size_open_interest: i128;
  open_fee_bps: u32;
  order_execution_delay_seconds: u64;
  recovery_pnl_factor_bps: u32;
  warning_pnl_factor_bps: u32;
}

export type ActionOutcome = {tag: "Executed", values: void} | {tag: "Failed", values: void} | {tag: "Cancelled", values: void} | {tag: "Expired", values: void} | {tag: "Superseded", values: void} | {tag: "NotReady", values: void} | {tag: "Pending", values: void} | {tag: "RequiresLiquidation", values: void};

export type ActionPayload = {tag: "MarketOpen", values: readonly [OpenPayload]} | {tag: "LimitOpen", values: readonly [OpenPayload, TriggerCondition]} | {tag: "Decrease", values: readonly [DecreasePayload]} | {tag: "Close", values: readonly [ClosePayload]};

export type FailureReason = {tag: "PriceBoundExceeded", values: void} | {tag: "CapacityExceeded", values: void} | {tag: "ExposureCapExceeded", values: void} | {tag: "SideRestricted", values: void} | {tag: "InsufficientCollateral", values: void} | {tag: "UnpayableProfit", values: void} | {tag: "PositionGone", values: void} | {tag: "MarketPaused", values: void} | {tag: "SizeTooSmall", values: void};


export interface KeeperRewards {
  adl: i128;
  close: i128;
  decrease: i128;
  expiry: i128;
  limit_order: i128;
  liquidation: i128;
  lp_resolve: i128;
  open: i128;
  sl: i128;
  tp: i128;
}

export type LpRequestKind = {tag: "Deposit", values: void} | {tag: "Withdrawal", values: void};


export interface MigrationData {
  version: u32;
}


export interface PendingAction {
  action_id: u64;
  commit_observed_at: u64;
  created_at: u64;
  escrowed_collateral: i128;
  execute_after: u64;
  kind: ActionKind;
  market_id: string;
  owner: string;
  payload: ActionPayload;
}


export interface PendingUpgrade {
  eta: u64;
  wasm_hash: Buffer;
}


export interface DecreasePayload {
  acceptable_price: i128;
  position_id: u64;
  size_removed: i128;
}

export type LpRequestStatus = {tag: "Pending", values: void} | {tag: "Settled", values: void} | {tag: "Failed", values: void};


export interface PendingFeesView {
  borrow: i128;
  funding_paid: i128;
  funding_received: i128;
}


export interface PendingPriceFeed {
  effective_at: u64;
  price_feed: string;
}


export interface SettlementResult {
  amount: i128;
  reward: i128;
  status: SettlementStatus;
}

export type SettlementStatus = {tag: "Settled", values: void} | {tag: "Failed", values: void} | {tag: "NotReady", values: void};


export interface TriggerCondition {
  trigger_above: boolean;
  trigger_price: i128;
}


export interface AccountingSnapshot {
  cash_lp_equity: i128;
  cash_shortfall: i128;
  deleveraging_side_count: u32;
  free_lp_capital: i128;
  min_equity_clear_of_adl: i128;
  non_lp_claims: i128;
  open_position_count: u64;
  physical_cash: i128;
  required_risk_backing: i128;
  restricted_side_count: u32;
  total_risk_units: i128;
  /**
 * What all LP shares are worth: cash LP equity plus what every open
 * position would hand over, less what it would be paid, if it settled
 * now. Prices deposits and withdrawals alike (spec §2.3).
 */
vault_nav: i128;
}


export interface TriggerInstruction {
  acceptable_price: i128;
  commit_observed_at: u64;
  committed_at: u64;
  execute_after: u64;
  trigger_price: i128;
}


export interface PendingGlobalConfig {
  config: GlobalConfig;
  effective_at: u64;
}


export interface PendingMarketConfig {
  config: MarketConfig;
  effective_at: u64;
}




export interface EventHeader {
  actor: string;
  event_version: u32;
  ledger_timestamp: u64;
  market: string;
}



export const UpgradeableError = {
  /**
   * When migration is attempted but not allowed due to upgrade state.
   */
  1100: {message:"MigrationNotAllowed"}
}



export const MerkleDistributorError = {
  /**
   * The merkle root is not set.
   */
  1300: {message:"RootNotSet"},
  /**
   * The provided index was already claimed.
   */
  1301: {message:"IndexAlreadyClaimed"},
  /**
   * The proof is invalid.
   */
  1302: {message:"InvalidProof"}
}

/**
 * Rounding direction for division operations
 */
export type Rounding = {tag: "Floor", values: void} | {tag: "Ceil", values: void} | {tag: "Truncate", values: void};

export const SorobanFixedPointError = {
  /**
   * Arithmetic overflow occurred
   */
  1500: {message:"Overflow"},
  /**
   * Division by zero
   */
  1501: {message:"DivisionByZero"}
}



export const PausableError = {
  /**
   * The operation failed because the contract is paused.
   */
  1000: {message:"EnforcedPause"},
  /**
   * The operation failed because the contract is not paused.
   */
  1001: {message:"ExpectedPause"}
}

/**
 * Storage keys for the data associated with `MerkleDistributor`
 */
export type MerkleDistributorStorageKey = {tag: "Root", values: void} | {tag: "Claimed", values: readonly [u32]};

export const CryptoError = {
  /**
   * The merkle proof length is out of bounds.
   */
  1400: {message:"MerkleProofOutOfBounds"},
  /**
   * The index of the leaf is out of bounds.
   */
  1401: {message:"MerkleIndexOutOfBounds"},
  /**
   * No data in hasher state.
   */
  1402: {message:"HasherEmptyState"}
}

/**
 * Storage key for the pausable state
 */
export type PausableStorageKey = {tag: "Paused", values: void};

export interface Client {
  /**
   * Construct and simulate a config transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  config: (options?: MethodOptions) => Promise<AssembledTransaction<FeedConfig>>

  /**
   * Construct and simulate a decimals transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * SEP-40: prices carry `PRICE_DECIMALS` places.
   */
  decimals: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a lastprice transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * SEP-40: the median of the fresh sources for `Other(symbol)`, stamped
   * with the oldest of them. `None` below `min_sources` fresh sources or
   * past `max_deviation_bps`.
   */
  lastprice: ({asset}: {asset: Asset}, options?: MethodOptions) => Promise<AssembledTransaction<Option<PriceData>>>

  /**
   * Construct and simulate a publishers transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  publishers: (options?: MethodOptions) => Promise<AssembledTransaction<Array<string>>>

  /**
   * Construct and simulate a set_prices transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Record `publisher`'s prices, observed on its exchange at `observed_at`.
   * The stamp is `min(observed_at, ledger time)`: a price that lands late
   * keeps its older observation time, so it can never pass as observed
   * after a commit it predates. One call carries every symbol.
   */
  set_prices: ({publisher, observed_at, prices}: {publisher: string, observed_at: u64, prices: Array<SourcePrice>}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a source_price transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * One publisher's last price for `symbol`, fresh or not.
   */
  source_price: ({publisher, symbol}: {publisher: string, symbol: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<PriceData>>>

  /**
   * Construct and simulate a apply_sources transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Permissionless once due; lapses one timelock after that.
   */
  apply_sources: ({caller}: {caller: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a cancel_sources transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  cancel_sources: ({caller}: {caller: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a pending_sources transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  pending_sources: (options?: MethodOptions) => Promise<AssembledTransaction<Option<PendingSources>>>

  /**
   * Construct and simulate a propose_sources transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Replace the publisher set and config after `timelock_seconds`; a new
   * proposal overwrites the pending one.
   */
  propose_sources: ({caller, publishers, config}: {caller: string, publishers: Array<string>, config: FeedConfig}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a remove_publisher transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Drop a compromised publisher now. Never adds a publisher; with fewer
   * publishers than `min_sources`, `lastprice` returns `None` and the
   * protocol stops settling until a new set is applied. A pending proposal
   * that includes the removed publisher is cancelled with it.
   */
  remove_publisher: ({caller, publisher}: {caller: string, publisher: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a timelock_seconds transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  timelock_seconds: (options?: MethodOptions) => Promise<AssembledTransaction<u64>>

}
export class Client extends ContractClient {
  static async deploy<T = Client>(
        /** Constructor/Initialization Args for the contract's `__constructor` method */
        {config_manager, timelock_seconds, publishers, config}: {config_manager: string, timelock_seconds: u64, publishers: Array<string>, config: FeedConfig},
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options: MethodOptions &
      Omit<ContractClientOptions, "contractId"> & {
        /** The hash of the Wasm blob, which must already be installed on-chain. */
        wasmHash: Buffer | string;
        /** Salt used to generate the contract's ID. Passed through to {@link Operation.createCustomContract}. Default: random. */
        salt?: Buffer | Uint8Array;
        /** The format used to decode `wasmHash`, if it's provided as a string. */
        format?: "hex" | "base64";
      }
  ): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy({config_manager, timelock_seconds, publishers, config}, options)
  }
  constructor(public readonly options: ContractClientOptions) {
    super(
      new ContractSpec([ "AAAABAAAAAAAAAAAAAAADENleEZlZWRFcnJvcgAAAAcAAAAAAAAADFVuYXV0aG9yaXplZAAAAlgAAAAAAAAADE5vdFB1Ymxpc2hlcgAAAlkAAAAAAAAADUludmFsaWRDb25maWcAAAAAAAJiAAAAAAAAAAxJbnZhbGlkUHJpY2UAAAJjAAAAAAAAABBOb1BlbmRpbmdTb3VyY2VzAAACbAAAAAAAAAAZU291cmNlc1RpbWVsb2NrTm90RWxhcHNlZAAAAAAAAm0AAAAAAAAAFlNvdXJjZXNQcm9wb3NhbEV4cGlyZWQAAAAAAm4=",
        "AAAABQAAAAAAAAAAAAAADlNvdXJjZXNDaGFuZ2VkAAAAAAABAAAABnNyY3NldAAAAAAAAwAAAAAAAAAGaGVhZGVyAAAAAAfQAAAAC0V2ZW50SGVhZGVyAAAAAAAAAAAAAAAACnB1Ymxpc2hlcnMAAAAAA+oAAAATAAAAAAAAAAAAAAAGY29uZmlnAAAAAAfQAAAACkZlZWRDb25maWcAAAAAAAAAAAAB",
        "AAAABQAAAAAAAAAAAAAAD1NvdXJjZXNQcm9wb3NlZAAAAAABAAAAB3NyY3Byb3AAAAAABAAAAAAAAAAGaGVhZGVyAAAAAAfQAAAAC0V2ZW50SGVhZGVyAAAAAAAAAAAAAAAACnB1Ymxpc2hlcnMAAAAAA+oAAAATAAAAAAAAAAAAAAAGY29uZmlnAAAAAAfQAAAACkZlZWRDb25maWcAAAAAAAAAAAAAAAAADGVmZmVjdGl2ZV9hdAAAAAYAAAAAAAAAAQ==",
        "AAAABQAAAAAAAAAAAAAAGFNvdXJjZXNQcm9wb3NhbENhbmNlbGxlZAAAAAEAAAAJc3JjY2FuY2VsAAAAAAAAAQAAAAAAAAAGaGVhZGVyAAAAAAfQAAAAC0V2ZW50SGVhZGVyAAAAAAAAAAAB",
        "AAAAAgAAAAAAAAAAAAAAA0tleQAAAAAGAAAAAAAAAAAAAAANQ29uZmlnTWFuYWdlcgAAAAAAAAAAAAAAAAAAD1RpbWVsb2NrU2Vjb25kcwAAAAAAAAAAAAAAAApQdWJsaXNoZXJzAAAAAAAAAAAAAAAAAAZDb25maWcAAAAAAAAAAAAAAAAADlBlbmRpbmdTb3VyY2VzAAAAAAABAAAAAAAAAAVQcmljZQAAAAAAAAIAAAATAAAAEQ==",
        "AAAAAQAAAAAAAAAAAAAACkZlZWRDb25maWcAAAAAAAMAAAA/TGFyZ2VzdCBvbmUtc2lkZWQgZGlzdGFuY2Ugb2YgYW55IGZyZXNoIHNvdXJjZSBmcm9tIHRoZSBtZWRpYW4uAAAAABFtYXhfZGV2aWF0aW9uX2JwcwAAAAAAAAQAAAAkQSBzb3VyY2Ugb2xkZXIgdGhhbiB0aGlzIGlzIGlnbm9yZWQuAAAAFm1heF9zb3VyY2VfYWdlX3NlY29uZHMAAAAAAAYAAAA9RmV3ZXIgZnJlc2ggc291cmNlcyB0aGFuIHRoaXMgYW5kIGBsYXN0cHJpY2VgIHJldHVybnMgYE5vbmVgLgAAAAAAAAttaW5fc291cmNlcwAAAAAE",
        "AAAAAQAAAAAAAAAAAAAAC1NvdXJjZVByaWNlAAAAAAIAAAAAAAAABXByaWNlAAAAAAAACwAAAAAAAAAGc3ltYm9sAAAAAAAR",
        "AAAAAQAAAAAAAAAAAAAADlBlbmRpbmdTb3VyY2VzAAAAAAADAAAAAAAAAAZjb25maWcAAAAAB9AAAAAKRmVlZENvbmZpZwAAAAAAAAAAAAxlZmZlY3RpdmVfYXQAAAAGAAAAAAAAAApwdWJsaXNoZXJzAAAAAAPqAAAAEw==",
        "AAAAAAAAAAAAAAAGY29uZmlnAAAAAAAAAAAAAQAAB9AAAAAKRmVlZENvbmZpZwAA",
        "AAAAAAAAAC1TRVAtNDA6IHByaWNlcyBjYXJyeSBgUFJJQ0VfREVDSU1BTFNgIHBsYWNlcy4AAAAAAAAIZGVjaW1hbHMAAAAAAAAAAQAAAAQ=",
        "AAAAAAAAAKNTRVAtNDA6IHRoZSBtZWRpYW4gb2YgdGhlIGZyZXNoIHNvdXJjZXMgZm9yIGBPdGhlcihzeW1ib2wpYCwgc3RhbXBlZAp3aXRoIHRoZSBvbGRlc3Qgb2YgdGhlbS4gYE5vbmVgIGJlbG93IGBtaW5fc291cmNlc2AgZnJlc2ggc291cmNlcyBvcgpwYXN0IGBtYXhfZGV2aWF0aW9uX2Jwc2AuAAAAAAlsYXN0cHJpY2UAAAAAAAABAAAAAAAAAAVhc3NldAAAAAAAB9AAAAAFQXNzZXQAAAAAAAABAAAD6AAAB9AAAAAJUHJpY2VEYXRhAAAA",
        "AAAAAAAAAAAAAAAKcHVibGlzaGVycwAAAAAAAAAAAAEAAAPqAAAAEw==",
        "AAAAAAAAAQtSZWNvcmQgYHB1Ymxpc2hlcmAncyBwcmljZXMsIG9ic2VydmVkIG9uIGl0cyBleGNoYW5nZSBhdCBgb2JzZXJ2ZWRfYXRgLgpUaGUgc3RhbXAgaXMgYG1pbihvYnNlcnZlZF9hdCwgbGVkZ2VyIHRpbWUpYDogYSBwcmljZSB0aGF0IGxhbmRzIGxhdGUKa2VlcHMgaXRzIG9sZGVyIG9ic2VydmF0aW9uIHRpbWUsIHNvIGl0IGNhbiBuZXZlciBwYXNzIGFzIG9ic2VydmVkCmFmdGVyIGEgY29tbWl0IGl0IHByZWRhdGVzLiBPbmUgY2FsbCBjYXJyaWVzIGV2ZXJ5IHN5bWJvbC4AAAAACnNldF9wcmljZXMAAAAAAAMAAAAAAAAACXB1Ymxpc2hlcgAAAAAAABMAAAAAAAAAC29ic2VydmVkX2F0AAAAAAYAAAAAAAAABnByaWNlcwAAAAAD6gAAB9AAAAALU291cmNlUHJpY2UAAAAAAA==",
        "AAAAAAAAADZPbmUgcHVibGlzaGVyJ3MgbGFzdCBwcmljZSBmb3IgYHN5bWJvbGAsIGZyZXNoIG9yIG5vdC4AAAAAAAxzb3VyY2VfcHJpY2UAAAACAAAAAAAAAAlwdWJsaXNoZXIAAAAAAAATAAAAAAAAAAZzeW1ib2wAAAAAABEAAAABAAAD6AAAB9AAAAAJUHJpY2VEYXRhAAAA",
        "AAAAAAAAAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAQAAAAAAAAADmNvbmZpZ19tYW5hZ2VyAAAAAAATAAAAAAAAABB0aW1lbG9ja19zZWNvbmRzAAAABgAAAAAAAAAKcHVibGlzaGVycwAAAAAD6gAAABMAAAAAAAAABmNvbmZpZwAAAAAH0AAAAApGZWVkQ29uZmlnAAAAAAAA",
        "AAAAAAAAADhQZXJtaXNzaW9ubGVzcyBvbmNlIGR1ZTsgbGFwc2VzIG9uZSB0aW1lbG9jayBhZnRlciB0aGF0LgAAAA1hcHBseV9zb3VyY2VzAAAAAAAAAQAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAA==",
        "AAAAAAAAAAAAAAAOY2FuY2VsX3NvdXJjZXMAAAAAAAEAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAA=",
        "AAAAAAAAAAAAAAAPcGVuZGluZ19zb3VyY2VzAAAAAAAAAAABAAAD6AAAB9AAAAAOUGVuZGluZ1NvdXJjZXMAAA==",
        "AAAAAAAAAGlSZXBsYWNlIHRoZSBwdWJsaXNoZXIgc2V0IGFuZCBjb25maWcgYWZ0ZXIgYHRpbWVsb2NrX3NlY29uZHNgOyBhIG5ldwpwcm9wb3NhbCBvdmVyd3JpdGVzIHRoZSBwZW5kaW5nIG9uZS4AAAAAAAAPcHJvcG9zZV9zb3VyY2VzAAAAAAMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAKcHVibGlzaGVycwAAAAAD6gAAABMAAAAAAAAABmNvbmZpZwAAAAAH0AAAAApGZWVkQ29uZmlnAAAAAAAA",
        "AAAAAAAAAQdEcm9wIGEgY29tcHJvbWlzZWQgcHVibGlzaGVyIG5vdy4gTmV2ZXIgYWRkcyBhIHB1Ymxpc2hlcjsgd2l0aCBmZXdlcgpwdWJsaXNoZXJzIHRoYW4gYG1pbl9zb3VyY2VzYCwgYGxhc3RwcmljZWAgcmV0dXJucyBgTm9uZWAgYW5kIHRoZQpwcm90b2NvbCBzdG9wcyBzZXR0bGluZyB1bnRpbCBhIG5ldyBzZXQgaXMgYXBwbGllZC4gQSBwZW5kaW5nIHByb3Bvc2FsCnRoYXQgaW5jbHVkZXMgdGhlIHJlbW92ZWQgcHVibGlzaGVyIGlzIGNhbmNlbGxlZCB3aXRoIGl0LgAAAAAQcmVtb3ZlX3B1Ymxpc2hlcgAAAAIAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAJcHVibGlzaGVyAAAAAAAAEwAAAAA=",
        "AAAAAAAAAAAAAAAQdGltZWxvY2tfc2Vjb25kcwAAAAAAAAABAAAABg==",
        "AAAAAgAAAEZTRVAtNDAgYXNzZXQgaWRlbnRpZmllci4gTWFya2V0cyBhcmUgcXVvdGVkIGFzIGBPdGhlcihtYXJrZXQgc3ltYm9sKWAuAAAAAAAAAAAABUFzc2V0AAAAAAAAAgAAAAEAAAAAAAAAB1N0ZWxsYXIAAAAAAQAAABMAAAABAAAAAAAAAAVPdGhlcgAAAAAAAAEAAAAR",
        "AAAAAQAAAAAAAAAAAAAACVByaWNlRGF0YQAAAAAAAAIAAAAAAAAABXByaWNlAAAAAAAACwAAAAAAAAAJdGltZXN0YW1wAAAAAAAABg==",
        "AAAAAQAAAAAAAAAAAAAADFN0YW1wZWRQcmljZQAAAAIAAAAAAAAAC29ic2VydmVkX2F0AAAAAAYAAAAAAAAABXByaWNlAAAAAAAACw==",
        "AAAAAQAAAAAAAAAAAAAABk1hcmtldAAAAAAACQAAAAAAAAAGY29uZmlnAAAAAAfQAAAADE1hcmtldENvbmZpZwAAAAAAAAASY3VycmVudF9wYXllcl9yYXRlAAAAAAALAAAAAAAAABJjdXJyZW50X3BheWVyX3NpZGUAAAAAB9AAAAAJUGF5ZXJTaWRlAAAAAAAAAAAAABdsYXN0X2Z1bmRpbmdfY2hlY2twb2ludAAAAAAGAAAAAAAAAARsb25nAAAH0AAAAApNYXJrZXRTaWRlAAAAAABHQ3VtdWxhdGl2ZSBmdW5kaW5nIHBlciB1bml0IG9mIHNpemUgcGFpZCBieSBsb25ncyBhbmQgZWFybmVkIGJ5IHNob3J0cy4AAAAAD2xvbmdfcGF5c19pbmRleAAAAAALAAAAAAAAABhwZW5kaW5nX3JlY2VpdmVyX2Z1bmRpbmcAAAALAAAAAAAAAAVzaG9ydAAAAAAAB9AAAAAKTWFya2V0U2lkZQAAAAAAR0N1bXVsYXRpdmUgZnVuZGluZyBwZXIgdW5pdCBvZiBzaXplIHBhaWQgYnkgc2hvcnRzIGFuZCBlYXJuZWQgYnkgbG9uZ3MuAAAAABBzaG9ydF9wYXlzX2luZGV4AAAACw==",
        "AAAAAgAAAAAAAAAAAAAAB1RyaWdnZXIAAAAAAgAAAAAAAAAAAAAABE5vbmUAAAABAAAAAAAAAAhBdHRhY2hlZAAAAAEAAAfQAAAAElRyaWdnZXJJbnN0cnVjdGlvbgAA",
        "AAAAAQAAAAAAAAAAAAAACExwQ29uZmlnAAAAAwAAAAAAAAAYbHBfcmVxdWVzdF9kZWxheV9zZWNvbmRzAAAABgAAAAAAAAAcbWF4X3dpdGhkcmF3X3V0aWxpemF0aW9uX2JwcwAAAAQAAAAAAAAAGm1pbl9kZXBvc2l0X25hdl9mYWN0b3JfYnBzAAAAAAAE",
        "AAAAAQAAAAAAAAAAAAAACFBvc2l0aW9uAAAADwAAAAAAAAANYmFzZV9leHBvc3VyZQAAAAAAAAsAAAAAAAAAFWJvcnJvd19pbmRleF9zbmFwc2hvdAAAAAAAAAsAAAAAAAAAF2Z1bmRpbmdfZWFybmVkX3NuYXBzaG90AAAAAAsAAAAAAAAAFWZ1bmRpbmdfcGFpZF9zbmFwc2hvdAAAAAAAAAsAAAAAAAAAAmlkAAAAAAAGAAAAAAAAAAdpc19sb25nAAAAAAEAAAAAAAAABm1hcmtldAAAAAAAEQAAAAAAAAAJb3BlbmVkX2F0AAAAAAAABgAAAAAAAAAFb3duZXIAAAAAAAATAAAAAAAAABpwZW5kaW5nX211dGF0aW9uX2FjdGlvbl9pZAAAAAAD6AAAAAYAAAAAAAAACnJpc2tfdW5pdHMAAAAAAAsAAAAAAAAABHNpemUAAAALAAAAAAAAAAlzdG9wX2xvc3MAAAAAAAfQAAAAB1RyaWdnZXIAAAAAAAAAABFzdG9yZWRfY29sbGF0ZXJhbAAAAAAAAAsAAAAAAAAAC3Rha2VfcHJvZml0AAAAB9AAAAAHVHJpZ2dlcgA=",
        "AAAAAQAAAAAAAAAAAAAACUxwUmVxdWVzdAAAAAAAAAgAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAANZXhlY3V0ZV9hZnRlcgAAAAAAAAYAAAAAAAAAAmlkAAAAAAAGAAAAAAAAAARraW5kAAAH0AAAAA1McFJlcXVlc3RLaW5kAAAAAAAAAAAAAAVvd25lcgAAAAAAABMAAAAAAAAADHJlcXVlc3RfdGltZQAAAAYAAAAzVGhlIHJlc29sdmUgcmV3YXJkIGZpeGVkIHdoZW4gdGhlIHJlcXVlc3Qgd2FzIG1hZGUuAAAAAAZyZXdhcmQAAAAAAAsAAAAAAAAABnN0YXR1cwAAAAAH0AAAAA9McFJlcXVlc3RTdGF0dXMA",
        "AAAAAgAAAAAAAAAAAAAACVBheWVyU2lkZQAAAAAAAAMAAAAAAAAAAAAAAAROb25lAAAAAAAAAAAAAAAETG9uZwAAAAAAAAAAAAAABVNob3J0AAAA",
        "AAAAAgAAAAAAAAAAAAAACVJpc2tTdGF0ZQAAAAAAAAQAAAAAAAAAAAAAAAZOb3JtYWwAAAAAAAAAAAAAAAAAB1dhcm5pbmcAAAAAAAAAAAAAAAADQWRsAAAAAAAAAAAAAAAAB0hhcmRDYXAA",
        "AAAAAgAAAAAAAAAAAAAACkFjdGlvbktpbmQAAAAAAAQAAAAAAAAAAAAAAApNYXJrZXRPcGVuAAAAAAAAAAAAAAAAAAlMaW1pdE9wZW4AAAAAAAAAAAAAAAAAAAhEZWNyZWFzZQAAAAAAAAAAAAAABUNsb3NlAAAA",
        "AAAAAQAAAAAAAAAAAAAACk1hcmtldFNpZGUAAAAAAAkAAAAAAAAADWJhc2VfZXhwb3N1cmUAAAAAAAALAAAARlN1bSBvdmVyIHRoZSBzaWRlJ3MgcG9zaXRpb25zIG9mIGByaXNrX3VuaXRzICogYm9ycm93X2luZGV4X3NuYXBzaG90YC4AAAAAABNib3Jyb3dfc25hcHNob3Rfc3VtAAAAAAsAAACvU3VtIG92ZXIgdGhlIHNpZGUncyBwb3NpdGlvbnMgb2YgYHNpemUgKiBmdW5kaW5nX3BhaWRfc25hcHNob3RgLgpgc2l6ZV9vcGVuX2ludGVyZXN0ICogcGF5c19pbmRleGAgbGVzcyB0aGlzIGlzIHRoZSBmdW5kaW5nIHRoZSBzaWRlCmhhcyBhY2NydWVkIGFuZCBub3QgeWV0IHBhaWQgKHNwZWMgwqc0LjQpLgAAAAAUZnVuZGluZ19zbmFwc2hvdF9zdW0AAAALAAAAAAAAABZoYXJkX2NhcF9wYXlvdXRfZmFjdG9yAAAAAAALAAAAAAAAABZoYXJkX2NhcF9yZWZlcmVuY2VfcG5sAAAAAAALAAAAAAAAAApyaXNrX3N0YXRlAAAAAAfQAAAACVJpc2tTdGF0ZQAAAAAAAAAAAAAKcmlza191bml0cwAAAAAACwAAAAAAAAASc2l6ZV9vcGVuX2ludGVyZXN0AAAAAAALAAAAAAAAABdzdG9yZWRfY29sbGF0ZXJhbF90b3RhbAAAAAAL",
        "AAAAAQAAAAAAAAAAAAAAC09wZW5QYXlsb2FkAAAAAAcAAAAAAAAAEGFjY2VwdGFibGVfcHJpY2UAAAALAAAAAAAAAApleHBpcmVzX2F0AAAAAAAGAAAAAAAAAAdpc19sb25nAAAAAAEAAAAAAAAABHNpemUAAAALAAAAAAAAAAlzdG9wX2xvc3MAAAAAAAALAAAAAAAAABRzdWJtaXR0ZWRfY29sbGF0ZXJhbAAAAAsAAAAAAAAAC3Rha2VfcHJvZml0AAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAADENsb3NlUGF5bG9hZAAAAAIAAAAAAAAAEGFjY2VwdGFibGVfcHJpY2UAAAALAAAAAAAAAAtwb3NpdGlvbl9pZAAAAAAG",
        "AAAAAQAAAAAAAAAAAAAADEdsb2JhbENvbmZpZwAAAA8AAAAAAAAAGGJhc2VfYm9ycm93X3JhdGVfYnBzX2RheQAAAAsAAAAAAAAAG2JvcnJvd19scF9yZXZlbnVlX3NoYXJlX2JwcwAAAAAEAAAAAAAAABdjb25maWdfdGltZWxvY2tfc2Vjb25kcwAAAAAGAAAAAAAAABhmZWVfbHBfcmV2ZW51ZV9zaGFyZV9icHMAAAAEAAAAAAAAABlnbG9iYWxfaGFyZF9jYXBfbGltaXRfYnBzAAAAAAAABAAAAAAAAAAZaGFyZF9jYXBfcmVsYXRjaF9iYW5kX2JwcwAAAAAAAAQAAAAAAAAADmtlZXBlcl9yZXdhcmRzAAAAAAfQAAAADUtlZXBlclJld2FyZHMAAAAAAAAAAAAAEm1heF9hY3RpdmVfbWFya2V0cwAAAAAABAAAAAAAAAAZbWF4X21hcmtldF9vcmRlcl9saWZldGltZQAAAAAAAAYAAAAAAAAAGm1heF9vcmRlcl9saWZldGltZV9zZWNvbmRzAAAAAAAGAAAAAAAAABVtYXhfcHJpY2VfYWdlX3NlY29uZHMAAAAAAAAGAAAAAAAAABttYXhfdmFyaWFibGVfYm9ycm93X2Jwc19kYXkAAAAACwAAAAAAAAAObWluX2NvbGxhdGVyYWwAAAAAAAsAAAAAAAAAFW1pbl9wb3NpdGlvbl9saWZldGltZQAAAAAAAAYAAAAAAAAAF3Jpc2tfY2FwYWNpdHlfbGltaXRfYnBzAAAAAAQ=",
        "AAAAAQAAAAAAAAAAAAAADE1hcmtldENvbmZpZwAAAA8AAAAAAAAAEmFkbF9wbmxfZmFjdG9yX2JwcwAAAAAABAAAAAAAAAARY2xvc2VfcG5sX2ZlZV9icHMAAAAAAAAEAAAAAAAAABdoYXJkX2NhcF9wbmxfZmFjdG9yX2JwcwAAAAAEAAAAAAAAABJpbml0aWFsX21hcmdpbl9icHMAAAAAAAQAAAAAAAAAFm1haW50ZW5hbmNlX21hcmdpbl9icHMAAAAAAAQAAAAAAAAAFm1hcmtldF9yaXNrX2ZhY3Rvcl9icHMAAAAAAAQAAAAAAAAAGG1heF9mdW5kaW5nX3JhdGVfYnBzX2RheQAAAAsAAAAAAAAAFm1heF9sb25nX2Jhc2VfZXhwb3N1cmUAAAAAAAsAAAAAAAAAG21heF9sb25nX3NpemVfb3Blbl9pbnRlcmVzdAAAAAALAAAAAAAAABdtYXhfc2hvcnRfYmFzZV9leHBvc3VyZQAAAAALAAAAAAAAABxtYXhfc2hvcnRfc2l6ZV9vcGVuX2ludGVyZXN0AAAACwAAAAAAAAAMb3Blbl9mZWVfYnBzAAAABAAAAAAAAAAdb3JkZXJfZXhlY3V0aW9uX2RlbGF5X3NlY29uZHMAAAAAAAAGAAAAAAAAABdyZWNvdmVyeV9wbmxfZmFjdG9yX2JwcwAAAAAEAAAAAAAAABZ3YXJuaW5nX3BubF9mYWN0b3JfYnBzAAAAAAAE",
        "AAAAAgAAAAAAAAAAAAAADUFjdGlvbk91dGNvbWUAAAAAAAAIAAAAAAAAAAAAAAAIRXhlY3V0ZWQAAAAAAAAAAAAAAAZGYWlsZWQAAAAAAAAAAAAAAAAACUNhbmNlbGxlZAAAAAAAAAAAAAAAAAAAB0V4cGlyZWQAAAAAAAAAAAAAAAAKU3VwZXJzZWRlZAAAAAAAAAAAAAAAAAAITm90UmVhZHkAAAAAAAAAAAAAAAdQZW5kaW5nAAAAAAAAAAAAAAAAE1JlcXVpcmVzTGlxdWlkYXRpb24A",
        "AAAAAgAAAAAAAAAAAAAADUFjdGlvblBheWxvYWQAAAAAAAAEAAAAAQAAAAAAAAAKTWFya2V0T3BlbgAAAAAAAQAAB9AAAAALT3BlblBheWxvYWQAAAAAAQAAAAAAAAAJTGltaXRPcGVuAAAAAAAAAgAAB9AAAAALT3BlblBheWxvYWQAAAAH0AAAABBUcmlnZ2VyQ29uZGl0aW9uAAAAAQAAAAAAAAAIRGVjcmVhc2UAAAABAAAH0AAAAA9EZWNyZWFzZVBheWxvYWQAAAAAAQAAAAAAAAAFQ2xvc2UAAAAAAAABAAAH0AAAAAxDbG9zZVBheWxvYWQ=",
        "AAAAAgAAAAAAAAAAAAAADUZhaWx1cmVSZWFzb24AAAAAAAAJAAAAAAAAAAAAAAASUHJpY2VCb3VuZEV4Y2VlZGVkAAAAAAAAAAAAAAAAABBDYXBhY2l0eUV4Y2VlZGVkAAAAAAAAAAAAAAATRXhwb3N1cmVDYXBFeGNlZWRlZAAAAAAAAAAAAAAAAA5TaWRlUmVzdHJpY3RlZAAAAAAAAAAAAAAAAAAWSW5zdWZmaWNpZW50Q29sbGF0ZXJhbAAAAAAAAAAAAAAAAAAPVW5wYXlhYmxlUHJvZml0AAAAAAAAAAAAAAAADFBvc2l0aW9uR29uZQAAAAAAAAAAAAAADE1hcmtldFBhdXNlZAAAAAAAAAAAAAAADFNpemVUb29TbWFsbA==",
        "AAAAAQAAAAAAAAAAAAAADUtlZXBlclJld2FyZHMAAAAAAAAKAAAAAAAAAANhZGwAAAAACwAAAAAAAAAFY2xvc2UAAAAAAAALAAAAAAAAAAhkZWNyZWFzZQAAAAsAAAAAAAAABmV4cGlyeQAAAAAACwAAAAAAAAALbGltaXRfb3JkZXIAAAAACwAAAAAAAAALbGlxdWlkYXRpb24AAAAACwAAAAAAAAAKbHBfcmVzb2x2ZQAAAAAACwAAAAAAAAAEb3BlbgAAAAsAAAAAAAAAAnNsAAAAAAALAAAAAAAAAAJ0cAAAAAAACw==",
        "AAAAAgAAAAAAAAAAAAAADUxwUmVxdWVzdEtpbmQAAAAAAAACAAAAAAAAAAAAAAAHRGVwb3NpdAAAAAAAAAAAAAAAAApXaXRoZHJhd2FsAAA=",
        "AAAAAQAAAAAAAAAAAAAADU1pZ3JhdGlvbkRhdGEAAAAAAAABAAAAAAAAAAd2ZXJzaW9uAAAAAAQ=",
        "AAAAAQAAAAAAAAAAAAAADVBlbmRpbmdBY3Rpb24AAAAAAAAJAAAAAAAAAAlhY3Rpb25faWQAAAAAAAAGAAAAAAAAABJjb21taXRfb2JzZXJ2ZWRfYXQAAAAAAAYAAAAAAAAACmNyZWF0ZWRfYXQAAAAAAAYAAAAAAAAAE2VzY3Jvd2VkX2NvbGxhdGVyYWwAAAAACwAAAAAAAAANZXhlY3V0ZV9hZnRlcgAAAAAAAAYAAAAAAAAABGtpbmQAAAfQAAAACkFjdGlvbktpbmQAAAAAAAAAAAAJbWFya2V0X2lkAAAAAAAAEQAAAAAAAAAFb3duZXIAAAAAAAATAAAAAAAAAAdwYXlsb2FkAAAAB9AAAAANQWN0aW9uUGF5bG9hZAAAAA==",
        "AAAAAQAAAAAAAAAAAAAADlBlbmRpbmdVcGdyYWRlAAAAAAACAAAAAAAAAANldGEAAAAABgAAAAAAAAAJd2FzbV9oYXNoAAAAAAAD7gAAACA=",
        "AAAAAQAAAAAAAAAAAAAAD0RlY3JlYXNlUGF5bG9hZAAAAAADAAAAAAAAABBhY2NlcHRhYmxlX3ByaWNlAAAACwAAAAAAAAALcG9zaXRpb25faWQAAAAABgAAAAAAAAAMc2l6ZV9yZW1vdmVkAAAACw==",
        "AAAAAgAAAAAAAAAAAAAAD0xwUmVxdWVzdFN0YXR1cwAAAAADAAAAAAAAAAAAAAAHUGVuZGluZwAAAAAAAAAAAAAAAAdTZXR0bGVkAAAAAAAAAAAAAAAABkZhaWxlZAAA",
        "AAAAAQAAAAAAAAAAAAAAD1BlbmRpbmdGZWVzVmlldwAAAAADAAAAAAAAAAZib3Jyb3cAAAAAAAsAAAAAAAAADGZ1bmRpbmdfcGFpZAAAAAsAAAAAAAAAEGZ1bmRpbmdfcmVjZWl2ZWQAAAAL",
        "AAAAAQAAAAAAAAAAAAAAEFBlbmRpbmdQcmljZUZlZWQAAAACAAAAAAAAAAxlZmZlY3RpdmVfYXQAAAAGAAAAAAAAAApwcmljZV9mZWVkAAAAAAAT",
        "AAAAAQAAAAAAAAAAAAAAEFNldHRsZW1lbnRSZXN1bHQAAAADAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAABnJld2FyZAAAAAAACwAAAAAAAAAGc3RhdHVzAAAAAAfQAAAAEFNldHRsZW1lbnRTdGF0dXM=",
        "AAAAAgAAAAAAAAAAAAAAEFNldHRsZW1lbnRTdGF0dXMAAAADAAAAAAAAAAAAAAAHU2V0dGxlZAAAAAAAAAAAAAAAAAZGYWlsZWQAAAAAAAAAAAAAAAAACE5vdFJlYWR5",
        "AAAAAQAAAAAAAAAAAAAAEFRyaWdnZXJDb25kaXRpb24AAAACAAAAAAAAAA10cmlnZ2VyX2Fib3ZlAAAAAAAAAQAAAAAAAAANdHJpZ2dlcl9wcmljZQAAAAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAAEkFjY291bnRpbmdTbmFwc2hvdAAAAAAADAAAAAAAAAAOY2FzaF9scF9lcXVpdHkAAAAAAAsAAAAAAAAADmNhc2hfc2hvcnRmYWxsAAAAAAALAAAAAAAAABdkZWxldmVyYWdpbmdfc2lkZV9jb3VudAAAAAAEAAAAAAAAAA9mcmVlX2xwX2NhcGl0YWwAAAAACwAAAAAAAAAXbWluX2VxdWl0eV9jbGVhcl9vZl9hZGwAAAAACwAAAAAAAAANbm9uX2xwX2NsYWltcwAAAAAAAAsAAAAAAAAAE29wZW5fcG9zaXRpb25fY291bnQAAAAABgAAAAAAAAANcGh5c2ljYWxfY2FzaAAAAAAAAAsAAAAAAAAAFXJlcXVpcmVkX3Jpc2tfYmFja2luZwAAAAAAAAsAAAAAAAAAFXJlc3RyaWN0ZWRfc2lkZV9jb3VudAAAAAAAAAQAAAAAAAAAEHRvdGFsX3Jpc2tfdW5pdHMAAAALAAAAvldoYXQgYWxsIExQIHNoYXJlcyBhcmUgd29ydGg6IGNhc2ggTFAgZXF1aXR5IHBsdXMgd2hhdCBldmVyeSBvcGVuCnBvc2l0aW9uIHdvdWxkIGhhbmQgb3ZlciwgbGVzcyB3aGF0IGl0IHdvdWxkIGJlIHBhaWQsIGlmIGl0IHNldHRsZWQKbm93LiBQcmljZXMgZGVwb3NpdHMgYW5kIHdpdGhkcmF3YWxzIGFsaWtlIChzcGVjIMKnMi4zKS4AAAAAAAl2YXVsdF9uYXYAAAAAAAAL",
        "AAAAAQAAAAAAAAAAAAAAElRyaWdnZXJJbnN0cnVjdGlvbgAAAAAABQAAAAAAAAAQYWNjZXB0YWJsZV9wcmljZQAAAAsAAAAAAAAAEmNvbW1pdF9vYnNlcnZlZF9hdAAAAAAABgAAAAAAAAAMY29tbWl0dGVkX2F0AAAABgAAAAAAAAANZXhlY3V0ZV9hZnRlcgAAAAAAAAYAAAAAAAAADXRyaWdnZXJfcHJpY2UAAAAAAAAL",
        "AAAAAQAAAAAAAAAAAAAAE1BlbmRpbmdHbG9iYWxDb25maWcAAAAAAgAAAAAAAAAGY29uZmlnAAAAAAfQAAAADEdsb2JhbENvbmZpZwAAAAAAAAAMZWZmZWN0aXZlX2F0AAAABg==",
        "AAAAAQAAAAAAAAAAAAAAE1BlbmRpbmdNYXJrZXRDb25maWcAAAAAAgAAAAAAAAAGY29uZmlnAAAAAAfQAAAADE1hcmtldENvbmZpZwAAAAAAAAAMZWZmZWN0aXZlX2F0AAAABg==",
        "AAAABQAAAEVBIG9uZS1zaG90IGNyb3NzLWNvbnRyYWN0IHdpcmluZyAoYHNldF92YXVsdGAsIGBzZXRfcmVxdWVzdF9yb3V0ZXJgKS4AAAAAAAAAAAAABVdpcmVkAAAAAAAAAQAAAAV3aXJlZAAAAAAAAAMAAAAAAAAABnRhcmdldAAAAAAAEQAAAAAAAAAAAAAAB2FkZHJlc3MAAAAAEwAAAAAAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAB",
        "AAAABQAAACNBIGNvbXBsZXRlZCBwb3N0LXVwZ3JhZGUgbWlncmF0aW9uLgAAAAAAAAAACE1pZ3JhdGVkAAAAAQAAAAhtaWdyYXRlZAAAAAIAAAAAAAAAB3ZlcnNpb24AAAAABAAAAAAAAAAAAAAACG9wZXJhdG9yAAAAEwAAAAAAAAAB",
        "AAAAAQAAAAAAAAAAAAAAC0V2ZW50SGVhZGVyAAAAAAQAAAAAAAAABWFjdG9yAAAAAAAAEwAAAAAAAAANZXZlbnRfdmVyc2lvbgAAAAAAAAQAAAAAAAAAEGxlZGdlcl90aW1lc3RhbXAAAAAGAAAAAAAAAAZtYXJrZXQAAAAAABE=",
        "AAAABQAAAAAAAAAAAAAAD1VwZ3JhZGVQcm9wb3NlZAAAAAABAAAABnVwZ3BycAAAAAAAAgAAAAAAAAAJd2FzbV9oYXNoAAAAAAAD7gAAACAAAAAAAAAAAAAAAANldGEAAAAABgAAAAAAAAAB",
        "AAAABQAAAAAAAAAAAAAAEFVwZ3JhZGVDYW5jZWxsZWQAAAABAAAABnVwZ2NhbgAAAAAAAQAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAE=",
        "AAAABAAAAAAAAAAAAAAAEFVwZ3JhZGVhYmxlRXJyb3IAAAABAAAAQVdoZW4gbWlncmF0aW9uIGlzIGF0dGVtcHRlZCBidXQgbm90IGFsbG93ZWQgZHVlIHRvIHVwZ3JhZGUgc3RhdGUuAAAAAAAAE01pZ3JhdGlvbk5vdEFsbG93ZWQAAAAETA==",
        "AAAABQAAACpFdmVudCBlbWl0dGVkIHdoZW4gdGhlIG1lcmtsZSByb290IGlzIHNldC4AAAAAAAAAAAAHU2V0Um9vdAAAAAABAAAACHNldF9yb290AAAAAQAAAAAAAAAEcm9vdAAAAA4AAAAAAAAAAg==",
        "AAAABQAAACdFdmVudCBlbWl0dGVkIHdoZW4gYW4gaW5kZXggaXMgY2xhaW1lZC4AAAAAAAAAAApTZXRDbGFpbWVkAAAAAAABAAAAC3NldF9jbGFpbWVkAAAAAAEAAAAAAAAABWluZGV4AAAAAAAAAAAAAAAAAAAC",
        "AAAABAAAAAAAAAAAAAAAFk1lcmtsZURpc3RyaWJ1dG9yRXJyb3IAAAAAAAMAAAAbVGhlIG1lcmtsZSByb290IGlzIG5vdCBzZXQuAAAAAApSb290Tm90U2V0AAAAAAUUAAAAJ1RoZSBwcm92aWRlZCBpbmRleCB3YXMgYWxyZWFkeSBjbGFpbWVkLgAAAAATSW5kZXhBbHJlYWR5Q2xhaW1lZAAAAAUVAAAAFVRoZSBwcm9vZiBpcyBpbnZhbGlkLgAAAAAAAAxJbnZhbGlkUHJvb2YAAAUW",
        "AAAAAgAAACpSb3VuZGluZyBkaXJlY3Rpb24gZm9yIGRpdmlzaW9uIG9wZXJhdGlvbnMAAAAAAAAAAAAIUm91bmRpbmcAAAADAAAAAAAAACVSb3VuZCB0b3dhcmQgbmVnYXRpdmUgaW5maW5pdHkgKGRvd24pAAAAAAAABUZsb29yAAAAAAAAAAAAACNSb3VuZCB0b3dhcmQgcG9zaXRpdmUgaW5maW5pdHkgKHVwKQAAAAAEQ2VpbAAAAAAAAAAeUm91bmQgdG93YXJkIHplcm8gKHRydW5jYXRpb24pAAAAAAAIVHJ1bmNhdGU=",
        "AAAABAAAAAAAAAAAAAAAFlNvcm9iYW5GaXhlZFBvaW50RXJyb3IAAAAAAAIAAAAcQXJpdGhtZXRpYyBvdmVyZmxvdyBvY2N1cnJlZAAAAAhPdmVyZmxvdwAABdwAAAAQRGl2aXNpb24gYnkgemVybwAAAA5EaXZpc2lvbkJ5WmVybwAAAAAF3Q==",
        "AAAABQAAACpFdmVudCBlbWl0dGVkIHdoZW4gdGhlIGNvbnRyYWN0IGlzIHBhdXNlZC4AAAAAAAAAAAAGUGF1c2VkAAAAAAABAAAABnBhdXNlZAAAAAAAAAAAAAI=",
        "AAAABQAAACxFdmVudCBlbWl0dGVkIHdoZW4gdGhlIGNvbnRyYWN0IGlzIHVucGF1c2VkLgAAAAAAAAAIVW5wYXVzZWQAAAABAAAACHVucGF1c2VkAAAAAAAAAAI=",
        "AAAABAAAAAAAAAAAAAAADVBhdXNhYmxlRXJyb3IAAAAAAAACAAAANFRoZSBvcGVyYXRpb24gZmFpbGVkIGJlY2F1c2UgdGhlIGNvbnRyYWN0IGlzIHBhdXNlZC4AAAANRW5mb3JjZWRQYXVzZQAAAAAAA+gAAAA4VGhlIG9wZXJhdGlvbiBmYWlsZWQgYmVjYXVzZSB0aGUgY29udHJhY3QgaXMgbm90IHBhdXNlZC4AAAANRXhwZWN0ZWRQYXVzZQAAAAAAA+k=",
        "AAAAAgAAAD1TdG9yYWdlIGtleXMgZm9yIHRoZSBkYXRhIGFzc29jaWF0ZWQgd2l0aCBgTWVya2xlRGlzdHJpYnV0b3JgAAAAAAAAAAAAABtNZXJrbGVEaXN0cmlidXRvclN0b3JhZ2VLZXkAAAAAAgAAAAAAAAAoVGhlIE1lcmtsZSByb290IG9mIHRoZSBkaXN0cmlidXRpb24gdHJlZQAAAARSb290AAAAAQAAACNNYXBzIGFuIGluZGV4IHRvIGl0cyBjbGFpbWVkIHN0YXR1cwAAAAAHQ2xhaW1lZAAAAAABAAAABA==",
        "AAAABAAAAAAAAAAAAAAAC0NyeXB0b0Vycm9yAAAAAAMAAAApVGhlIG1lcmtsZSBwcm9vZiBsZW5ndGggaXMgb3V0IG9mIGJvdW5kcy4AAAAAAAAWTWVya2xlUHJvb2ZPdXRPZkJvdW5kcwAAAAAFeAAAACdUaGUgaW5kZXggb2YgdGhlIGxlYWYgaXMgb3V0IG9mIGJvdW5kcy4AAAAAFk1lcmtsZUluZGV4T3V0T2ZCb3VuZHMAAAAABXkAAAAYTm8gZGF0YSBpbiBoYXNoZXIgc3RhdGUuAAAAEEhhc2hlckVtcHR5U3RhdGUAAAV6",
        "AAAAAgAAACJTdG9yYWdlIGtleSBmb3IgdGhlIHBhdXNhYmxlIHN0YXRlAAAAAAAAAAAAElBhdXNhYmxlU3RvcmFnZUtleQAAAAAAAQAAAAAAAAAySW5kaWNhdGVzIHdoZXRoZXIgdGhlIGNvbnRyYWN0IGlzIGluIHBhdXNlZCBzdGF0ZS4AAAAAAAZQYXVzZWQAAA==" ]),
      options
    )
  }
  public readonly fromJSON = {
    config: this.txFromJSON<FeedConfig>,
        decimals: this.txFromJSON<u32>,
        lastprice: this.txFromJSON<Option<PriceData>>,
        publishers: this.txFromJSON<Array<string>>,
        set_prices: this.txFromJSON<null>,
        source_price: this.txFromJSON<Option<PriceData>>,
        apply_sources: this.txFromJSON<null>,
        cancel_sources: this.txFromJSON<null>,
        pending_sources: this.txFromJSON<Option<PendingSources>>,
        propose_sources: this.txFromJSON<null>,
        remove_publisher: this.txFromJSON<null>,
        timelock_seconds: this.txFromJSON<u64>
  }
}