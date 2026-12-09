use crate::ledger::Ledger;
use shared::{Market, PayerSide};
use super::EventHeader;
use soroban_sdk::{contractevent, Address, Env, Symbol};

#[contractevent(topics = ["mktchk"], data_format = "map")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarketCheckpoint {
    #[topic]
    pub market: Symbol,
    pub header: EventHeader,
    pub long_pays_index: i128,
    pub short_pays_index: i128,
    pub current_payer_side: PayerSide,
    pub current_payer_rate: i128,
    pub borrow_index: i128,
    pub current_borrow_rate: i128,
    pub timestamp: u64,
}

pub fn emit_market_checkpoint(
    env: &Env,
    market_symbol: &Symbol,
    actor: &Address,
    market: &Market,
    ledger: &Ledger,
    timestamp: u64,
) {
    MarketCheckpoint {
        market: market_symbol.clone(),
        header: super::header(env, market_symbol, actor),
        long_pays_index: market.long_pays_index,
        short_pays_index: market.short_pays_index,
        current_payer_side: market.current_payer_side,
        current_payer_rate: market.current_payer_rate,
        borrow_index: ledger.borrow_index,
        current_borrow_rate: ledger.current_borrow_rate,
        timestamp,
    }
    .publish(env);
}
