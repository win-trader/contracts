//! §9.3 and §9.4 — funding conservation on a **two-sided** book.
//!
//! The side with more open interest pays a rate per dollar of size; the
//! lighter side earns the same rate per dollar; LPs keep the difference. What
//! receivers are owed is recognised as a liability when it accrues, and that
//! is the part where a mistake is stuck money rather than wrong money.

mod spec_harness;

use spec_harness::*;

use shared::{defaults, ActionOutcome, PayerSide};
use soroban_sdk::{testutils::Address as _, Address};

/// A dominant long side and a lighter short side, so longs pay and shorts
/// receive. Returns (long position, short position, short owner).
fn two_sided(p: &Protocol) -> (u64, u64, Address) {
    let shorter = Address::generate(&p.env);
    p.mint(&shorter, usd(100_000));
    let long = p.open_position();
    let short = p.open(&shorter, false, usd(40_000), usd(3_000));
    (long, short, shorter)
}

/// §9.3 — "funding is a risk-balancing transfer, not protocol revenue. It
/// never invokes opening-fee, closing-fee, borrow-fee, or keeper
/// distribution."
#[test]
fn funding_moves_from_the_payer_side_to_the_receiver_side_and_nowhere_else() {
    let p = Protocol::new();
    let c = p.pm();
    let (long, short, _) = two_sided(&p);

    p.accrue(43_200, 3_600, FILL);

    let market = c.get_market(&p.market);
    assert_eq!(
        market.current_payer_side,
        PayerSide::Long,
        "§8.1 — the heavier side pays"
    );

    let payer = c.pending_fees(&long, &p.now());
    let receiver = c.pending_fees(&short, &p.now());

    assert!(
        payer.funding_paid > 0,
        "§9.3 — the payer owes"
    );
    assert_eq!(payer.funding_received, 0, "§9.3 — a payer earns no credit");
    assert!(receiver.funding_received > 0, "§9.3 — the receiver earns one");
    assert_eq!(receiver.funding_paid, 0);

    // "no uncollected payer amount is recorded as protocol revenue"
    assert_eq!(
        c.protocol_claimable_total(),
        0,
        "§9.3 — accrued funding is not revenue"
    );
    p.assert_conserved("with funding accrued both ways");
}

/// §9.4 — "once receiver-backed funding accrues, it is a senior explicit
/// liability", and the credits taken can never exceed it.
#[test]
fn receiver_credits_never_exceed_the_recognised_liability() {
    let p = Protocol::new();
    let c = p.pm();
    let (_, short, shorter) = two_sided(&p);
    // A second receiver, so the distribution divides across more than one.
    let other = Address::generate(&p.env);
    p.mint(&other, usd(100_000));
    let short_two = p.open(&other, false, usd(25_000), usd(2_000));

    for _ in 0..8 {
        p.accrue(3_600, 900, FILL);

        let market = c.get_market(&p.market);
        let recognised = market.pending_receiver_funding;
        assert!(recognised >= 0, "§9.4 — the liability never goes negative");
        assert_eq!(
            c.pending_receiver_funding_total(),
            recognised,
            "§9.4 — the global total is the sum of the per-market liabilities"
        );

        let taken = c.pending_fees(&short, &p.now()).funding_received
            + c.pending_fees(&short_two, &p.now()).funding_received;
        assert!(
            taken <= recognised,
            "§9.4 — sum(receiver credits taken) <= sum(receiver_liability_delta recognised); \
             took {taken} against {recognised}"
        );
    }

    let _ = shorter;
    p.assert_conserved("after eight hours of receiver accrual");
}

/// §9.4 — churn the receiving side hard while funding accrues, then settle a
/// receiver. It must close, and its credit must actually reach the payout.
#[test]
fn a_receiver_position_stays_settleable_after_the_receiving_side_churns() {
    let p = Protocol::new();
    let c = p.pm();
    let (_, short, shorter) = two_sided(&p);

    // Repeatedly move the receiving side's size while funding accrues, which
    // is exactly the sequence that invalidates a carried divisor.
    for round in 0..4 {
        p.accrue(1_800, 450, FILL);
        let extra = Address::generate(&p.env);
        p.mint(&extra, usd(100_000));
        let id = p.open(&extra, false, usd(8_000) + usd(round * 1_000), usd(1_500));
        p.accrue(1_800, 450, FILL);
        p.wait(defaults::MIN_POSITION_LIFETIME);
        let close = c.create_close(&id, &0);
        p.observe(6, FILL);
        assert_eq!(
            c.settle_close(&p.keeper, &close),
            ActionOutcome::Executed,
            "a receiver opened and closed mid-stream settles"
        );
    }

    p.accrue(3_600, 600, FILL);
    let credit = c.pending_fees(&short, &p.now()).funding_received;
    assert!(credit > 0, "the surviving receiver has earned a credit");

    let before = p.cash(&shorter);
    let stored = c.get_position(&short).stored_collateral;
    p.wait(defaults::MIN_POSITION_LIFETIME);
    let close = c.create_close(&short, &0);
    p.observe(6, FILL);
    let fees = c.pending_fees(&short, &p.now());
    assert_eq!(
        c.settle_close(&p.keeper, &close),
        ActionOutcome::Executed,
        "§9.4 — the receiver must remain settleable"
    );

    let paid = p.cash(&shorter) - before;
    assert!(
        paid > stored - fees.borrow - REWARD,
        "§9.4 — the earned credit reaches the payout rather than being stranded"
    );
    assert!(
        c.pending_receiver_funding_total() >= 0,
        "§9.4 — and the liability does not underflow as it is drawn down"
    );
    p.assert_conserved("after the churned receiver settled");
}

