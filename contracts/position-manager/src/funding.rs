use soroban_sdk::{panic_with_error, Address, Env, Symbol};

use shared::constants::{BPS, INDEX_PRECISION, SECONDS_PER_DAY};
use shared::{Market, PayerSide, Position};

use crate::errors::PositionManagerError;
use crate::ledger::{Bucket, Ledger};
use crate::{events, math};

/// The side with more open interest pays; the other side earns the same rate
/// per dollar, and LPs keep what the larger side pays beyond that.
///
/// Open interest only changes after an accrual, so the rate is constant over
/// the elapsed interval and `rate * elapsed` is exact.
pub fn accrue(
    env: &Env,
    ledger: &mut Ledger,
    market_id: &Symbol,
    actor: Option<&Address>,
    market: &mut Market,
    now: u64,
) {
    if now <= market.last_funding_checkpoint {
        return;
    }
    let elapsed = now - market.last_funding_checkpoint;
    market.last_funding_checkpoint = now;

    let (side, rate) = payer(env, market);
    let delta = math::mul_div_floor(env, rate, elapsed as i128, BPS * SECONDS_PER_DAY as i128);
    if delta == 0 {
        return;
    }
    let long_pays = side == PayerSide::Long;
    // The payer side is the larger one, so what it pays always covers this.
    // Rounded up: a receiver's own credit rounds down.
    let owed = math::index_value_ceil(env, market.side(!long_pays).size_open_interest, delta);
    ledger.credit(env, Bucket::ReceiverFunding, owed);
    market.pending_receiver_funding = math::add(env, market.pending_receiver_funding, owed);
    if long_pays {
        market.long_pays_index = math::add(env, market.long_pays_index, delta);
    } else {
        market.short_pays_index = math::add(env, market.short_pays_index, delta);
    }
    if let Some(actor) = actor {
        events::emit_funding_checkpoint(env, market_id, actor, side, delta, owed, elapsed);
    }
}

/// The paying side and its rate in bps per day, scaled by `INDEX_PRECISION`.
fn payer(env: &Env, market: &Market) -> (PayerSide, i128) {
    let skew = math::skew_frac(
        env,
        market.long.size_open_interest,
        market.short.size_open_interest,
    );
    let rate = math::funding_rate(env, market.config.max_funding_rate_bps_day, skew);
    let side = if rate == 0 {
        PayerSide::None
    } else if skew > 0 {
        PayerSide::Long
    } else {
        PayerSide::Short
    };
    (side, rate)
}

pub fn verify_no_final_receiver_residue(env: &Env, ledger: &Ledger) {
    if ledger.open_position_count == 0 && ledger.pending_receiver_funding_total != 0 {
        panic_with_error!(env, PositionManagerError::InvariantViolation);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PendingFees {
    pub funding_paid: i128,
    pub funding_received: i128,
    pub borrow: i128,
}

/// After open interest changed: show the new rate, and hand an empty
/// market's rounding residue back to LPs.
pub fn refresh_display(env: &Env, ledger: &mut Ledger, market: &mut Market) {
    let (side, rate) = payer(env, market);
    market.current_payer_side = side;
    market.current_payer_rate = rate;
    // A side with no positions has nothing in its sums. Written, not
    // asserted: a defect here must never block a close.
    for side in [&mut market.long, &mut market.short] {
        if side.size_open_interest == 0 {
            side.funding_snapshot_sum = 0;
            side.borrow_snapshot_sum = 0;
        }
    }
    if market.long.size_open_interest == 0 && market.short.size_open_interest == 0 {
        let owed = market.pending_receiver_funding;
        if owed > 0 {
            let released = ledger.release(env, Bucket::ReceiverFunding, owed);
            market.pending_receiver_funding =
                math::sub(env, market.pending_receiver_funding, released);
        }
    }
}

pub fn pending_fees(
    env: &Env,
    ledger: &Ledger,
    position: &Position,
    market: &Market,
) -> PendingFees {
    let (pays, receives) = indices(position.is_long, market);
    let paid = index_delta(env, pays, position.funding_paid_snapshot);
    let received = index_delta(env, receives, position.funding_earned_snapshot);
    PendingFees {
        funding_paid: math::index_value_ceil(env, position.size, paid),
        funding_received: math::index_value_floor(env, position.size, received),
        borrow: crate::borrow::calculate_pending(env, ledger, position),
    }
}

/// (the index this side pays on, the index it earns on)
fn indices(is_long: bool, market: &Market) -> (i128, i128) {
    if is_long {
        (market.long_pays_index, market.short_pays_index)
    } else {
        (market.short_pays_index, market.long_pays_index)
    }
}

pub fn index_delta(env: &Env, current: i128, snapshot: i128) -> i128 {
    let delta = math::sub(env, current, snapshot);
    if delta < 0 {
        panic_with_error!(env, PositionManagerError::InvariantViolation);
    }
    delta
}

/// Take a position's terms out of its side's snapshot sums. Call before a
/// settlement changes its size, risk units or snapshots (spec §6.13.1).
pub fn detach(env: &Env, position: &Position, market: &mut Market) {
    move_snapshot_terms(env, position, market, -1);
}

/// Put a position's terms into its side's snapshot sums, once its size, risk
/// units and snapshots are final.
pub fn attach(env: &Env, position: &Position, market: &mut Market) {
    move_snapshot_terms(env, position, market, 1);
}

fn move_snapshot_terms(env: &Env, position: &Position, market: &mut Market, sign: i128) {
    let funding = math::mul(env, position.size, position.funding_paid_snapshot);
    let borrow = math::mul(env, position.risk_units, position.borrow_index_snapshot);
    let side = market.side_mut(position.is_long);
    side.funding_snapshot_sum = math::add(env, side.funding_snapshot_sum, sign * funding);
    side.borrow_snapshot_sum = math::add(env, side.borrow_snapshot_sum, sign * borrow);
}

/// (funding, borrow) the side's positions have accrued and not yet paid,
/// from its totals and snapshot sums.
pub fn side_dues(env: &Env, ledger: &Ledger, market: &Market, is_long: bool) -> (i128, i128) {
    let side = market.side(is_long);
    let (pays, _) = indices(is_long, market);
    let accrued = |total: i128, index: i128, snapshot_sum: i128| {
        core::cmp::max(math::sub(env, math::mul(env, total, index), snapshot_sum), 0)
            / INDEX_PRECISION
    };
    (
        accrued(side.size_open_interest, pays, side.funding_snapshot_sum),
        accrued(side.risk_units, ledger.borrow_index, side.borrow_snapshot_sum),
    )
}

pub fn snapshot_funding_indices(position: &mut Position, market: &Market) {
    let (pays, receives) = indices(position.is_long, market);
    position.funding_paid_snapshot = pays;
    position.funding_earned_snapshot = receives;
}

#[cfg(feature = "testutils")]
pub fn preview_pending_fees(
    env: &Env,
    ledger: &Ledger,
    position: &Position,
    market: &Market,
    now: u64,
) -> PendingFees {
    let mut ledger_copy = ledger.clone();
    let mut market_copy = market.clone();
    crate::borrow::accrue(env, &mut ledger_copy, None, now);
    accrue(
        env,
        &mut ledger_copy,
        &position.market,
        None,
        &mut market_copy,
        now,
    );
    pending_fees(env, &ledger_copy, position, &market_copy)
}
