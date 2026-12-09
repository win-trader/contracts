use soroban_sdk::{panic_with_error, Address, Env, Symbol};

use crate::{errors::PositionManagerError, storage};

pub fn require_role(env: &Env, caller: &Address, role: &str) {
    caller.require_auth();
    if !shared::has_role(env, &storage::get_config_manager(env), role, caller) {
        panic_with_error!(env, PositionManagerError::Unauthorized);
    }
    shared::bump_instance_ttl(env);
}

/// Order settlement is keeper-only so a trader cannot pick the moment their
/// own order fills (THREAT_MODEL T-09).
pub fn require_keeper(env: &Env, caller: &Address) {
    require_role(env, caller, shared::constants::ROLE_KEEPER);
}

pub fn is_keeper(env: &Env, caller: &Address) -> bool {
    shared::has_role(
        env,
        &storage::get_config_manager(env),
        shared::constants::ROLE_KEEPER,
        caller,
    )
}

pub fn require_vault(env: &Env, caller: &Address) {
    caller.require_auth();
    if &storage::get_vault(env) != caller {
        panic_with_error!(env, PositionManagerError::InvalidCaller);
    }
}

pub fn require_market_active(env: &Env, market_symbol: &Symbol) {
    if storage::is_market_disabled(env, market_symbol) {
        panic_with_error!(env, PositionManagerError::MarketDisabled);
    }
}
