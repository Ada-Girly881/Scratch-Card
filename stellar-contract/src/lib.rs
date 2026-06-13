#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, BytesN, Env};

mod errors;
mod events;
mod rewards;
mod storage;

pub use errors::ContractError;
pub use storage::{Config, DataKey, PlayerData};

// ─── Public return types ──────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub struct ScratchResult {
    pub scratch_id:  u64,
    pub reward:      i128, // in stroops
    pub random_word: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct PlayerStats {
    pub pending:   i128,
    pub claimed:   i128,
    pub total_won: i128,
    pub scratches: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct ContractInfo {
    pub scratch_price:       i128,
    pub scratch_counter:     u64,
    pub total_pending:       i128,
    pub xlm_balance:         i128,
    pub available_liquidity: i128,
}

// ─── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct ScratchCardContract;

#[contractimpl]
impl ScratchCardContract {
    // ── Deployment ────────────────────────────────────────────────────────────

    /// Deploy and configure the contract.
    ///
    /// `scratch_price` is in stroops (1 XLM = 10 000 000 stroops).
    /// `xlm_token` is the Stellar Asset Contract address for XLM on the target
    /// network (pass the native SAC address).
    pub fn initialize(
        env: Env,
        admin: Address,
        scratch_price: i128,
        xlm_token: Address,
    ) -> Result<(), ContractError> {
        if storage::is_initialized(&env) {
            return Err(ContractError::AlreadyInitialized);
        }
        if scratch_price <= 0 {
            return Err(ContractError::InvalidPrice);
        }

        storage::set_admin(&env, &admin);
        storage::set_config(&env, &Config { scratch_price, scratch_counter: 0 });
        storage::set_xlm_token(&env, &xlm_token);
        storage::set_total_pending(&env, 0);
        storage::set_initialized(&env);

        Ok(())
    }

    // ── Game actions ──────────────────────────────────────────────────────────

    /// Buy and immediately resolve one scratch card.
    ///
    /// The player authorises a sub-invocation of `token.transfer(player →
    /// contract, price)` via Stellar's auth framework.  Result is returned
    /// in the same transaction – no reactive oracle required.
    ///
    /// Fee per call: ~100-400 stroops (< 0.00005 XLM) on Stellar Mainnet.
    pub fn scratch_card(env: Env, player: Address) -> Result<ScratchResult, ContractError> {
        if !storage::is_initialized(&env) {
            return Err(ContractError::NotInitialized);
        }

        player.require_auth();
        storage::bump_instance(&env);

        // ── 1. Read all state in minimal round-trips ──────────────────────────
        let mut cfg          = storage::get_config(&env);
        let mut total_pending = storage::get_total_pending(&env);
        let xlm_token        = storage::get_xlm_token(&env);
        let token_client     = token::Client::new(&env, &xlm_token);
        let mut player_data  = storage::get_player_data(&env, &player);

        // ── 2. Collect payment ────────────────────────────────────────────────
        token_client.transfer(&player, &env.current_contract_address(), &cfg.scratch_price);

        // ── 3. Increment scratch counter and player nonce ─────────────────────
        cfg.scratch_counter += 1;
        player_data.nonce   += 1;
        let scratch_id = cfg.scratch_counter;
        let nonce      = player_data.nonce;

        // ── 4. Compute randomness and reward ──────────────────────────────────
        let random_word  = rewards::generate_random(&env, scratch_id, nonce);
        let raw_reward   = rewards::calculate_reward(cfg.scratch_price, random_word);

        // ── 5. Cap reward to available contract liquidity ─────────────────────
        // After receiving the price, contract balance has already increased.
        let contract_balance = token_client.balance(&env.current_contract_address());
        let available = if contract_balance > total_pending {
            contract_balance - total_pending
        } else {
            0
        };
        let actual_reward = if raw_reward > available { available } else { raw_reward };

        // ── 6. Update all state in minimal writes ─────────────────────────────
        player_data.pending    += actual_reward;
        player_data.total_won  += actual_reward;
        player_data.scratches  += 1;
        total_pending          += actual_reward;

        // Two persistent writes total per tx:
        //   - set_player_data  (one persistent write)
        //   - set_config       (one instance write)
        //   - set_total_pending (one instance write)
        storage::set_player_data(&env, &player, &player_data);
        storage::set_config(&env, &cfg);
        storage::set_total_pending(&env, total_pending);

        events::emit_scratch_resolved(&env, &player, scratch_id, actual_reward, random_word);

        Ok(ScratchResult {
            scratch_id,
            reward: actual_reward,
            random_word,
        })
    }

    /// Withdraw `amount` stroops of pending winnings.
    ///
    /// Follows check-effects-interactions to prevent reentrancy.
    pub fn claim_rewards(
        env: Env,
        player: Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        if !storage::is_initialized(&env) {
            return Err(ContractError::NotInitialized);
        }

        player.require_auth();
        storage::bump_instance(&env);

        if amount <= 0 {
            return Err(ContractError::ZeroAmount);
        }

        let mut player_data = storage::get_player_data(&env, &player);
        if amount > player_data.pending {
            return Err(ContractError::InsufficientRewards);
        }

        // Effects first (reentrancy guard)
        player_data.pending  -= amount;
        player_data.claimed  += amount;
        storage::set_player_data(&env, &player, &player_data);
        storage::set_total_pending(&env, storage::get_total_pending(&env) - amount);

        // Interaction last
        let xlm_token = storage::get_xlm_token(&env);
        token::Client::new(&env, &xlm_token).transfer(
            &env.current_contract_address(),
            &player,
            &amount,
        );

        events::emit_rewards_claimed(&env, &player, amount);
        Ok(())
    }

    // ── View functions ────────────────────────────────────────────────────────

    pub fn get_player_stats(env: Env, player: Address) -> PlayerStats {
        let d = storage::get_player_data(&env, &player);
        PlayerStats {
            pending:   d.pending,
            claimed:   d.claimed,
            total_won: d.total_won,
            scratches: d.scratches,
        }
    }

    pub fn get_contract_info(env: Env) -> Result<ContractInfo, ContractError> {
        if !storage::is_initialized(&env) {
            return Err(ContractError::NotInitialized);
        }

        let cfg           = storage::get_config(&env);
        let total_pending = storage::get_total_pending(&env);
        let xlm_token     = storage::get_xlm_token(&env);
        let xlm_balance   =
            token::Client::new(&env, &xlm_token).balance(&env.current_contract_address());
        let available_liquidity = if xlm_balance > total_pending {
            xlm_balance - total_pending
        } else {
            0
        };

        Ok(ContractInfo {
            scratch_price: cfg.scratch_price,
            scratch_counter: cfg.scratch_counter,
            total_pending,
            xlm_balance,
            available_liquidity,
        })
    }

    // ── Admin functions ───────────────────────────────────────────────────────

    pub fn set_scratch_price(env: Env, new_price: i128) -> Result<(), ContractError> {
        if !storage::is_initialized(&env) {
            return Err(ContractError::NotInitialized);
        }
        let admin = storage::get_admin(&env);
        admin.require_auth();

        if new_price <= 0 {
            return Err(ContractError::InvalidPrice);
        }

        let mut cfg = storage::get_config(&env);
        let old     = cfg.scratch_price;
        cfg.scratch_price = new_price;
        storage::set_config(&env, &cfg);

        events::emit_price_updated(&env, old, new_price);
        Ok(())
    }

    /// Withdraw house profit (contract balance minus total pending rewards).
    pub fn withdraw_profit(env: Env, amount: i128) -> Result<(), ContractError> {
        if !storage::is_initialized(&env) {
            return Err(ContractError::NotInitialized);
        }
        let admin = storage::get_admin(&env);
        admin.require_auth();

        if amount <= 0 {
            return Err(ContractError::ZeroAmount);
        }

        let xlm_token    = storage::get_xlm_token(&env);
        let token_client = token::Client::new(&env, &xlm_token);
        let balance      = token_client.balance(&env.current_contract_address());
        let total_pending = storage::get_total_pending(&env);

        let available = if balance > total_pending { balance - total_pending } else { 0 };
        if amount > available {
            return Err(ContractError::InsufficientLiquidity);
        }

        token_client.transfer(&env.current_contract_address(), &admin, &amount);
        Ok(())
    }

    /// Withdraw all available profit in one call.
    pub fn withdraw_all_profit(env: Env) -> Result<i128, ContractError> {
        if !storage::is_initialized(&env) {
            return Err(ContractError::NotInitialized);
        }
        let admin = storage::get_admin(&env);
        admin.require_auth();

        let xlm_token    = storage::get_xlm_token(&env);
        let token_client = token::Client::new(&env, &xlm_token);
        let balance      = token_client.balance(&env.current_contract_address());
        let total_pending = storage::get_total_pending(&env);

        if balance <= total_pending {
            return Err(ContractError::InsufficientLiquidity);
        }

        let available = balance - total_pending;
        token_client.transfer(&env.current_contract_address(), &admin, &available);
        Ok(available)
    }

    /// Upgrade the contract WASM (admin-gated).
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) -> Result<(), ContractError> {
        if !storage::is_initialized(&env) {
            return Err(ContractError::NotInitialized);
        }
        let admin = storage::get_admin(&env);
        admin.require_auth();
        env.deployer().update_current_contract_wasm(new_wasm_hash);
        Ok(())
    }
}
