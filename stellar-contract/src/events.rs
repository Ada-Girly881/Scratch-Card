use soroban_sdk::{symbol_short, Address, Env, Symbol};

const SCRATCH_RESOLVED: Symbol = symbol_short!("RESOLVED");
const REWARDS_CLAIMED:  Symbol = symbol_short!("CLAIMED");
const PRICE_UPDATED:    Symbol = symbol_short!("PRICEUPD");

pub fn emit_scratch_resolved(
    env: &Env,
    player: &Address,
    scratch_id: u64,
    reward: i128,
    random_word: u64,
) {
    // Topics: (event_name, player)   Data: (scratch_id, reward, random_word)
    env.events()
        .publish((SCRATCH_RESOLVED, player.clone()), (scratch_id, reward, random_word));
}

pub fn emit_rewards_claimed(env: &Env, player: &Address, amount: i128) {
    env.events()
        .publish((REWARDS_CLAIMED, player.clone()), amount);
}

pub fn emit_price_updated(env: &Env, old_price: i128, new_price: i128) {
    env.events()
        .publish((PRICE_UPDATED,), (old_price, new_price));
}
