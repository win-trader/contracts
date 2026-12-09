//! Spec §2.3 and §9.17 — what an LP share is worth.
//!
//! Every LP deposit and withdrawal is a trade against the LPs who stay, so a
//! share price that is wrong in *either* direction is a transfer. These tests
//! hold the contract's figure, which is built from side totals, against a
//! valuation that walks every position (`lp_oracle`), and check the property
//! that follows from it: settling a position does not move the price.
//! `invariants.rs` holds the same bounds across liquidations, ADL and the
//! hard cap.
//!
//! The attacks at the bottom are the ones that a one-sided price allowed.
//! They are kept as scenarios, but the two tests above them are the rule.

mod common;
mod lp_oracle;

use common::{World, PRICE};
use lp_oracle::{assert_snapshot_sums, assert_within_stated_bounds, rounding, Exact};
use shared::constants::{BPS, INDEX_PRECISION};
use shared::{defaults, ActionOutcome, RequestRouterClient, RiskState, SettlementStatus};
use soroban_sdk::{testutils::Address as _, Address};

const USD: i128 = 1_0000000;
const DAY: u64 = 86_400;

/// The contract's marked value, with every index brought to now first.
fn contract_nav(w: &World) -> i128 {
    w.client().update_indices(&w.keeper, &w.market);
    w.client().accounting_snapshot(&w.physical()).vault_nav
}

fn ids(last_id: u64) -> std::vec::Vec<u64> {
    (1..=last_id).collect()
}

/// The position-by-position value at `price`, as of now.
fn exact(w: &World, last_id: u64, price: i128) -> Exact {
    let c = w.client();
    c.update_indices(&w.keeper, &w.market);
    let equity = c.accounting_snapshot(&w.physical()).cash_lp_equity;
    lp_oracle::exact(&c, &w.market, equity, price, w.env.ledger().timestamp(), &ids(last_id))
}

fn assert_matches_the_walk(w: &World, last_id: u64, price: i128, at: &str) {
    assert_snapshot_sums(&w.client(), &w.market, &ids(last_id), at);
    let truth = exact(w, last_id, price);
    assert_within_stated_bounds(contract_nav(w), &truth, at);
}

fn open(w: &World, who: &Address, is_long: bool, size: i128, collateral: i128, price: i128) {
    let c = w.client();
    let mut request = w.request(collateral, 0, 120);
    request.is_long = is_long;
    request.size = size;
    let id = c.create_market_open(who, &w.market, &request);
    w.observe(10, price);
    assert_eq!(c.settle_market_open(&w.keeper, &id), ActionOutcome::Executed);
}

fn lp_in(w: &World, who: &Address, amount: i128, price: i128) {
    let router = RequestRouterClient::new(&w.env, &w.router);
    router.request_deposit(who, &amount);
    w.observe(defaults::LP_REQUEST_DELAY_LOCAL, price);
    assert_eq!(router.resolve_next(&w.keeper).status, SettlementStatus::Settled);
}

fn lp_out(w: &World, who: &Address, price: i128) {
    let router = RequestRouterClient::new(&w.env, &w.router);
    let shares = soroban_sdk::token::Client::new(&w.env, &w.vault).balance(who);
    router.request_withdrawal(who, &shares);
    w.observe(defaults::LP_REQUEST_DELAY_LOCAL, price);
    assert_eq!(router.resolve_next(&w.keeper).status, SettlementStatus::Settled);
}

fn close(w: &World, position_id: u64, price: i128) {
    let c = w.client();
    let id = c.create_close(&position_id, &0);
    w.observe(61, price);
    assert_eq!(c.settle_close(&w.keeper, &id), ActionOutcome::Executed);
}

fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *seed >> 33
}