/// How often `update_indices` is called must not change what a trader owes
/// by more than rounding: each checkpoint floors the index once.
#[test]
fn checkpoint_frequency_does_not_change_what_is_owed() {
    let owed = |step: u64| {
        let p = Protocol::new();
        let (long, _, _) = two_sided(&p);
        p.accrue(7_200, step, FILL);
        let f = p.pm().pending_fees(&long, &p.now());
        (f.funding_paid, f.borrow)
    };

    let (funding_coarse, borrow_coarse) = owed(7_200);
    let (funding_fine, borrow_fine) = owed(300);

    assert!(
        funding_fine <= funding_coarse && funding_coarse - funding_fine <= 1,
        "twenty-four checkpoints owe what one does: {funding_fine} vs {funding_coarse}"
    );
    assert_eq!(borrow_fine, borrow_coarse, "§4.5 — the global borrow carry");
}

/// Both sides see the same rate per dollar of size, and what the heavier
/// side pays beyond the lighter side's earnings is LP revenue.
#[test]
fn both_sides_see_one_rate_and_lps_keep_the_surplus() {
    let p = Protocol::new();
    let c = p.pm();
    let (long, short, _) = two_sided(&p);
    c.update_indices(&p.keeper, &p.market);
    let equity_before = p.snapshot().cash_lp_equity;
    let owed_before = c.get_market(&p.market).pending_receiver_funding;
    let paid_before = c.pending_fees(&long, &p.now()).funding_paid;

    p.accrue(86_400, 3_600, FILL);
    let mut payer = c.pending_fees(&long, &p.now());
    payer.funding_paid -= paid_before;
    let receiver = c.pending_fees(&short, &p.now());
    let (long_size, short_size) = (c.get_position(&long).size, c.get_position(&short).size);
    assert!(long_size > short_size);

    // paid / long_size == received / short_size, up to rounding.
    let cross = payer.funding_paid * short_size - receiver.funding_received * long_size;
    assert!(cross.abs() <= long_size + short_size, "one rate: {cross}");

    // Only the receivers' share was set aside when it accrued.
    let owed = c.get_market(&p.market).pending_receiver_funding - owed_before;
    assert!(owed >= receiver.funding_received - owed_before);
    assert!(owed - receiver.funding_received <= 24);
    assert!(payer.funding_paid > owed, "the heavier side pays more than that");
    assert_eq!(p.snapshot().cash_lp_equity, equity_before - owed);
    p.assert_conserved("with a day of funding accrued");
}

/// When the lighter side becomes the heavier one, it starts paying, and a
/// position that both earned and paid settles for exactly the two amounts.
#[test]
fn the_paying_side_flips_with_open_interest() {
    let p = Protocol::new();
    let c = p.pm();
    let (_, short, shorter) = two_sided(&p);
    p.accrue(3_600, 3_600, FILL);

    // Shorts now outweigh longs.
    let big = Address::generate(&p.env);
    p.mint(&big, usd(1_000_000));
    p.open(&big, false, usd(400_000), usd(40_000));
    assert_eq!(c.get_market(&p.market).current_payer_side, PayerSide::Short);
    let earned = c.pending_fees(&short, &p.now()).funding_received;
    assert!(earned > 0);

    p.accrue(3_600, 3_600, FILL);
    let fees = c.pending_fees(&short, &p.now());
    assert_eq!(fees.funding_received, earned, "it stopped earning");
    assert!(fees.funding_paid > 0, "and started paying");

    let before = p.cash(&shorter);
    let stored = c.get_position(&short).stored_collateral;
    p.wait(defaults::MIN_POSITION_LIFETIME);
    let close = c.create_close(&short, &0);
    p.observe(6, FILL);
    let fees = c.pending_fees(&short, &p.now());
    assert_eq!(c.settle_close(&p.keeper, &close), ActionOutcome::Executed);
    assert_eq!(
        p.cash(&shorter) - before,
        stored + fees.funding_received - fees.funding_paid - fees.borrow - REWARD
    );
    p.assert_conserved("after the side that flipped settled");
}
