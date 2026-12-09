//! Regression tests for the pre-soft-launch review.
//!
//! Each test reproduces an attack the review found and asserts it no longer
//! pays or no longer works.

mod common;

use common::{World, PRICE};
use shared::{defaults, ActionOutcome, RequestRouterClient, SettlementStatus};
use soroban_sdk::{testutils::Address as _, Address};

const USD: i128 = 1_0000000;

/// D-7 — a withdrawal of any size pays whoever resolves it. Before the reward
/// was prepaid, a one-share withdrawal paid nothing and each still needed its
/// own resolve transaction, so dust could bury the queue for free.
#[test]
fn dust_withdrawals_pay_the_resolver() {
    let w = World::new();
    let router = RequestRouterClient::new(&w.env, &w.router);
    let attacker = Address::generate(&w.env);
    let reward = defaults::global_config().keeper_rewards.lp_resolve;

    w.mint(&attacker, 500 * USD);
    router.request_deposit(&attacker, &(500 * USD));
    w.observe(defaults::LP_REQUEST_DELAY_LOCAL, PRICE);
    assert_eq!(router.resolve_next(&w.keeper).status, SettlementStatus::Settled);

    assert!(
        router.try_request_withdrawal(&attacker, &1).is_err(),
        "no prepaid reward, no request"
    );
    w.mint(&attacker, 10 * reward);
    for _ in 0..10 {
        router.request_withdrawal(&attacker, &1);
    }
    w.observe(defaults::LP_REQUEST_DELAY_LOCAL, PRICE);
    let before = w.balance(&w.keeper);
    for _ in 0..10 {
        assert_eq!(router.resolve_next(&w.keeper).reward, reward);
    }
    assert_eq!(w.balance(&w.keeper) - before, 10 * reward);
}

/// An emergency cut must stay cut. Before an instant change cleared the
/// pending proposal, anyone could apply the older, looser proposal once its
/// timelock passed and restore the limits the cut had just lowered.
#[test]
fn an_instant_cut_cancels_the_pending_proposal_it_would_be_undone_by() {
    let w = World::new();
    let gov = w.gov();
    let anyone = Address::generate(&w.env);
    let current = w.client().get_market(&w.market).config;

    // A fee change goes through the timelock and carries today's caps.
    let mut fee_change = current.clone();
    fee_change.close_pnl_fee_bps += 100;
    gov.propose_market_config(&w.admin, &w.market, &fee_change);

    // Incident: the caps are cut at once.
    let mut cut = current.clone();
    cut.max_long_size_open_interest = current.max_long_size_open_interest / 10;
    gov.propose_market_config(&w.admin, &w.market, &cut);
    assert_eq!(w.client().get_market(&w.market).config, cut);

    w.wait(defaults::global_config().config_timelock_seconds + 1);
    assert!(gov.try_apply_market_config(&anyone, &w.market).is_err());
    assert_eq!(w.client().get_market(&w.market).config, cut, "the cut stands");
}

/// A full side refuses new orders when they are submitted. Before, the cap
/// was only checked at settlement, so an account holding the cap made every
/// other trader's open fail there and pay the keeper reward.
#[test]
fn an_order_that_cannot_fit_under_the_cap_is_refused_at_submission() {
    let w = World::new();
    let c = w.client();
    let squatter = Address::generate(&w.env);
    let victim = Address::generate(&w.env);
    w.mint(&squatter, 10_000 * USD);
    w.mint(&victim, 10_000 * USD);

    let mut config = c.get_market(&w.market).config;
    config.max_long_size_open_interest = 1_500 * USD;
    w.gov().propose_market_config(&w.admin, &w.market, &config);

    let mut fill = w.request(500 * USD, 0, 120);
    fill.size = 1_500 * USD;
    let id = c.create_market_open(&squatter, &w.market, &fill);
    w.observe(10, PRICE);
    assert_eq!(c.settle_market_open(&w.keeper, &id), ActionOutcome::Executed);

    let before = w.balance(&victim);
    let order = w.request(100 * USD, 0, 120);
    assert!(c.try_create_market_open(&victim, &w.market, &order).is_err());
    assert_eq!(w.balance(&victim), before, "nothing was escrowed or charged");
}

/// T-09 — a trader cannot settle their own order and so pick the price that
/// fills it. Exits fall back to anyone after the grace period, so leaving a
/// position never depends on the keeper being up.
#[test]
fn only_a_keeper_settles_orders_until_an_exit_has_waited_out_the_grace_period() {
    let w = World::new();
    let c = w.client();
    let grace = shared::constants::KEEPER_GRACE_SECONDS;

    let open = c.create_market_open(&w.trader, &w.market, &w.request(100 * USD, 0, 120));
    w.observe(10, PRICE);
    assert!(c.try_settle_market_open(&w.trader, &open).is_err(), "not a keeper");
    assert_eq!(c.settle_market_open(&w.keeper, &open), ActionOutcome::Executed);

    let close = c.create_close(&1, &0);
    w.observe(61, PRICE);
    assert!(c.try_settle_close(&w.trader, &close).is_err(), "still the keeper's");
    assert!(c.try_cancel_mutation(&1).is_err(), "and not yet cancellable");

    // The keeper never shows up.
    w.observe(grace, PRICE);
    assert_eq!(c.settle_close(&w.trader, &close), ActionOutcome::Executed);
}

/// K-6 — a decrease or close nobody settled no longer holds the position's
/// slot forever: after the grace period its owner cancels it and may submit
/// another.
#[test]
fn an_unsettled_exit_can_be_cancelled_by_its_owner_after_the_grace_period() {
    let w = World::new();
    let c = w.client();
    let open = c.create_market_open(&w.trader, &w.market, &w.request(100 * USD, 0, 120));
    w.observe(10, PRICE);
    c.settle_market_open(&w.keeper, &open);

    let stuck = c.create_close(&1, &0);
    assert!(c.try_create_close(&1, &0).is_err(), "one pending exit per position");
    w.observe(10 + shared::constants::KEEPER_GRACE_SECONDS, PRICE);
    c.cancel_mutation(&1);
    assert!(c.try_get_pending_action(&stuck).is_err(), "the action is gone");
    c.create_close(&1, &0);
}
