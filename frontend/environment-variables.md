# Environment Variables

Create `scratch-your-card/.env.local` with the following variables.

## Required

```env
# Soroban contract address (C... format, 56 chars)
NEXT_PUBLIC_CONTRACT_ID=C...

# Target Stellar network: TESTNET or MAINNET
NEXT_PUBLIC_STELLAR_NETWORK=TESTNET

# Soroban RPC endpoint for the target network
NEXT_PUBLIC_SOROBAN_RPC_URL=https://soroban-testnet.stellar.org

# Native XLM Stellar Asset Contract address for the target network
# Get it with: stellar contract id asset --asset native --network testnet
NEXT_PUBLIC_XLM_TOKEN_ADDRESS=C...

# MongoDB connection string (for off-chain leaderboard and transaction log)
MONGODB_URI=mongodb+srv://user:pass@cluster.mongodb.net/
MONGODB_DB=scratch_game
```

## Network-specific values

### Testnet

```env
NEXT_PUBLIC_STELLAR_NETWORK=TESTNET
NEXT_PUBLIC_SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
```

### Mainnet

```env
NEXT_PUBLIC_STELLAR_NETWORK=MAINNET
NEXT_PUBLIC_SOROBAN_RPC_URL=https://mainnet.stellar.validationcloud.io/v1/YOUR_API_KEY
```

Public mainnet RPC providers:
- [Validation Cloud](https://validationcloud.io) — free tier available
- [QuickNode](https://www.quicknode.com) — Stellar support
- [NowNodes](https://nownodes.io)

## Removed variables (EVM only)

The following variables from the original Somnia deployment are **no longer needed**:

```
NEXT_PUBLIC_SCRATCH_CARD_CONTRACT   ← replaced by NEXT_PUBLIC_CONTRACT_ID
```

## Runtime config helper

```typescript
// app/lib/stellar-config.ts
import { Networks } from "@stellar/stellar-sdk";

function requireEnv(key: string): string {
  const val = process.env[key];
  if (!val) throw new Error(`Missing env var: ${key}`);
  return val;
}

export const STELLAR_NETWORK      = (process.env.NEXT_PUBLIC_STELLAR_NETWORK ?? "TESTNET") as "TESTNET" | "MAINNET";
export const NETWORK_PASSPHRASE   = STELLAR_NETWORK === "MAINNET" ? Networks.PUBLIC : Networks.TESTNET;
export const SOROBAN_RPC_URL      = process.env.NEXT_PUBLIC_SOROBAN_RPC_URL ?? "https://soroban-testnet.stellar.org";
export const CONTRACT_ID          = process.env.NEXT_PUBLIC_CONTRACT_ID ?? "";
export const XLM_TOKEN_ID         = process.env.NEXT_PUBLIC_XLM_TOKEN_ADDRESS ?? "";

export const STELLAR_EXPLORER_BASE = STELLAR_NETWORK === "MAINNET"
  ? "https://stellar.expert/explorer/public"
  : "https://stellar.expert/explorer/testnet";

export const txExplorerUrl   = (hash: string)    => `${STELLAR_EXPLORER_BASE}/tx/${hash}`;
export const addrExplorerUrl = (address: string) => `${STELLAR_EXPLORER_BASE}/account/${address}`;
```