/// §2.3 — on random books with both directions, entries at different prices,
/// partial decreases and hours of accrual, the side totals price a share as a
/// walk over every position does.
#[test]
fn the_contract_value_matches_a_walk_over_every_position() {
    for seed in 1..=10u64 {
        let w = World::new();
        let c = w.client();
        let trader = Address::generate(&w.env);
        w.mint(&trader, 1_000_000 * USD);
        let mut rng = seed;
        let mut price = PRICE;
        let mut last_id = 0u64;
        let mut live: std::vec::Vec<u64> = std::vec::Vec::new();

        for step in 0..36 {
            match next(&mut rng) % 6 {
                0 | 1 if live.len() < 8 => {
                    let size = (200 + next(&mut rng) as i128 % 1_800) * USD;
                    // 4x: stays clear of liquidation across the price band.
                    let collateral = size / 4 + USD;
                    open(&w, &trader, next(&mut rng).is_multiple_of(2), size, collateral, price);
                    last_id += 1;
                    live.push(last_id);
                }
                2 if !live.is_empty() => {
                    let i = next(&mut rng) as usize % live.len();
                    close(&w, live.remove(i), price);
                }
                3 if !live.is_empty() => {
                    let id = live[next(&mut rng) as usize % live.len()];
                    let size = c.get_position(&id).size;
                    if size >= 400 * USD {
                        w.observe(61, price);
                        let action = c.create_decrease(&id, &(size / 2), &0);
                        w.observe(61, price);
                        assert_eq!(c.settle_decrease(&w.keeper, &action), ActionOutcome::Executed);
                    }
                }
                4 => {
                    // Up to 2% a step, held within 8% of the start.
                    let step_bps = next(&mut rng) as i128 % 401 - 200;
                    let moved = price + price * step_bps / BPS;
                    price = moved.clamp(PRICE - PRICE * 8 / 100, PRICE + PRICE * 8 / 100);
                    w.observe(30, price);
                }
                _ => w.observe(600 + next(&mut rng) % (6 * 3_600), price),
            }
            assert_matches_the_walk(&w, last_id, price, &std::format!("seed {seed} step {step}"));
        }
    }
}

/// §2.3.2 case 1 — the one overstatement the side totals are allowed. A
/// position that has lost more than its own collateral is counted against a
/// healthy neighbour's, so the price is too high by its shortfall, and gives
/// that back when the position is liquidated.
#[test]
fn a_bankrupt_position_overstates_the_price_by_its_shortfall() {
    let w = World::new();
    let c = w.client();
    let trader = Address::generate(&w.env);
    w.mint(&trader, 10_000 * USD);
    open(&w, &trader, true, 1_000 * USD, 500 * USD, PRICE); // healthy
    open(&w, &trader, true, 1_000 * USD, 51 * USD, PRICE); // 20x

    // A 10% gap with nobody liquidating: each long is down $100.
    let gap = PRICE - PRICE / 10;
    w.observe(30, gap);

    let truth = exact(&w, 2, gap);
    let before = contract_nav(&w);
    assert!(truth.shortfall > 40 * USD, "the 20x long is past bankruptcy");
    // Never more than the shortfall, and less only by the protocol's cut of
    // the borrow the position cannot pay, which was never the LPs'.
    let overstated = before - truth.nav;
    assert!(
        overstated <= truth.shortfall + rounding(2)
            && overstated >= truth.shortfall - truth.shortfall / 1_000 - rounding(2),
        "overstated by {overstated} against a shortfall of {}",
        truth.shortfall,
    );

    c.liquidate_position(&w.keeper, &2);
    let after = contract_nav(&w);
    let reward = c.global_config().keeper_rewards.liquidation;
    let fell = before - after;
    assert!(
        fell >= truth.shortfall - truth.shortfall / 1_000 - rounding(2)
            && fell <= truth.shortfall + reward + rounding(2),
        "liquidation took {fell} off the price; the shortfall was {}",
        truth.shortfall,
    );
    assert_matches_the_walk(&w, 2, gap, "after the liquidation");
}

/// §2.3 — a side cannot hand over more than its collateral. With every
/// position on it past bankruptcy there is no neighbour to borrow from, so
/// the side totals and the walk agree and nothing is overstated.
#[test]
fn a_side_past_bankruptcy_as_a_whole_is_worth_its_collateral() {
    let w = World::new();
    let trader = Address::generate(&w.env);
    w.mint(&trader, 10_000 * USD);
    open(&w, &trader, true, 1_000 * USD, 51 * USD, PRICE); // 20x
    let gap = PRICE - PRICE / 10;
    w.observe(30, gap);

    let truth = exact(&w, 1, gap);
    let contract = contract_nav(&w);
    assert!(truth.shortfall > 40 * USD, "the long owes more than it holds");
    assert!(
        (contract - truth.nav).abs() <= rounding(1),
        "the side is counted at {} against {} collectible",
        contract,
        truth.nav,
    );
}

