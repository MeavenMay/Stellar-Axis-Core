# 🪐 Stellar Axis Core

### The Modular Infrastructure for Smart Accounts & Intent Orchestration on Stellar.

[![Stellar](https://img.shields.io/badge/Stellar-Soroban-black?logo=stellar&logoColor=white)](https://stellar.org)
[![Rust](https://img.shields.io/badge/Rust-Soroban-orange?logo=rust)](https://rust-lang.org)

**Stellar Axis Core** contains the foundational smart contracts, SDKs, and relaying services that power the Axis ecosystem. It is designed to be the "plumbing" for seamless onboarding and gasless transactions on Stellar.

---

## 🏗 Repository Structure

- **`contracts/`**: Soroban smart contracts (Custom Account, Factory).
- **`sdk/`**: TypeScript library for developers to integrate Axis into their apps.
- **`relayer/`**: Fee sponsorship orchestration service.

---

## 🚀 Key Components

### 1. Smart Accounts (Rust)
Leverages Soroban's native account abstraction via the `__check_auth` interface. Supports Ed25519 and future-proofed for Passkeys (WebAuthn).

### 2. Fee Sponsorship (Relayer)
A high-performance service that wraps user intents into fee-sponsored transactions, allowing users to transact without holding XLM.

---

## 🏁 Development

### Prerequisites
- [Rust & Soroban CLI](https://developers.stellar.org/docs/smart-contracts/getting-started/setup)
- [Node.js & npm](https://nodejs.org/)

### Build Contracts
```bash
cd contracts
cargo build --target wasm32-unknown-unknown --release
```

### Run Relayer
```bash
cd relayer
npm install
npm run dev
```

---

## 🤝 Contributing

We are building a community-driven protocol. Check out our [Contribution Guide](./CONTRIBUTING.md) to see how you can move from a **Stargazer** to a **Axis Guardian**.

---

## 📄 License

Stellar Axis Core is released under the [Apache 2.0 License](./LICENSE).
