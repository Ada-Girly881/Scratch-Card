# Freighter Wallet Integration

Freighter is the official Stellar browser wallet (Chrome/Firefox extension), equivalent to MetaMask for Ethereum.

## Installation

```bash
npm install @stellar/freighter-api
```

## Detecting and connecting

```typescript
// app/lib/stellar-wallet.ts
import {
  isConnected,
  isAllowed,
  setAllowed,
  requestAccess,
  getPublicKey,
  getNetworkDetails,
  signTransaction,
} from "@stellar/freighter-api";

export async function checkWalletInstalled(): Promise<boolean> {
  const connected = await isConnected();
  return connected.isConnected;
}

export async function connectWallet(): Promise<{ publicKey: string; network: string }> {
  // Check Freighter is installed
  const { isConnected: installed } = await isConnected();
  if (!installed) {
    throw new Error("Freighter wallet not found. Install it from freighter.app");
  }

  // Request access (shows Freighter popup)
  const accessResult = await requestAccess();
  if (accessResult.error) {
    throw new Error(accessResult.error);
  }

  const publicKey = await getPublicKey();
  if (publicKey.error) {
    throw new Error(publicKey.error);
  }

  const network = await getNetworkDetails();
  return {
    publicKey: publicKey.publicKey,
    network: network.networkPassphrase,
  };
}

export async function getConnectedPublicKey(): Promise<string | null> {
  const { isConnected: installed } = await isConnected();
  if (!installed) return null;

  const { isAllowed: allowed } = await isAllowed();
  if (!allowed) return null;

  const result = await getPublicKey();
  return result.error ? null : result.publicKey;
}
```

## React context

```typescript
// app/contexts/WalletContext.tsx
"use client";

import { createContext, useContext, useEffect, useState } from "react";
import { connectWallet, getConnectedPublicKey } from "@/lib/stellar-wallet";

type WalletState = {
  publicKey: string | null;
  isConnected: boolean;
  network: string | null;
  connect: () => Promise<void>;
  disconnect: () => void;
};

const WalletContext = createContext<WalletState>({
  publicKey: null,
  isConnected: false,
  network: null,
  connect: async () => {},
  disconnect: () => {},
});

export function WalletProvider({ children }: { children: React.ReactNode }) {
  const [publicKey, setPublicKey] = useState<string | null>(null);
  const [network, setNetwork] = useState<string | null>(null);

  useEffect(() => {
    // Restore session on page load
    getConnectedPublicKey().then((key) => setPublicKey(key));
  }, []);

  const connect = async () => {
    const result = await connectWallet();
    setPublicKey(result.publicKey);
    setNetwork(result.network);
  };

  const disconnect = () => {
    setPublicKey(null);
    setNetwork(null);
  };

  return (
    <WalletContext.Provider
      value={{
        publicKey,
        isConnected: !!publicKey,
        network,
        connect,
        disconnect,
      }}
    >
      {children}
    </WalletContext.Provider>
  );
}

export const useWallet = () => useContext(WalletContext);
```

## Connect button

```tsx
// app/components/ConnectButton.tsx
"use client";
import { useWallet } from "@/contexts/WalletContext";

export function ConnectButton() {
  const { publicKey, isConnected, connect } = useWallet();

  if (isConnected && publicKey) {
    return (
      <div className="rounded-lg border border-card-border bg-card px-4 py-2">
        <p className="text-xs text-gray-400">Connected</p>
        <p className="font-mono text-sm text-stellar-blue">
          {publicKey.slice(0, 6)}...{publicKey.slice(-4)}
        </p>
      </div>
    );
  }

  return (
    <button
      onClick={connect}
      className="rounded-lg bg-stellar-blue px-6 py-3 font-medium text-white"
    >
      Connect Freighter
    </button>
  );
}
```

## Network validation

```typescript
// app/lib/stellar-config.ts
import { Networks } from "@stellar/stellar-sdk";

export const STELLAR_NETWORK = process.env.NEXT_PUBLIC_STELLAR_NETWORK === "MAINNET"
  ? "MAINNET"
  : "TESTNET";

export const NETWORK_PASSPHRASE = STELLAR_NETWORK === "MAINNET"
  ? Networks.PUBLIC
  : Networks.TESTNET;

export const SOROBAN_RPC_URL = process.env.NEXT_PUBLIC_SOROBAN_RPC_URL!;
export const CONTRACT_ID     = process.env.NEXT_PUBLIC_CONTRACT_ID!;
export const XLM_TOKEN_ID    = process.env.NEXT_PUBLIC_XLM_TOKEN_ADDRESS!;
```

```typescript
// Check correct network
import { getNetworkDetails } from "@stellar/freighter-api";
import { NETWORK_PASSPHRASE } from "@/lib/stellar-config";

async function isCorrectNetwork(): Promise<boolean> {
  const { networkPassphrase } = await getNetworkDetails();
  return networkPassphrase === NETWORK_PASSPHRASE;
}
```

## Signing and submitting a transaction

```typescript
import { signTransaction } from "@stellar/freighter-api";
import { STELLAR_NETWORK } from "@/lib/stellar-config";

// `preparedTxXdr` comes from SorobanRpc.assembleTransaction(tx, simResult).toXDR()
async function signAndSubmit(preparedTxXdr: string, server: SorobanRpc.Server) {
  const { signedTxXdr, error } = await signTransaction(preparedTxXdr, {
    network: STELLAR_NETWORK,
  });

  if (error) throw new Error(error);

  const response = await server.sendTransaction(
    TransactionBuilder.fromXDR(signedTxXdr, NETWORK_PASSPHRASE)
  );

  return response;
}
```
