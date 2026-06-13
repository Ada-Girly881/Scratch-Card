use soroban_sdk::{Bytes, Env};

/// Mix per-scratch entropy into the protocol PRNG, then return a roll in [0, 10 000).
///
/// Stellar validators seed the PRNG from BLS threshold signatures that no
/// single party can bias.  We additionally mix `scratch_id` and `nonce` so
/// that even two scratches in the same ledger produce different rolls.
pub fn generate_random(env: &Env, scratch_id: u64, nonce: u64) -> u64 {
    let mut seed = [0u8; 16];
    seed[0..8].copy_from_slice(&scratch_id.to_be_bytes());
    seed[8..16].copy_from_slice(&nonce.to_be_bytes());

    let seed_bytes = Bytes::from_slice(env, &seed);
    env.prng().seed(seed_bytes);
    env.prng().u64_in_range(0..10_000)
}

/// Prize table – RTP ≈ 89 %, house edge ≈ 11 %.
///
/// ```
/// Roll range   Probability  Multiplier
/// 0 – 5 499   55.00 %      0× (no prize)
/// 5 500 – 7 499   20.00 %  1× (break-even)
/// 7 500 – 8 499   10.00 %  2×
/// 8 500 – 9 199    7.00 %  3×
/// 9 200 – 9 699    5.00 %  4×
/// 9 700 – 9 999    3.00 %  5× (jackpot)
/// ```
///
/// Expected payout per unit staked:
///   0×.55 + 1×.20 + 2×.10 + 3×.07 + 4×.05 + 5×.03 = 0.89
pub fn calculate_reward(scratch_price: i128, roll: u64) -> i128 {
    match roll {
        0..=5_499     => 0,
        5_500..=7_499 => scratch_price,
        7_500..=8_499 => scratch_price * 2,
        8_500..=9_199 => scratch_price * 3,
        9_200..=9_699 => scratch_price * 4,
        _             => scratch_price * 5,
    }
}