/// A long opened high and now losing, and a larger long opened low and now
/// winning: the side's gross profit is past the hard cap while its net is not.
/// Returns the world with the loser as position 1 and the winner as 2, at the
/// returned price, with the side still `Normal`.
fn winners_hidden_by_a_loser() -> (World, i128) {
    let w = World::new(); // $100,000 of LP equity: the hard cap is near $6,000
    let trader = Address::generate(&w.env);
    w.mint(&trader, 1_000_000 * USD);
    open(&w, &trader, true, 40_000 * USD, 40_000 * USD, PRICE); // 1x, survives the fall
    let low = PRICE / 2;
    w.observe(30, low);
    open(&w, &trader, true, 100_000 * USD, 20_000 * USD, low);
    let price = low + low / 10; // the winner is up $10,000, the loser down $18,000
    w.observe(30, price);
    w.client().prepare_lp_snapshot(&w.vault, &w.physical());
    assert_eq!(w.client().get_market(&w.market).long.risk_state, RiskState::Normal);
    (w, price)
}

/// §2.3.2 case 4 — the hard cap is decided on a side's net profit. Closing
/// the loser leaves the winner alone on the side, the cap latches, and LPs
/// now owe the winner less. The price rises by that haircut and by the
/// closing fee the net figure could not see, and by nothing else.
#[test]
fn a_hard_cap_latch_lifts_the_price_by_the_winners_haircut() {
    let (w, price) = winners_hidden_by_a_loser();
    let c = w.client();
    let action = c.create_close(&1, &0);
    w.observe(61, price);
    let before = exact(&w, 2, price);
    let nav_before = contract_nav(&w);
    assert_eq!(c.settle_close(&w.keeper, &action), ActionOutcome::Executed);

    let side = c.get_market(&w.market).long;
    assert_eq!(side.risk_state, RiskState::HardCap);
    let winner_profit = 10_000 * USD;
    let haircut =
        winner_profit - winner_profit * side.hard_cap_payout_factor / INDEX_PRECISION;
    let jump = contract_nav(&w) - nav_before;
    assert!(haircut > 1_000 * USD, "the cap bites: {haircut}");
    assert!(
        jump >= haircut - rounding(2) && jump <= haircut + before.mixed_side_fee + rounding(2),
        "the latch moved the price by {jump}; the haircut is {haircut} and the unseen fee {}",
        before.mixed_side_fee,
    );
    assert_matches_the_walk(&w, 2, price, "after the latch");
}

/// §2.3.2 case 4 — inside `HardCap` the payout factor is applied to the
/// side's net profit, so a loss the net has absorbed is haircut with it. The
/// price is below the walk by that amount, and by no more.
#[test]
fn a_side_in_hard_cap_is_priced_from_its_net_profit() {
    let (w, price) = winners_hidden_by_a_loser();
    let c = w.client();
    let trader = Address::generate(&w.env);
    w.mint(&trader, 100_000 * USD);
    open(&w, &trader, true, 20_000 * USD, 4_000 * USD, price); // 3: a loser to be
    close(&w, 1, price);
    let lower = price - price / 55;
    w.observe(30, lower);
    c.update_indices(&w.keeper, &w.market);
    c.prepare_lp_snapshot(&w.vault, &w.physical());
    assert_eq!(c.get_market(&w.market).long.risk_state, RiskState::HardCap);

    let truth = exact(&w, 3, lower);
    let contract = contract_nav(&w);
    assert!(truth.hard_cap_netting > 50 * USD, "netting {}", truth.hard_cap_netting);
    let below = truth.nav - contract;
    assert!(
        (below - truth.hard_cap_netting).abs() <= truth.mixed_side_fee + rounding(2),
        "priced {below} below the walk against a netting of {}",
        truth.hard_cap_netting,
    );
}

/// §7.17 — with a side in `HardCap` no figure prices a share (§2.3.2 case
/// 4), so a deposit fails and is refused like a withdrawal: the depositor
/// gets the escrow back, less the resolve reward.
#[test]
fn no_deposit_settles_while_a_side_is_in_the_hard_cap() {
    let (w, price) = winners_hidden_by_a_loser();
    let c = w.client();
    close(&w, 1, price);
    assert_eq!(c.get_market(&w.market).long.risk_state, RiskState::HardCap);

    let router = RequestRouterClient::new(&w.env, &w.router);
    let lp = Address::generate(&w.env);
    w.mint(&lp, 20_000 * USD);
    let start = w.balance(&lp);
    router.request_deposit(&lp, &(20_000 * USD));
    w.observe(defaults::LP_REQUEST_DELAY_LOCAL, price);
    assert_eq!(router.resolve_next(&w.keeper).status, SettlementStatus::Failed);
    assert_eq!(c.get_market(&w.market).long.risk_state, RiskState::HardCap);
    let reward = c.global_config().keeper_rewards.lp_resolve;
    assert_eq!(w.balance(&lp), start - reward);
    assert_eq!(soroban_sdk::token::Client::new(&w.env, &w.vault).balance(&lp), 0);
}

