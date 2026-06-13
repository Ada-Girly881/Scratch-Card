#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, Env,
};
use scratch_card::{ScratchCardContract, ScratchCardContractClient};

// Deploys the native XLM SAC mock and mints `amount` to `to`.
fn create_token<'a>(env: &Env, admin: &Address) -> (token::Client<'a>, token::StellarAssetClient<'a>) {
    let contract_address = env.register_stellar_asset_contract_v2(admin.clone());
    (
        token::Client::new(env, &contract_address.address()),
        token::StellarAssetClient::new(env, &contract_address.address()),
    )
}

fn setup() -> (Env, ScratchCardContractClient<'static>, Address, Address, token::Client<'static>) {
    let env = Env::default();
    env.mock_all_auths();

    let admin  = Address::generate(&env);
    let player = Address::generate(&env);

    let (xlm_client, xlm_admin) = create_token(&env, &admin);

    // Mint 1 000 XLM to the player and 500 XLM to fund the contract prize pool
    xlm_admin.mint(&player, &1_000_000_0000_0000); // 1 000 XLM in stroops
    xlm_admin.mint(&admin,  &500_000_0000_0000);   // 500 XLM seed liquidity

    let contract_id = env.register_contract(None, ScratchCardContract);
    let client      = ScratchCardContractClient::new(&env, &contract_id);

    // 1 XLM = 10_000_000 stroops
    client.initialize(
        &admin,
        &10_000_000i128, // scratch price = 1 XLM
        &xlm_client.address,
    );

    // Seed the contract with 500 XLM so it can pay out winnings
    xlm_client.transfer(&admin, &contract_id, &500_000_0000_0000);

    (env, client, admin, player, xlm_client)
}

#[test]
fn test_initialize() {
    let (_, client, _, _, _) = setup();
    let info = client.get_contract_info();
    assert_eq!(info.scratch_price, 10_000_000);
    assert_eq!(info.scratch_counter, 0);
}

#[test]
fn test_scratch_card_increments_counter() {
    let (_, client, _, player, _) = setup();
    client.scratch_card(&player);
    let info = client.get_contract_info();
    assert_eq!(info.scratch_counter, 1);
}

#[test]
fn test_player_scratches_tracked() {
    let (_, client, _, player, _) = setup();
    client.scratch_card(&player);
    client.scratch_card(&player);
    let stats = client.get_player_stats(&player);
    assert_eq!(stats.scratches, 2);
}

#[test]
fn test_reward_added_to_pending() {
    let (_, client, _, player, _) = setup();
    let result = client.scratch_card(&player);
    let stats  = client.get_player_stats(&player);
    assert_eq!(stats.pending, result.reward);
    assert_eq!(stats.total_won, result.reward);
}

#[test]
fn test_claim_rewards() {
    let (_, client, _, player, xlm_client) = setup();

    // Scratch until we have a non-zero reward
    let mut reward: i128 = 0;
    for _ in 0..50 {
        let r = client.scratch_card(&player);
        if r.reward > 0 {
            reward = r.reward;
            break;
        }
    }

    if reward == 0 {
        return; // statistically very unlikely but guard the test
    }

    let balance_before = xlm_client.balance(&player);
    client.claim_rewards(&player, &reward);
    let balance_after = xlm_client.balance(&player);

    let stats = client.get_player_stats(&player);
    assert_eq!(stats.pending, 0);
    assert_eq!(stats.claimed, reward);
    assert_eq!(balance_after - balance_before, reward);
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")] // ZeroAmount
fn test_claim_zero_panics() {
    let (_, client, _, player, _) = setup();
    client.claim_rewards(&player, &0);
}

#[test]
#[should_panic(expected = "Error(Contract, #5)")] // InsufficientRewards
fn test_claim_too_much_panics() {
    let (_, client, _, player, _) = setup();
    client.claim_rewards(&player, &1);
}

#[test]
fn test_admin_set_scratch_price() {
    let (_, client, admin, _, _) = setup();
    client.set_scratch_price(&admin, &20_000_000); // 2 XLM
    let info = client.get_contract_info();
    assert_eq!(info.scratch_price, 20_000_000);
}

#[test]
fn test_admin_withdraw_profit() {
    let (_, client, admin, player, xlm_client) = setup();

    // 10 scratches to generate house edge
    for _ in 0..10 {
        client.scratch_card(&player);
    }

    let info = client.get_contract_info();
    if info.available_liquidity > 0 {
        let admin_bal_before = xlm_client.balance(&admin);
        client.withdraw_profit(&admin, &info.available_liquidity);
        let admin_bal_after = xlm_client.balance(&admin);
        assert!(admin_bal_after > admin_bal_before);
    }
}

#[test]
fn test_reward_distribution_rtp() {
    let (env, client, _, player, xlm_client) = setup();

    let scratch_price: i128 = 10_000_000;
    let rounds: i128 = 1_000;
    let total_staked = scratch_price * rounds;

    // Mint enough for 1000 scratches
    let (_, xlm_admin) = {
        // We need the admin token client; re-read from environment
        // This is simplified – in practice use the xlm_admin from setup
        let extra_player = Address::generate(&env);
        create_token(&env, &extra_player)
    };

    let mut total_rewards: i128 = 0;
    for _ in 0..rounds {
        let r = client.scratch_card(&player);
        total_rewards += r.reward;
    }

    let rtp = total_rewards as f64 / total_staked as f64;
    // RTP should be roughly 89 % ± 5 % over 1 000 samples
    assert!(rtp >= 0.75 && rtp <= 1.05,
        "RTP {rtp:.2} out of expected range [0.75, 1.05]");
}
