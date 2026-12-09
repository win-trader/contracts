use super::EventHeader;
use shared::PayerSide;
use soroban_sdk::{contractevent, Address, Env, Symbol};

#[contractevent(topics = ["fundchk"], data_format = "map")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FundingCheckpoint {
    #[topic]
    pub market: Symbol,
    pub header: EventHeader,
    pub payer_side: PayerSide,
    pub index_delta: i128,
    pub receiver_owed: i128,
    pub elapsed: u64,
}

pub fn emit_funding_checkpoint(
    env: &Env,
    market: &Symbol,
    actor: &Address,
    payer_side: PayerSide,
    index_delta: i128,
    receiver_owed: i128,
    elapsed: u64,
) {
    FundingCheckpoint {
        market: market.clone(),
        header: super::header(env, market, actor),
        payer_side,
        index_delta,
        receiver_owed,
        elapsed,
    }
    .publish(env);
}
