use soroban_sdk::{panic_with_error, Address, Env, Symbol};

use shared::constants::{BPS, PRICE_DECIMALS};
use shared::{AccountingSnapshot, Asset, GlobalConfig, Market, PriceFeedClient, StampedPrice};

use crate::errors::PositionManagerError;
use crate::funding;
use crate::ledger::Ledger;
use crate::{fees, math, risk, storage};

pub fn read_stamped_price(env: &Env, symbol: &Symbol) -> StampedPrice {
    let feed = storage::get_price_feed(env);
    let data = match PriceFeedClient::new(env, &feed).try_lastprice(&Asset::Other(symbol.clone())) {
        Ok(Ok(Some(data))) => data,
        _ => panic_with_error!(env, PositionManagerError::PriceUnavailable),
    };
    // Rescale the feed's decimals to PRICE_DECIMALS (floor when dropping digits).
    let decimals = storage::get_price_feed_decimals(env);
    let price = if decimals >= PRICE_DECIMALS {
        data.price / 10i128.pow(decimals - PRICE_DECIMALS)
    } else {
        math::mul(env, data.price, 10i128.pow(PRICE_DECIMALS - decimals))
    };
    let now = env.ledger().timestamp();
    if price <= 0 || data.timestamp > now {
        panic_with_error!(env, PositionManagerError::PriceUnavailable);
    }
    let max_age = storage::get_global_config(env).max_price_age_seconds;
    if now > data.timestamp.saturating_add(max_age) {
        panic_with_error!(env, PositionManagerError::StalePrice);
    }
    StampedPrice {
        price,
        observed_at: data.timestamp,
    }
}

pub fn build_snapshot(
    env: &Env,
    ledger: &mut Ledger,
    actor: &Address,
    physical: i128,
    mutate_risk: bool,
) -> AccountingSnapshot {
    let markets = storage::get_active_markets(env);
    let claims = ledger.non_lp_claims(env);
    let shortfall = core::cmp::max(math::sub(env, claims, physical), 0);
    let equity = ledger.cash_lp_equity(env, physical);
    let config = storage::get_global_config(env);
    let mut open_position_value = 0i128;
    let mut restricted_side_count = 0u32;
    let mut deleveraging_side_count = 0u32;
    let mut min_equity_clear_of_adl = 0i128;

    let mut i = 0u32;
    while i < markets.len() {
        let symbol = markets.get(i).unwrap();
        let mut market = storage::get_market(env, &symbol);
        // An empty market contributes no PnL at any price, so a stale or
        // delisted feed for it must not block LP settlement (THREAT_MODEL T-02).
        let empty = market.long.size_open_interest == 0
            && market.short.size_open_interest == 0
            && market.long.base_exposure == 0
            && market.short.base_exposure == 0;
        let price = if empty { 0 } else { read_stamped_price(env, &symbol).price };

        let assessment = risk::assess(env, &market, price, equity);
        if mutate_risk {
            risk::apply(env, ledger, &symbol, actor, &mut market, &assessment);
            storage::save_market(env, &symbol, &market);
        }
        if !empty {
            for is_long in [true, false] {
                open_position_value = math::add(
                    env,
                    open_position_value,
                    side_value(env, ledger, &market, is_long, price, &config),
                );
            }
        }
        restricted_side_count += assessment.restricted_sides();
        deleveraging_side_count += assessment.deleveraging_sides();
        for side_pnl in [assessment.long.positive_pnl, assessment.short.positive_pnl] {
            min_equity_clear_of_adl = core::cmp::max(
                min_equity_clear_of_adl,
                equity_clear_of_adl(env, side_pnl, market.config.adl_pnl_factor_bps),
            );
        }
        i += 1;
    }

    let nav = core::cmp::max(math::add(env, equity, open_position_value), 0);
    let required = if ledger.total_risk_units == 0 {
        0
    } else {
        math::mul_div_ceil(
            env,
            ledger.total_risk_units,
            BPS,
            config.risk_capacity_limit_bps as i128,
        )
    };
    AccountingSnapshot {
        physical_cash: physical,
        non_lp_claims: claims,
        cash_lp_equity: equity,
        cash_shortfall: shortfall,
        required_risk_backing: required,
        free_lp_capital: core::cmp::max(
            math::sub(env, equity, core::cmp::min(equity, required)),
            0,
        ),
        vault_nav: nav,
        total_risk_units: ledger.total_risk_units,
        open_position_count: ledger.open_position_count,
        restricted_side_count,
        deleveraging_side_count,
        min_equity_clear_of_adl,
    }
}

/// What one side's positions would hand LPs, less what LPs would pay them,
/// if they all settled at `price` (spec §2.3). Built from the side's totals;
/// §2.3.2 lists where that differs from a walk over its positions.
fn side_value(
    env: &Env,
    ledger: &Ledger,
    market: &Market,
    is_long: bool,
    price: i128,
    config: &GlobalConfig,
) -> i128 {
    let side = market.side(is_long);
    let raw = math::pnl(env, is_long, side.size_open_interest, side.base_exposure, price);
    let profit = core::cmp::max(risk::payable_pnl(env, raw, side), 0);
    let loss = core::cmp::max(-raw, 0);
    let (funding_due, borrow_due) = funding::side_dues(env, ledger, market, is_long);

    // Settlement collects funding, then loss, then borrow, from the side's
    // collateral and the profit credited to it.
    let senior = math::add(env, funding_due, loss);
    let collectible = core::cmp::min(
        math::add(env, senior, borrow_due),
        math::add(env, side.stored_collateral_total, profit),
    );
    let borrow_collected =
        core::cmp::min(borrow_due, core::cmp::max(math::sub(env, collectible, senior), 0));
    let lp_borrow = math::mul_div_floor(
        env,
        borrow_collected,
        config.borrow_lp_revenue_share_bps as i128,
        BPS,
    );
    // The fee on the side's net profit. A per-position cap or waiver is not
    // visible from side totals (§2.3.2).
    let lp_closing_fee = math::mul_div_floor(
        env,
        fees::nominal_closing_fee(env, profit, &market.config),
        config.fee_lp_revenue_share_bps as i128,
        BPS,
    );

    let to_lps = math::add(env, math::sub(env, collectible, borrow_collected), lp_borrow);
    math::sub(env, math::add(env, to_lps, lp_closing_fee), profit)
}

fn equity_clear_of_adl(env: &Env, positive_pnl: i128, adl_pnl_factor_bps: u32) -> i128 {
    if positive_pnl <= 0 {
        return 0;
    }
    math::add(
        env,
        math::mul_div_floor(env, positive_pnl, BPS, adl_pnl_factor_bps as i128),
        1,
    )
}
