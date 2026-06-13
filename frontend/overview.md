# Frontend Integration Overview

## Stack

The Next.js frontend connects to the Stellar Soroban contract via:

| Package | Purpose | Replaces |
|---|---|---|
| `@stellar/stellar-sdk` | Soroban RPC, transaction building, XDR encoding | `ethers.js` |
| `@stellar/freighter-api` | Wallet connection, signing | MetaMask / `window.ethereum` |
| `@stellar/stellar-base` | Low-level types (StrKey, Asset, etc.) | — |

## Install dependencies

```bash
cd scratch-your-card
npm install @stellar/stellar-sdk @stellar/freighter-api
npm uninstall ethers viem wagmi  # remove EVM dependencies
```

## High-level differences from EVM version

| EVM pattern | Stellar equivalent |
|---|---|
| `window.ethereum.request({ method: 'eth_accounts' })` | `getPublicKey()` from freighter-api |
| `new ethers.BrowserProvider(window.ethereum)` | `new SorobanRpc.Server(rpcUrl)` |
| `new ethers.Contract(address, abi, signer)` | `new Contract(contractId)` + `TransactionBuilder` |
| `contract.scratchCard({ value: price })` | build tx → simulate → assemble → sign → send |
| `await tx.wait()` | poll `server.getTransaction(hash)` until `SUCCESS` |
| `contract.getPlayerStats(account)` | simulate read-only tx + `scValToNative(result.retval)` |
| `provider.on('ScratchResolved', handler)` | not needed — result is in tx response |
| `ethers.formatEther(value)` | `(BigInt(value) / 10_000_000n).toString()` (7 decimals) |

## Key mental model shifts

**No reactive oracle:** On Somnia, reward settlement happened in a separate async callback (`ScratchResolved` event). On Stellar, the `scratch_card` function returns the `ScratchResult` in the same transaction. The frontend reads the result from the `returnValue` of the sent transaction — no polling for events.

**No gas estimation:** Stellar fees are resource-metered and estimated during `simulateTransaction`. The SDK automatically calculates the right fee from the simulation and embeds it in the transaction before signing.

**XLM has 7 decimal places:** Ethereum uses 18 decimals (wei). Stellar uses 7 (stroops). Format accordingly:

```typescript
// EVM: ethers.formatEther(value)   → value / 1e18
// Stellar:
function formatXlm(stroops: bigint | number, decimals = 4): string {
  const xlm = Number(stroops) / 10_000_000;
  return xlm.toFixed(decimals);
}
```

**Account model:** Stellar addresses are G... (Strkey) not 0x... hex addresses. Store and display them as Strkeys.

## Pages and components to update

| File | Changes |
|---|---|
| `app/config/chains.ts` | Replace with Stellar network config |
| `app/config/scratch_game_config.ts` | Replace ABI+address with contract ID + type bindings |
| `app/providers.tsx` | Remove wagmi/viem providers; add Stellar wallet context |
| `app/page.tsx` | Replace ethers.js calls with stellar-sdk |
| `app/profile/[address]/page.tsx` | Update RPC calls; G... address format |
| `app/leaderboard/page.tsx` | No contract changes needed (MongoDB based) |
| `app/api/transactions/route.ts` | Update `chainId` and address format |

## File-by-file guide

See:
- [wallet-integration.md](./wallet-integration.md) — Freighter wallet setup
- [stellar-sdk.md](./stellar-sdk.md) — Reading and writing contract state
- [environment-variables.md](./environment-variables.md) — Required env vars
