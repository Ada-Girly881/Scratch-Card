# Randomness Design

## Problem: fair on-chain randomness

Blockchain randomness is hard because all inputs to a contract are visible to validators. A biased validator could theoretically select which block to include a transaction in to influence the outcome.

## Stellar's approach: BLS threshold PRNG

Stellar Soroban provides `env.prng()`, a pseudorandom number generator seeded by the Stellar protocol using **BLS threshold signatures** over the current ledger hash. This requires a threshold quorum of validators to collude to bias the seed — practically infeasible for a casual game.

Key properties:
- Seed is determined by validator consensus, not a single party
- Different per transaction (different ledger, different tx hash)
- Deterministic (same inputs → same result; important for auditability)

## What this contract does

```rust
// rewards.rs
pub fn generate_random(env: &Env, scratch_id: u64, nonce: u64) -> u64 {
    let mut seed = [0u8; 16];
    seed[0..8].copy_from_slice(&scratch_id.to_be_bytes());
    seed[8..16].copy_from_slice(&nonce.to_be_bytes());

    let seed_bytes = Bytes::from_slice(env, &seed);
    env.prng().seed(seed_bytes);            // mix per-scratch entropy
    env.prng().u64_in_range(0..10_000)     // roll [0, 9999]
}
```

We mix `scratch_id` (global monotone counter) and `nonce` (per-player monotone counter) into the protocol seed. This ensures:

1. Two scratches in the **same ledger** produce different rolls (different `scratch_id`/`nonce`)
2. A player cannot predict their roll by submitting at a specific time (protocol seed is unknown until the ledger is closed)
3. No external oracle or two-step commit-reveal is needed

## Security analysis

| Attack vector | Mitigated? | Why |
|---|---|---|
| Player predicts outcome | ✓ | Protocol seed unknown before ledger close |
| Player replays same nonce | ✓ | `nonce` increments per player per scratch |
| Two players get same roll | ✓ | `scratch_id` is global, unique per scratch |
| Validator biases single tx | Partial | Requires quorum of validators + network delay |
| Contract operator biases | ✓ | Contract logic is immutable and verified on-chain |

## Threat model

This design is appropriate for a **casual pay-to-play lottery** where:
- Maximum prize is 5× the ticket price
- Tickets are small relative to validator stake
- No single party has economic incentive to attack for 5 XLM

For high-stakes games (prizes > 1 000 XLM), consider integrating a **VRF oracle** such as Pyth Entropy or a commit-reveal scheme where the player reveals a secret after the ledger is closed.

## No reactive oracle needed

The original Somnia contract required a reactive event system (`SomniaEventHandler`) to settle rewards asynchronously after the transaction. On Stellar, `env.prng()` resolves randomness **in the same transaction**, so settlement is instant and the frontend does not need to poll for a `ScratchResolved` event.

This simplifies the frontend substantially:
```typescript
// Old Somnia: wait up to 60 s for ScratchResolved event
// New Stellar: result is in the tx simulation/send response immediately
const result = await contract.scratch_card(player);
console.log("reward:", result.reward); // available immediately
```
