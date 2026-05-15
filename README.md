# 🪐 Stellar Axis Core

### The Modular Infrastructure for Smart Accounts & Intent Orchestration on Stellar.

**🔗 Live Console → [stellar-axis-console.vercel.app](https://stellar-axis-console.vercel.app)**

[![Stellar](https://img.shields.io/badge/Stellar-Soroban-black?logo=stellar&logoColor=white)](https://stellar.org)
[![Rust](https://img.shields.io/badge/Rust-Soroban-orange?logo=rust)](https://rust-lang.org)
[![TypeScript](https://img.shields.io/badge/TypeScript-SDK-3178c6?logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue)](./LICENSE)

**Stellar Axis Core** contains the foundational smart contracts, SDKs, and relaying services that power the Axis ecosystem. It is designed to be the "plumbing" for seamless onboarding and gasless transactions on Stellar — allowing your users to interact with your dApp without ever needing to hold XLM for gas.

---

## 🏗 Repository Structure

```
stellar-axis-core/
├── contracts/          # Soroban smart contracts (Rust)
│   ├── axis-account/   # Smart account with __check_auth interface
│   └── axis-factory/   # Deterministic account deployment factory
├── sdk/                # TypeScript developer SDK
└── relayer/            # Fee sponsorship orchestration service
```

---

## 🚀 Key Components

### 1. Smart Accounts — `contracts/axis-account` (Rust)

The core smart account implementation. It leverages Soroban's native account abstraction via the `__check_auth` interface, making every deployed account a fully programmable on-chain entity.

**Current capabilities:**
- Ed25519 signature verification
- Delegated signing support

**Roadmap:**
- WebAuthn / Passkeys (FIDO2) — allow users to sign transactions with biometrics
- ZK-SNARK proof verification — privacy-preserving authentication
- Multi-asset fee payments — pay gas in USDC, not just XLM

### 2. Factory Contract — `contracts/axis-factory` (Rust)

A deterministic deployment utility that computes a user's Stellar address from their public key *before* the account is deployed on-chain. This enables **Counterfactual Deployment**: you can fund and reference a user's address from day one, and the contract is only deployed when the user first transacts.

This eliminates the need for manual account creation, making first-time UX frictionless.

### 3. TypeScript SDK — `sdk/`

A developer-first TypeScript library for integrating Axis into your application. It abstracts away XDR construction, Soroban invocation, and relayer communication into a clean, typed API.

```typescript
import { AxisClient } from '@stellar-axis/sdk';

const client = new AxisClient({
  network: 'mainnet',
  paymasterId: 'your-paymaster-id',
});

// Gasless transaction — the relayer sponsors the fee
await client.sendIntent({
  account: userSmartAccount,
  operation: swapUsdcToXlm,
});
```

### 4. Relayer Service — `relayer/`

A high-performance Node.js service that wraps signed user intents into fee-sponsored Stellar transactions. The relayer holds a funded paymaster account, wraps the user's operation, and submits the transaction to the network — so the user never needs XLM in their wallet.

**Features:**
- Configurable sponsorship policies (per-account and per-operation spend limits)
- Intent queue with retry logic for transient failures
- Structured logging for full observability
- REST API for intent submission and status polling

---

## 🏁 Development

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable)
- [Soroban CLI](https://developers.stellar.org/docs/smart-contracts/getting-started/setup)
- [Node.js](https://nodejs.org/) v18+
- npm v9+

---

### Contracts

#### Build

```bash
cd contracts
cargo build --target wasm32-unknown-unknown --release
```

#### Test

```bash
cargo test
```

#### Deploy (Testnet)

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/axis_account.wasm \
  --network testnet \
  --source <your-secret-key>
```

---

### SDK

```bash
cd sdk
npm install
npm run build
```

---

### Relayer

```bash
cd relayer
npm install
npm run dev
```

The relayer expects the following environment variables:

| Variable | Description |
|---|---|
| `STELLAR_NETWORK` | `testnet` or `mainnet` |
| `RELAYER_SECRET_KEY` | Secret key of the fee-sponsoring account |
| `PAYMASTER_CONTRACT_ID` | Deployed address of the axis-account factory |
| `PORT` | HTTP port (default: `3001`) |

---

## 🗺 Roadmap

- [x] axis-account (`__check_auth` with Ed25519)
- [x] axis-factory (counterfactual deployment)
- [x] TypeScript SDK (intent construction + submission)
- [x] Relayer service (fee sponsorship)
- [ ] WebAuthn / Passkeys signer module
- [ ] ZK-SNARK verification module
- [ ] Multi-asset fee payments (USDC gas)
- [ ] SDK v2 with streaming intent status

---

## 🤝 Contributing

We are building a community-driven protocol. Check out our [Contribution Guide](./CONTRIBUTING.md) to see how you can progress from **Stargazer** to **Axis Guardian**.

**Contributor tiers:**
- **Stargazer** — 1st merged PR. Recognition in our README.
- **Builder** — 3+ meaningful PRs. Access to our private Builders channel.
- **Architect** — Authored a core module or major feature.
- **Axis Guardian** — Vetted maintainer with write access to specific modules.

**Good first issues** are labeled `tier-1`. For deeper protocol work, look for `tier-2` and `tier-3`.

---

## 🔗 Ecosystem

| Repo | Description |
|---|---|
| [stellar-axis-core](https://github.com/MeavenMay/stellar-axis-core) | This repo — contracts, SDK, relayer |
| [Stellar-Axis-Console](https://github.com/Stellar-Axis/Stellar-Axis-Console) | Developer dashboard — [live demo](https://stellar-axis-console.vercel.app) |

---

## 📄 License

Stellar Axis Core is released under the [Apache 2.0 License](./LICENSE).
