# Stellar SDK Reference for Scratch Card

## Setup

```typescript
// app/lib/stellar-contract.ts
import {
  Contract,
  Networks,
  SorobanRpc,
  TransactionBuilder,
  Account,
  BASE_FEE,
  scValToNative,
  nativeToScVal,
  Address,
  xdr,
} from "@stellar/stellar-sdk";
import { signTransaction } from "@stellar/freighter-api";
import { CONTRACT_ID, SOROBAN_RPC_URL, NETWORK_PASSPHRASE, STELLAR_NETWORK } from "./stellar-config";

export const server   = new SorobanRpc.Server(SOROBAN_RPC_URL);
export const contract = new Contract(CONTRACT_ID);
```

## Helper: format XLM

```typescript
// XLM has 7 decimal places (stroops)
export function formatXlm(stroops: bigint | number | string, decimals = 4): string {
  const n = Number(stroops);
  return (n / 10_000_000).toFixed(decimals);
}

export function xlmToStroops(xlm: number): bigint {
  return BigInt(Math.round(xlm * 10_000_000));
}
```

## Reading contract state (free — no tx fee)

```typescript
export async function getContractInfo() {
  const account = await server.getAccount("GA...any_account");
  
  const tx = new TransactionBuilder(new Account(account.id, account.sequence), {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call("get_contract_info"))
    .setTimeout(30)
    .build();

  const result = await server.simulateTransaction(tx);
  if (SorobanRpc.Api.isSimulationError(result)) throw new Error(result.error);

  return scValToNative(result.result!.retval) as {
    scratch_price:       bigint;
    scratch_counter:     bigint;
    total_pending:       bigint;
    xlm_balance:         bigint;
    available_liquidity: bigint;
  };
}

export async function getPlayerStats(publicKey: string) {
  const account = await server.getAccount(publicKey);
  const playerAddress = new Address(publicKey).toScVal();

  const tx = new TransactionBuilder(new Account(account.id, account.sequence), {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call("get_player_stats", playerAddress))
    .setTimeout(30)
    .build();

  const result = await server.simulateTransaction(tx);
  if (SorobanRpc.Api.isSimulationError(result)) throw new Error(result.error);

  return scValToNative(result.result!.retval) as {
    pending:   bigint;
    claimed:   bigint;
    total_won: bigint;
    scratches: bigint;
  };
}
```

## Submitting scratch_card

```typescript
export async function scratchCard(publicKey: string): Promise<{
  scratch_id:  bigint;
  reward:      bigint;
  random_word: bigint;
}> {
  const account      = await server.getAccount(publicKey);
  const playerScVal  = new Address(publicKey).toScVal();

  // 1. Build transaction
  const tx = new TransactionBuilder(new Account(account.id, account.sequence), {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call("scratch_card", playerScVal))
    .setTimeout(30)
    .build();

  // 2. Simulate to get resource fee + auth entries
  const simResult = await server.simulateTransaction(tx);
  if (SorobanRpc.Api.isSimulationError(simResult)) {
    throw new Error(simResult.error);
  }

  // 3. Assemble: injects auth entries + resource fee into tx
  const preparedTx = SorobanRpc.assembleTransaction(tx, simResult).build();

  // 4. Sign with Freighter (shows popup)
  const { signedTxXdr, error } = await signTransaction(
    preparedTx.toXDR(),
    { network: STELLAR_NETWORK }
  );
  if (error) throw new Error(error);

  // 5. Submit
  const sendResult = await server.sendTransaction(
    TransactionBuilder.fromXDR(signedTxXdr, NETWORK_PASSPHRASE)
  );

  if (sendResult.status === "ERROR") {
    throw new Error(`Transaction failed: ${sendResult.errorResult?.toXDR()}`);
  }

  // 6. Poll until finalized (Stellar ledger closes every ~5 s)
  const txHash = sendResult.hash;
  let getTxResult: SorobanRpc.Api.GetTransactionResponse;

  for (let i = 0; i < 20; i++) {
    await new Promise((r) => setTimeout(r, 3000));
    getTxResult = await server.getTransaction(txHash);

    if (getTxResult.status === "SUCCESS") {
      // Result is the return value of scratch_card()
      const native = scValToNative(getTxResult.returnValue!) as {
        scratch_id:  bigint;
        reward:      bigint;
        random_word: bigint;
      };
      return native;
    }

    if (getTxResult.status === "FAILED") {
      throw new Error("Transaction failed on-chain");
    }
    // status === "NOT_FOUND" — keep polling
  }

  throw new Error("Transaction not confirmed after 60 s");
}
```

## Submitting claim_rewards

```typescript
export async function claimRewards(publicKey: string, amountStroops: bigint): Promise<void> {
  const account     = await server.getAccount(publicKey);
  const playerScVal = new Address(publicKey).toScVal();
  const amountScVal = nativeToScVal(amountStroops, { type: "i128" });

  const tx = new TransactionBuilder(new Account(account.id, account.sequence), {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call("claim_rewards", playerScVal, amountScVal))
    .setTimeout(30)
    .build();

  const simResult = await server.simulateTransaction(tx);
  if (SorobanRpc.Api.isSimulationError(simResult)) throw new Error(simResult.error);

  const preparedTx = SorobanRpc.assembleTransaction(tx, simResult).build();

  const { signedTxXdr, error } = await signTransaction(
    preparedTx.toXDR(),
    { network: STELLAR_NETWORK }
  );
  if (error) throw new Error(error);

  const sendResult = await server.sendTransaction(
    TransactionBuilder.fromXDR(signedTxXdr, NETWORK_PASSPHRASE)
  );

  if (sendResult.status === "ERROR") {
    throw new Error("Claim transaction failed");
  }

  // Poll for confirmation
  for (let i = 0; i < 20; i++) {
    await new Promise((r) => setTimeout(r, 3000));
    const result = await server.getTransaction(sendResult.hash);
    if (result.status === "SUCCESS") return;
    if (result.status === "FAILED") throw new Error("Claim failed on-chain");
  }

  throw new Error("Claim transaction not confirmed after 60 s");
}
```

## Updating page.tsx

Replace the existing `scratchCard()` and `claimRewards()` functions:

```typescript
// OLD (ethers.js pattern):
const tx = await contract.scratchCard({ value: price });
await tx.wait();
// then poll for ScratchResolved event...

// NEW (Stellar pattern):
const result = await scratchCard(publicKey);
// result.reward is available immediately — no polling!
setLastScratchResult({
  reward: result.reward,
  scratchId: result.scratch_id,
  settledAt: Date.now(),
});
```

## Displaying amounts

```typescript
// OLD: ethers.formatEther(bigintValue)
// NEW:
formatXlm(stats.pending)   // "1.2500"
formatXlm(scratchPrice)    // "1.0000"
```

Replace all `STT` labels with `XLM` in the UI.

## Transaction explorer links

```typescript
// Testnet
const explorerUrl = (hash: string) =>
  `https://stellar.expert/explorer/testnet/tx/${hash}`;

// Mainnet  
const explorerUrl = (hash: string) =>
  `https://stellar.expert/explorer/public/tx/${hash}`;
```