/// §9.17 — a decrease, a close and a liquidation of solvent positions move
/// value between labels the price already counted, so the price stays put.
#[test]
fn settling_a_solvent_position_does_not_move_the_share_price() {
    let w = World::new();
    let c = w.client();
    let trader = Address::generate(&w.env);
    w.mint(&trader, 100_000 * USD);
    // One entry price, so no side mixes winners with losers.
    open(&w, &trader, true, 2_000 * USD, 500 * USD, PRICE); // 1
    open(&w, &trader, true, 1_200 * USD, 300 * USD, PRICE); // 2
    open(&w, &trader, false, 1_500 * USD, 400 * USD, PRICE); // 3
    open(&w, &trader, false, 1_000 * USD, 70 * USD, PRICE); // 4: thin margin
    w.observe(2 * DAY, PRICE);
    let up = PRICE + PRICE / 20;
    w.observe(30, up);

    let unmoved = |before: i128, what: &str| {
        let after = contract_nav(&w);
        assert!(
            (after - before).abs() <= rounding(4),
            "{what} moved the price by {}",
            after - before,
        );
    };

    // A winning long, half closed: the profit and its closing fee were counted.
    let action = c.create_decrease(&1, &(1_000 * USD), &0);
    w.observe(61, up);
    let before = contract_nav(&w);
    assert_eq!(c.settle_decrease(&w.keeper, &action), ActionOutcome::Executed);
    unmoved(before, "a profitable decrease");

    // A winning long, closed.
    let action = c.create_close(&2, &0);
    w.observe(61, up);
    let before = contract_nav(&w);
    assert_eq!(c.settle_close(&w.keeper, &action), ActionOutcome::Executed);
    unmoved(before, "a profitable close");

    // A losing short, closed: its loss and accrued fees were counted.
    let action = c.create_close(&3, &0);
    w.observe(61, up);
    let before = contract_nav(&w);
    assert_eq!(c.settle_close(&w.keeper, &action), ActionOutcome::Executed);
    unmoved(before, "a losing close");

    // A short below maintenance but not bankrupt, liquidated.
    let truth = exact(&w, 4, up);
    assert_eq!(truth.shortfall, 0, "the thin short can still pay what it owes");
    let before = contract_nav(&w);
    c.liquidate_position(&w.keeper, &4);
    unmoved(before, "a solvent liquidation");
}

/// A trader's net result from an equal long and short held through a 10%
/// move, optionally with an LP deposit made while the losing leg is open.
fn hedged_pair_result(with_positions: bool, with_deposit: bool) -> i128 {
    let w = World::new();
    let c = w.client();
    let router = RequestRouterClient::new(&w.env, &w.router);
    let attacker = Address::generate(&w.env);
    let honest = Address::generate(&w.env);
    let start = 1_000_000 * USD;
    w.mint(&attacker, start);

    w.mint(&honest, 50_000 * USD);
    router.request_deposit(&honest, &(50_000 * USD));
    w.observe(defaults::LP_REQUEST_DELAY_LOCAL, PRICE);
    assert_eq!(router.resolve_next(&w.keeper).status, SettlementStatus::Settled);

    if with_positions {
        for is_long in [true, false] {
            let mut request = w.request(10_000 * USD, 0, 120);
            request.is_long = is_long;
            request.size = 50_000 * USD;
            let id = c.create_market_open(&attacker, &w.market, &request);
            w.observe(10, PRICE);
            assert_eq!(c.settle_market_open(&w.keeper, &id), ActionOutcome::Executed);
        }
    }
    // The long wins and the short loses the same amount.
    let up = PRICE + PRICE / 10;
    w.observe(100, up);

    if with_deposit {
        router.request_deposit(&attacker, &(100_000 * USD));
        w.observe(defaults::LP_REQUEST_DELAY_LOCAL, up);
        assert_eq!(router.resolve_next(&w.keeper).status, SettlementStatus::Settled);
    }
    if with_positions {
        for position_id in [1u64, 2u64] {
            let id = c.create_close(&position_id, &0);
            w.observe(61, up);
            assert_eq!(c.settle_close(&w.keeper, &id), ActionOutcome::Executed);
        }
    }
    if with_deposit {
        let shares = soroban_sdk::token::Client::new(&w.env, &w.vault).balance(&attacker);
        router.request_withdrawal(&attacker, &shares);
        w.observe(defaults::LP_REQUEST_DELAY_LOCAL, up);
        assert_eq!(router.resolve_next(&w.keeper).status, SettlementStatus::Settled);
    }
    w.balance(&attacker) - start
}

