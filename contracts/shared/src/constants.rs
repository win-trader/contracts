pub const SECONDS_PER_LEDGER: u64 = 5;
pub const LEDGERS_PER_DAY: u32 = 17_280;
pub const SECONDS_PER_DAY: u64 = 86_400;

pub const INSTANCE_THRESHOLD: u32 = 30 * LEDGERS_PER_DAY;
pub const INSTANCE_BUMP: u32 = 31 * LEDGERS_PER_DAY;

pub const SHARED_THRESHOLD: u32 = 45 * LEDGERS_PER_DAY;
pub const SHARED_BUMP: u32 = 46 * LEDGERS_PER_DAY;
pub const SHARED_BUMP_SECONDS: u64 = (SHARED_BUMP as u64) * SECONDS_PER_LEDGER;

pub const PRICE_PRECISION: i128 = 10_000_000;
pub const PRICE_DECIMALS: u32 = 7;
pub const INDEX_PRECISION: i128 = 100_000_000_000_000;
pub const BPS: i128 = 10_000;
pub const SHARE_SCALE: i128 = 1_000_000;

pub const ROLE_ADMIN: &str = "ADMIN";
pub const ROLE_UPGRADER: &str = "UPGRADER";
pub const ROLE_PAUSER: &str = "PAUSER";
pub const ROLE_UNPAUSER: &str = "UNPAUSER";

pub const ROLE_ORACLE: &str = "ORACLE";
pub const ROLE_PROTOCOL: &str = "PROTOCOL";
/// Settles orders, triggers and ADL. Liquidation and cleanup stay open to anyone.
pub const ROLE_KEEPER: &str = "KEEPER";
/// How long a pending decrease or close waits for a keeper before anyone may
/// settle it and its owner may cancel it.
pub const KEEPER_GRACE_SECONDS: u64 = 300;
pub const DEFAULT_UPGRADE_TIMELOCK: u64 = 86_400;

pub const MIN_UPGRADE_TIMELOCK: u64 = 86_400;

pub const MAX_UPGRADE_TIMELOCK_SECS: u64 = 2_592_000;
pub const ADMIN_PROPOSAL_TTL_SECS: u64 = 604_800;
