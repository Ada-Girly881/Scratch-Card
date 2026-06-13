# Reward Model

## Prize table

Default scratch price: **1 XLM = 10 000 000 stroops**

| Roll range | Probability | Multiplier | Payout (at 1 XLM) |
|---|---|---|---|
| 0 – 5 499 | 55.00 % | 0× | 0 XLM |
| 5 500 – 7 499 | 20.00 % | 1× | 1 XLM |
| 7 500 – 8 499 | 10.00 % | 2× | 2 XLM |
| 8 500 – 9 199 | 7.00 % | 3× | 3 XLM |
| 9 200 – 9 699 | 5.00 % | 4× | 4 XLM |
| 9 700 – 9 999 | 3.00 % | 5× | 5 XLM |

## Expected value calculation

```
EV = 0.55 × 0 + 0.20 × 1 + 0.10 × 2 + 0.07 × 3 + 0.05 × 4 + 0.03 × 5
   = 0 + 0.20 + 0.20 + 0.21 + 0.20 + 0.15
   = 0.89 XLM per 1 XLM staked
```

**Return-to-player (RTP): 89 %**  
**House edge: 11 %**

## Liquidity protection

The contract tracks `total_pending_rewards` (all unclaimed winnings). When a reward is computed, it is capped to the **available liquidity**:

```rust
let available = contract_balance - total_pending;
let actual_reward = raw_reward.min(available);
```

This guarantees the contract never promises more XLM than it holds. In practice, the house edge ensures the balance grows over time.

## Seeding the prize pool

Before opening to players the admin should fund the contract with at least:

```
minimum_seed = scratch_price × 5 × expected_concurrent_players
```

Example: 1 XLM price, 1 000 concurrent players → seed with **5 000 XLM**.

The contract can be seeded by simply sending XLM to the contract address via any Stellar wallet.

## Adjusting the scratch price

The admin can update the price at any time via `set_scratch_price(new_price)`. The new price takes effect on the next `scratch_card` call. Pending rewards at the old price are unaffected.

## House profit withdrawal

Available profit (balance minus total pending rewards) can be withdrawn:

```typescript
// Withdraw specific amount
await contract.withdraw_profit(admin, amount_in_stroops);

// Withdraw everything available
await contract.withdraw_all_profit(admin);
```

The contract never allows withdrawal of amounts owed to players.
