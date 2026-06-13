use soroban_sdk::{contracttype, Address, Env};

// ─── Storage keys ────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    // Instance storage – shared across all calls; cached by the host after
    // first read within a tx. Touching these costs one ledger-read per tx.
    Initialized,
    Admin,
    Config,       // packed: scratch_price + scratch_counter
    TotalPending,
    XlmToken,

    // Persistent storage – one entry per player.  All five player fields are
    // packed into a single PlayerData struct so each scratch/claim does exactly
    // ONE persistent read + ONE persistent write regardless of field count.
    Player(Address),
}

// ─── Structs ─────────────────────────────────────────────────────────────────

/// Packed contract configuration stored in instance (cheap reads).
#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub scratch_price:   i128,
    pub scratch_counter: u64,
}

/// All per-player state packed into a single persistent entry (one r/w per tx).
#[contracttype]
#[derive(Clone, Default)]
pub struct PlayerData {
    pub pending:   i128,
    pub claimed:   i128,
    pub total_won: i128,
    pub scratches: u64,
    pub nonce:     u64,
}

// ─── TTL constants ───────────────────────────────────────────────────────────

// ~200 days in ledgers (1 ledger ≈ 5 s → 17 280 ledgers/day)
const INSTANCE_TTL_EXTEND: u32 = 3_456_000;
const INSTANCE_TTL_THRESHOLD: u32 = 1_728_000; // 100 days

// ~365 days for player data so active players never expire
const PLAYER_TTL_EXTEND: u32 = 6_307_200;
const PLAYER_TTL_THRESHOLD: u32 = 3_153_600; // 183 days

// ─── Instance helpers ─────────────────────────────────────────────────────────

pub fn is_initialized(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Initialized)
}

pub fn set_initialized(env: &Env) {
    env.storage().instance().set(&DataKey::Initialized, &true);
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND);
}

pub fn get_admin(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::Admin).unwrap()
}

pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
}

pub fn get_config(env: &Env) -> Config {
    env.storage()
        .instance()
        .get(&DataKey::Config)
        .unwrap_or(Config {
            scratch_price:   10_000_000, // 1 XLM default
            scratch_counter: 0,
        })
}

pub fn set_config(env: &Env, config: &Config) {
    env.storage().instance().set(&DataKey::Config, config);
}

pub fn get_total_pending(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::TotalPending)
        .unwrap_or(0)
}

pub fn set_total_pending(env: &Env, total: i128) {
    env.storage().instance().set(&DataKey::TotalPending, &total);
}

pub fn get_xlm_token(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::XlmToken).unwrap()
}

pub fn set_xlm_token(env: &Env, token: &Address) {
    env.storage().instance().set(&DataKey::XlmToken, token);
}

/// Extend instance TTL on every mutating call so the contract never expires.
pub fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND);
}

// ─── Persistent player helpers ────────────────────────────────────────────────

pub fn get_player_data(env: &Env, player: &Address) -> PlayerData {
    env.storage()
        .persistent()
        .get(&DataKey::Player(player.clone()))
        .unwrap_or_default()
}

pub fn set_player_data(env: &Env, player: &Address, data: &PlayerData) {
    let key = DataKey::Player(player.clone());
    env.storage().persistent().set(&key, data);
    // Extend TTL so active players' records never expire
    env.storage()
        .persistent()
        .extend_ttl(&key, PLAYER_TTL_THRESHOLD, PLAYER_TTL_EXTEND);
}