/// T-g — an unrealized trader loss cannot be bought at a discount. With a
/// price that ignored losing sides, the pair plus a deposit netted about
/// +$1,700 here; the deposit now adds nothing to the pair's own result.
#[test]
fn a_hedged_pair_does_not_cheapen_a_deposit() {
    let pair_and_deposit = hedged_pair_result(true, true);
    let pair_only = hedged_pair_result(true, false);
    let deposit_only = hedged_pair_result(false, true);
    // What the deposit earns on top of the pair: LP fees on the attacker's own
    // closes at most, never the losing leg's loss.
    let edge = pair_and_deposit - pair_only - deposit_only;
    assert!(edge.abs() < USD, "deposit edge {edge}");
    assert!(pair_and_deposit < 0, "the round trip costs fees: {pair_and_deposit}");
}

/// T-g — another LP cannot make a withdrawal cheap. An equal long and short
/// held through a price move leaves the pool's value where it was, so the LP
/// who leaves while the pair is open is paid what they would be paid after
/// it closed.
#[test]
fn a_hedged_pair_does_not_cheapen_another_lps_withdrawal() {
    fn run(pair_open_during_withdrawal: bool) -> (i128, i128) {
        let w = World::new();
        let (attacker, victim, seed) = (
            Address::generate(&w.env),
            Address::generate(&w.env),
            Address::generate(&w.env),
        );
        let start = 1_000_000 * USD;
        w.mint(&attacker, start);
        w.mint(&victim, start);
        w.mint(&seed, 1_000 * USD);
        lp_in(&w, &seed, 1_000 * USD, PRICE);
        lp_in(&w, &victim, 100_000 * USD, PRICE);
        lp_in(&w, &attacker, 100_000 * USD, PRICE);
        open(&w, &attacker, true, 50_000 * USD, 10_000 * USD, PRICE);
        open(&w, &attacker, false, 50_000 * USD, 10_000 * USD, PRICE);
        let up = PRICE + PRICE / 10;
        w.observe(100, up);
        if pair_open_during_withdrawal {
            lp_out(&w, &victim, up);
        }
        close(&w, 1, up);
        close(&w, 2, up);
        if !pair_open_during_withdrawal {
            lp_out(&w, &victim, up);
        }
        lp_out(&w, &attacker, up);
        (w.balance(&victim) - start, w.balance(&attacker) - start)
    }
    let (victim_during, attacker_during) = run(true);
    let (victim_after, attacker_after) = run(false);
    // With a price that ignored the losing leg this was -$1,661 against
    // +$149. What is left is the fees of the minutes between the two
    // withdrawals, which the LP who stays for them earns.
    assert!(
        (victim_during - victim_after).abs() < USD,
        "the withdrawing LP got {victim_during} with the pair open and {victim_after} after it",
    );
    assert!(
        (attacker_during - attacker_after).abs() < USD,
        "the pair paid its owner {attacker_during} against {attacker_after}",
    );
}

/// T-g — a fee payer cannot take back its own fees by depositing just before
/// they are collected. Funding and borrow are in the price as they accrue.
#[test]
fn a_deposit_timed_before_a_close_recoups_none_of_the_fees() {
    fn run(with_position: bool, with_deposit: bool) -> i128 {
        let w = World::new();
        let (attacker, honest) = (Address::generate(&w.env), Address::generate(&w.env));
        let start = 10_000_000 * USD;
        w.mint(&attacker, start);
        w.mint(&honest, 50_000 * USD);
        lp_in(&w, &honest, 50_000 * USD, PRICE);
        if with_position {
            open(&w, &attacker, true, 50_000 * USD, 10_000 * USD, PRICE);
        }
        for _ in 0..8 {
            w.observe(DAY, PRICE);
        }
        if with_deposit {
            lp_in(&w, &attacker, 1_000_000 * USD, PRICE);
        }
        if with_position {
            close(&w, 1, PRICE);
        }
        if with_deposit {
            lp_out(&w, &attacker, PRICE);
        }
        w.balance(&attacker) - start
    }
    let position_only = run(true, false);
    let deposit_only = run(false, true);
    let both = run(true, true);
    assert!(position_only < -1_000 * USD, "eight days of fees are material");
    // With accrued fees left out of the price the deposit took back $2,862
    // of the position's $3,302. It now earns its share of the minutes it was
    // in the pool and nothing of the eight days before.
    assert!(
        (both - (position_only + deposit_only)).abs() < USD,
        "fees {position_only}, deposit alone {deposit_only}, together {both}",
    );
}
