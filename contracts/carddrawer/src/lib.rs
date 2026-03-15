#![no_std]

use soroban_sdk::{contract, contractimpl, Env, Symbol, symbol_short};

#[contract]
pub struct CardDrawer;

#[contractimpl]
impl CardDrawer {

    pub fn draw(env: Env) -> u32 {
        let ledger = env.ledger().sequence();
        ledger % 52
    }

    pub fn get_card_name(_env: Env, card: u32) -> Symbol {

        let rank = card % 13;
        let suit = card / 13;

        match (rank, suit) {
            (0,0)=>symbol_short!("AH"),
            (1,0)=>symbol_short!("2H"),
            (2,0)=>symbol_short!("3H"),
            (3,0)=>symbol_short!("4H"),
            (4,0)=>symbol_short!("5H"),
            (5,0)=>symbol_short!("6H"),
            (6,0)=>symbol_short!("7H"),
            (7,0)=>symbol_short!("8H"),
            (8,0)=>symbol_short!("9H"),
            (9,0)=>symbol_short!("10H"),
            (10,0)=>symbol_short!("JH"),
            (11,0)=>symbol_short!("QH"),
            (12,0)=>symbol_short!("KH"),

            _ => symbol_short!("NA")
        }
    }
}