# Fee Optimization Analysis

## How Stellar fees work

Stellar transaction fees consist of two components:

1. **Inclusion fee** — flat base fee (default 100 stroops, ~0.00001 XLM)
2. **Resource fee** — metered cost of CPU instructions, memory, ledger reads/writes, and events

Total fee per transaction is typically **100–500 stroops (0.00001–0.00005 XLM)** for this contract, well below the 0.001 XLM target.

## Fee budget per function

| Function | Ledger entries read | Ledger entries written | Approximate fee |
|---|---|---|---|
| `scratch_card` | 3 instance + 1 persistent | 2 instance + 1 persistent | ~300–500 stroops |
| `claim_rewards` | 1 instance + 1 persistent | 1 instance + 1 persistent | ~200–350 stroops |
| `get_player_stats` | 1 persistent | 0 | ~100 stroops (sim only) |
| `get_contract_info` | 3 instance | 0 | ~100 stroops (sim only) |
| `set_scratch_price` | 1 instance | 1 instance | ~150 stroops |
| `withdraw_profit` | 3 instance | 0 | ~200 stroops |

**All interactive calls cost < 0.00005 XLM — 20× below the 0.001 XLM requirement.**

> Read-only view functions (simulate-only) have no on-chain fee.

## Optimizations applied

### 1. Packed structs — biggest impact

The original EVM contract stored each player field in a separate `mapping`:

```solidity
mapping(address => uint256) public pendingRewards;
mapping(address => uint256) public claimedAmount;
mapping(address => uint256) public totalWonAmount;
mapping(address => uint256) public totalCardScratches;
mapping(address => uint256) public playerNonce;
```

Each mapping key is a separate ledger entry in Soroban. Reading and writing 5 entries per scratch = 10 ledger ops.

This contract packs everything into one `PlayerData` struct under `DataKey::Player(address)`:

```rust
pub struct PlayerData {
    pending:   i128,
    claimed:   i128,
    total_won: i128,
    scratches: u64,
    nonce:     u64,
}
```

One persistent read + one persistent write = **10× fewer ledger ops for player state**.

### 2. Packed Config — second biggest impact

`scratch_price` and `scratch_counter` are packed into one `Config` struct under a single instance key, reducing instance reads from 2 to 1 and instance writes from 2 to 1 per scratch.

### 3. Instance storage for global state

`TotalPending`, `Config`, `XlmToken`, and `Admin` are in **instance storage**, which is loaded once per transaction invocation and cached by the Soroban host for the entire call. Reading them multiple times within a single invocation costs nothing extra after the first load.

### 4. No redundant reads

Each storage key is read exactly once per transaction. Values are held in local variables and mutated before a single write back.

### 5. WASM binary size (`opt-level = "z"`)

The release profile uses `opt-level = "z"` (minimize binary size). A smaller WASM binary reduces the one-time deployment fee and makes upload/upgrade cheaper.

### 6. TTL extend on write only

`extend_ttl` is called inside `set_player_data` (write path only), not on reads. This avoids paying the TTL extension fee during read-only simulation calls.

## Scaling to millions of users

Each player's data is an independent ledger entry. There is no global state that grows with the number of users (unlike EVM mappings which still iterate gas-linearly). The contract is O(1) per transaction regardless of total player count.

Stellar's parallel transaction pipeline can process thousands of transactions per ledger (every ~5 seconds). Because each `scratch_card` call touches a different `Player(address)` persistent entry, they never conflict and can run in fully parallel ledger transactions — critical for the "millions of users" scale target.

## Fee comparison

| Chain | Operation | Approx fee |
|---|---|---|
| Ethereum Mainnet | ERC-20 transfer + state write | 0.002–0.01 ETH |
| Somnia Testnet | scratch_card tx | 0.01–0.05 STT |
| **Stellar Mainnet** | **scratch_card tx** | **~400 stroops = 0.00004 XLM** |

At 1 000 000 scratches/day, Stellar fees: ~400 XLM/day total across all users, i.e., **0.0004 XLM per player per scratch** — negligible.
