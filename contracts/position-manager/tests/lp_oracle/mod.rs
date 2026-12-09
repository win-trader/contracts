//! What LP shares are worth by a walk over every position (spec §2.3.2).
//!
//! The contract prices a share from side totals. This follows the settlement
//! waterfall of §3.8 position by position instead, and measures each amount
//! by which §2.3.2 lets the two differ, so a test can hold the contract to
//! exactly those bounds.
#![allow(dead_code)]

use position_manager::PositionManagerContractClient;
use shared::constants::{BPS, INDEX_PRECISION, PRICE_PRECISION};
use shared::RiskState;
use soroban_sdk::Symbol;

pub struct Exact {
    pub nav: i128,
    /// Case 1: dues that positions past bankruptcy cannot pay.
    pub shortfall: i128,
    /// Case 1: funding owed to those positions, which a settlement credits
    /// to them before it collects.
    pub bankrupt_received: i128,
    /// Case 2: closing fee the net side figure cannot see on a side with
    /// both winners and losers.
    pub mixed_side_fee: i128,
    /// Case 3: closing fee a thin profit does not pay in full.
    pub capped_fee: i128,
    /// Case 4: on a side in `HardCap`, the payout factor applied to the
    /// losses the side's net profit has already absorbed.
    pub hard_cap_netting: i128,
    pub positions: i128,
}

pub fn ceil_div(a: i128, b: i128) -> i128 {
    (a + b - 1).div_euclid(b)
}

/// Rounding the side totals and the per-position amounts can differ by.
pub fn rounding(positions: i128) -> i128 {
    8 + 6 * positions
}

/// Values `ids` at `price`, with fees accrued to `now`. The caller brings the
/// contract's indices and risk states to `now` first, so both sides of the
/// comparison read the same state.
pub fn exact(
    c: &PositionManagerContractClient,
    market: &Symbol,
    cash_lp_equity: i128,
    price: i128,
    now: u64,
    ids: &[u64],
) -> Exact {
    let config = c.global_config();
    let market = c.get_market(market);
    let close_bps = market.config.close_pnl_fee_bps as i128;
    let fee_share = config.fee_lp_revenue_share_bps as i128;
    let borrow_share = config.borrow_lp_revenue_share_bps as i128;

    let mut out = Exact {
        nav: cash_lp_equity,
        shortfall: 0,
        bankrupt_received: 0,
        mixed_side_fee: 0,
        capped_fee: 0,
        hard_cap_netting: 0,
        positions: 0,
    };
    let (mut winners, mut losers) = ([0i128; 2], [0i128; 2]);
    for id in ids {
        let Ok(Ok(p)) = c.try_get_position(id) else {
            continue;
        };
        let side = market.side(p.is_long);
        let raw = if p.is_long {
            p.base_exposure * price / PRICE_PRECISION - p.size
        } else {
            p.size - ceil_div(p.base_exposure * price, PRICE_PRECISION)
        };
        let profit = if raw <= 0 {
            0
        } else if side.risk_state == RiskState::HardCap {
            raw * side.hard_cap_payout_factor / INDEX_PRECISION
        } else {
            raw
        };
        let loss = (-raw).max(0);
        let fees = c.pending_fees(id, &now);

        // Received funding and profit are credited first; then funding,
        // loss and borrow are collected, in that order.
        let available = p.stored_collateral + fees.funding_received + profit;
        let due = fees.funding_paid + loss + fees.borrow;
        let collected = due.min(available);
        let borrow_collected = fees.borrow.min((collected - fees.funding_paid - loss).max(0));
        let protocol_borrow = borrow_collected - borrow_collected * borrow_share / BPS;

        let nominal_fee = ceil_div(profit * close_bps, BPS);
        let after_senior = (profit + fees.funding_received
            - fees.funding_paid
            - fees.borrow
            - config.keeper_rewards.close)
            .max(0);
        let closing_fee = nominal_fee.min(after_senior);

        out.nav += collected - protocol_borrow + closing_fee * fee_share / BPS - profit;
        out.shortfall += due - collected;
        if due > collected {
            out.bankrupt_received += fees.funding_received;
        }
        out.capped_fee += ceil_div((nominal_fee - closing_fee) * fee_share, BPS);
        out.positions += 1;
        winners[p.is_long as usize] += profit;
        losers[p.is_long as usize] += loss;
    }
    for (i, side) in [(0, &market.short), (1, &market.long)] {
        let overlap = winners[i].min(losers[i]);
        out.mixed_side_fee += ceil_div(ceil_div(overlap * close_bps, BPS) * fee_share, BPS);
        if side.risk_state == RiskState::HardCap {
            out.hard_cap_netting +=
                losers[i] - losers[i] * side.hard_cap_payout_factor / INDEX_PRECISION;
        }
    }
    out
}

/// §2.3.2 — the contract's figure differs from the walk by no more than the
/// listed amounts, in the listed direction.
pub fn assert_within_stated_bounds(contract: i128, truth: &Exact, at: &str) {
    let slack = rounding(truth.positions);
    let nav = truth.nav.max(0);
    let low = nav
        - truth.mixed_side_fee
        - truth.bankrupt_received
        - truth.hard_cap_netting
        - slack;
    let high = nav + truth.shortfall + truth.capped_fee + slack;
    assert!(
        contract >= low,
        "{at}: the contract prices a share below its worth: {contract} < {nav} \
         (mixed-side fee {}, bankrupt positions' funding {}, hard-cap netting {})",
        truth.mixed_side_fee,
        truth.bankrupt_received,
        truth.hard_cap_netting,
    );
    assert!(
        contract <= high,
        "{at}: the contract prices a share above its worth: {contract} > {nav} \
         (shortfall {}, capped fee {})",
        truth.shortfall,
        truth.capped_fee,
    );
}

/// §9.7 — each side's snapshot sums are exactly its positions' terms.
pub fn assert_snapshot_sums(
    c: &PositionManagerContractClient,
    market: &Symbol,
    ids: &[u64],
    at: &str,
) {
    let market = c.get_market(market);
    let (mut funding, mut borrow) = ([0i128; 2], [0i128; 2]);
    for id in ids {
        let Ok(Ok(p)) = c.try_get_position(id) else {
            continue;
        };
        funding[p.is_long as usize] += p.size * p.funding_paid_snapshot;
        borrow[p.is_long as usize] += p.risk_units * p.borrow_index_snapshot;
    }
    for (i, side) in [(0, &market.short), (1, &market.long)] {
        assert_eq!(side.funding_snapshot_sum, funding[i], "{at}: funding snapshot sum");
        assert_eq!(side.borrow_snapshot_sum, borrow[i], "{at}: borrow snapshot sum");
    }
}
