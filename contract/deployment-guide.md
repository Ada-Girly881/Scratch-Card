# Deployment Guide

## Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install --locked stellar-cli --features opt

# Confirm installation
stellar --version
```

## 1. Build the contract

```bash
cd stellar-contract
stellar contract build
# Outputs: target/wasm32-unknown-unknown/release/scratch_card.wasm
```

Optimize WASM size (already set in `Cargo.toml` release profile):

```bash
stellar contract optimize --wasm target/wasm32-unknown-unknown/release/scratch_card.wasm
# Outputs: scratch_card.optimized.wasm
```

## 2. Set up identity (keypair)

```bash
# Generate a new keypair for the admin
stellar keys generate admin --network testnet
stellar keys address admin

# Fund with test XLM (testnet only)
stellar keys fund admin --network testnet
```

## 3. Get the native XLM SAC address

The native XLM Stellar Asset Contract address is network-specific:

```bash
# Testnet
stellar contract id asset --asset native --network testnet

# Mainnet
stellar contract id asset --asset native --network mainnet
```

Save this address — it will be passed as `xlm_token` to `initialize`.

## 4. Deploy the contract

```bash
# Deploy to testnet
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/scratch_card.optimized.wasm \
  --source admin \
  --network testnet

# Save the output contract ID (C...)
CONTRACT_ID="C..."
```

## 5. Initialize the contract

```bash
ADMIN_ADDRESS=$(stellar keys address admin)
XLM_TOKEN=$(stellar contract id asset --asset native --network testnet)
SCRATCH_PRICE=10000000  # 1 XLM in stroops

stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source admin \
  --network testnet \
  -- initialize \
  --admin "$ADMIN_ADDRESS" \
  --scratch_price "$SCRATCH_PRICE" \
  --xlm_token "$XLM_TOKEN"
```

## 6. Seed the prize pool

Send XLM to the contract address to fund the prize pool:

```bash
# Send 500 XLM to seed the pool
stellar payment \
  --source admin \
  --destination "$CONTRACT_ID" \
  --amount 500 \
  --asset native \
  --network testnet
```

## 7. Verify deployment

```bash
# Check contract info
stellar contract invoke \
  --id "$CONTRACT_ID" \
  --network testnet \
  -- get_contract_info
```

Expected output:
```json
{
  "scratch_price": 10000000,
  "scratch_counter": 0,
  "total_pending": 0,
  "xlm_balance": 5000000000,
  "available_liquidity": 5000000000
}
```

## 8. Run a test scratch

```bash
PLAYER_ADDRESS=$(stellar keys address admin)  # use admin as player for test

stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source admin \
  --network testnet \
  -- scratch_card \
  --player "$PLAYER_ADDRESS"
```

## Mainnet deployment checklist

- [ ] Audit contract with `cargo clippy` and `cargo test`
- [ ] Verify WASM hash matches source
- [ ] Deploy with hardware wallet (Ledger) as admin
- [ ] Seed pool with minimum 5 000 XLM
- [ ] Set `NEXT_PUBLIC_CONTRACT_ID` in frontend env
- [ ] Verify `get_contract_info()` returns correct data
- [ ] Run one mainnet test scratch with small amount

## Environment variables for frontend

After deployment, set these in `scratch-your-card/.env.local`:

```env
NEXT_PUBLIC_CONTRACT_ID=C...          # Soroban contract address
NEXT_PUBLIC_STELLAR_NETWORK=TESTNET   # or MAINNET
NEXT_PUBLIC_SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
NEXT_PUBLIC_XLM_TOKEN_ADDRESS=C...    # Native XLM SAC address
MONGODB_URI=mongodb+srv://...
MONGODB_DB=scratch_game
```

## Network RPC endpoints

| Network | Soroban RPC |
|---|---|
| Testnet | `https://soroban-testnet.stellar.org` |
| Mainnet | `https://mainnet.stellar.validationcloud.io/v1/<key>` |
| Futurenet | `https://rpc-futurenet.stellar.org` |
