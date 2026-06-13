# Contract Architecture

## File layout

```
stellar-contract/
├── Cargo.toml          # Rust workspace + release profile
└── src/
    ├── lib.rs          # Public contract interface (#[contract] / #[contractimpl])
    ├── storage.rs      # All storage keys, TTL management, packed structs
    ├── rewards.rs      # PRNG seeding + prize table
    ├── events.rs       # Event publishing helpers
    └── errors.rs       # ContractError enum (numeric codes)
tests/
└── lib.rs              # Integration tests using soroban-sdk testutils
```

## Storage layout

Soroban has three storage tiers with different cost/TTL profiles:

### Instance storage (cheapest reads, shared per contract invocation)

Stored under `DataKey` variants:

| Key | Type | Content |
|---|---|---|
| `DataKey::Initialized` | `bool` | Guard against double-init |
| `DataKey::Admin` | `Address` | Admin pubkey |
| `DataKey::Config` | `Config { scratch_price: i128, scratch_counter: u64 }` | **Packed** — read/write as one entry |
| `DataKey::TotalPending` | `i128` | Sum of all unclaimed rewards |
| `DataKey::XlmToken` | `Address` | Native XLM SAC contract address |

Instance entries are cached by the Soroban host after the first read in a transaction, so five fields cost one ledger-read per tx instead of five.

### Persistent storage (per-player, one entry per address)

| Key | Type | Content |
|---|---|---|
| `DataKey::Player(Address)` | `PlayerData` | **All five fields packed into one entry** |

`PlayerData` struct:
```rust
pub struct PlayerData {
    pub pending:   i128,  // unclaimed winnings in stroops
    pub claimed:   i128,  // lifetime claimed
    pub total_won: i128,  // lifetime won (including unclaimed)
    pub scratches: u64,   // total cards scratched
    pub nonce:     u64,   // per-player monotone counter (entropy mixing)
}
```

Packing all player fields into one struct reduces persistent storage operations per `scratch_card` call from **5 reads + 5 writes** to **1 read + 1 write**, which directly cuts the resource fee.

## Transaction flow: `scratch_card`

```
Player tx
  ├─ scratch_card(player)
  │    player.require_auth()                          ← verifies tx signature
  │    [read Config from instance]                    ← 1 instance read
  │    [read TotalPending from instance]              ← cached (same read group)
  │    [read XlmToken from instance]                  ← cached
  │    [read PlayerData from persistent]              ← 1 persistent read
  │    token.transfer(player → contract, price)       ← sub-invocation (XLM in)
  │    generate_random(scratch_id, nonce)             ← PRNG (CPU only)
  │    calculate_reward(price, roll)                  ← pure arithmetic
  │    [cap to available liquidity]
  │    [write PlayerData to persistent]               ← 1 persistent write
  │    [write Config to instance]                     ← 1 instance write
  │    [write TotalPending to instance]               ← 1 instance write
  │    events.emit_scratch_resolved(...)
  │    return ScratchResult { scratch_id, reward, random_word }
  └─ done — reward immediately visible
```

Total storage operations per scratch: **3 instance reads, 1 persistent read, 2 instance writes, 1 persistent write**

## Transaction flow: `claim_rewards`

```
Player tx
  ├─ claim_rewards(player, amount)
  │    player.require_auth()
  │    [read PlayerData from persistent]              ← 1 persistent read
  │    [read TotalPending from instance]              ← 1 instance read
  │    [check amount ≤ pending]
  │    [write PlayerData (pending-=amount, claimed+=amount)] ← 1 persistent write
  │    [write TotalPending]                           ← 1 instance write
  │    token.transfer(contract → player, amount)      ← sub-invocation (XLM out)
  │    events.emit_rewards_claimed(...)
  └─ done
```

## TTL management

Stellar storage entries expire if not refreshed. The contract calls `extend_ttl` automatically on every write:

| Storage tier | Threshold | Extend to |
|---|---|---|
| Instance | 100 days | 200 days |
| Per-player persistent | 183 days | 365 days |

Active players never need to worry about expiry. Inactive players' data expires after ~1 year; upon return, their data reads as zero (equivalent to a fresh account).

## Authorization model

Stellar uses an **auth tree** model instead of `msg.sender`:

1. `player.require_auth()` in `scratch_card` verifies the player signed the outer transaction.
2. The `token.transfer(player → contract, price)` sub-invocation needs the player to also authorize the token transfer. Freighter wallet and `SorobanRpc.assembleTransaction` handle this automatically by prepending the simulation-provided auth entries before signing.

No separate `approve()` step is needed — auth is atomic per transaction.

## Upgradability

The `upgrade(wasm_hash)` function calls `env.deployer().update_current_contract_wasm(new_wasm_hash)` and is gated to the admin address. Storage layout is preserved across upgrades because Soroban separates WASM bytecode from storage.
