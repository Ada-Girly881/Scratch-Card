# Contract Overview — Scratch Card on Stellar Soroban

## What the contract does

The `ScratchCardContract` is a Soroban smart contract written in Rust that runs on the Stellar network. Players pay XLM to scratch a virtual lottery card; the contract resolves the prize **in the same transaction** and holds winnings until the player claims them.

## Key differences from the Somnia (EVM) version

| Aspect | Somnia / EVM | Stellar Soroban |
|---|---|---|
| Language | Solidity | Rust (`#![no_std]`) |
| Randomness | `SomniaEventHandler` reactive oracle | Stellar protocol PRNG (`env.prng()`) seeded per tx |
| Settlement | Two-step (emit → reactive callback) | Same-transaction, instant |
| Native token | STT (ERC-20 style) | XLM via Stellar Asset Contract |
| Wallet | MetaMask / EVM wallets | Freighter (`@stellar/freighter-api`) |
| Fee per scratch | ~0.01–0.05 STT gas | **< 0.00005 XLM** (~100–400 stroops) |
| Fee per claim | similar | **< 0.00005 XLM** |

## Prize table (unchanged)

| Roll | Probability | Multiplier | Payout |
|---|---|---|---|
| 0 – 5 499 | 55.00 % | 0× | 0 XLM |
| 5 500 – 7 499 | 20.00 % | 1× | break-even |
| 7 500 – 8 499 | 10.00 % | 2× | 2 XLM on 1 XLM bet |
| 8 500 – 9 199 | 7.00 % | 3× | 3 XLM |
| 9 200 – 9 699 | 5.00 % | 4× | 4 XLM |
| 9 700 – 9 999 | 3.00 % | 5× | 5 XLM (jackpot) |

Expected return-to-player (RTP): **≈ 89 %**  
House edge: **≈ 11 %**

## Contract functions

### Deployment
| Function | Who calls | Description |
|---|---|---|
| `initialize(admin, scratch_price, xlm_token)` | deployer | One-time setup; sets price in stroops |

### Player actions
| Function | Who calls | Description |
|---|---|---|
| `scratch_card(player)` | player (requires auth) | Pay price, get instant result |
| `claim_rewards(player, amount)` | player (requires auth) | Withdraw pending winnings in XLM |

### View (read-only, free)
| Function | Description |
|---|---|
| `get_player_stats(player)` | Returns `pending, claimed, total_won, scratches` |
| `get_contract_info()` | Returns price, counter, liquidity |

### Admin
| Function | Description |
|---|---|
| `set_scratch_price(new_price)` | Update scratch cost |
| `withdraw_profit(amount)` | Withdraw house edge earnings |
| `withdraw_all_profit()` | Withdraw all available profit |
| `upgrade(wasm_hash)` | Upgrade contract WASM |

## XLM denomination

All amounts are in **stroops** (Stellar's smallest unit):

```
1 XLM = 10 000 000 stroops
```

Default scratch price: `10_000_000` stroops = **1 XLM**
