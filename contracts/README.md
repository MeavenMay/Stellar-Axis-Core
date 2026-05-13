# Axis Contracts

This directory contains the Soroban smart contracts that power the Stellar Axis ecosystem.

## 🏛 Architecture

### [axis-account](./axis-account)
The core smart account implementation. It uses Soroban's native account abstraction via the `__check_auth` interface. 
- **Future modules**: ZK-SNARK verification, WebAuthn (Passkeys) validation, and multi-asset fee payments.

### [axis-factory](./axis-factory)
A deployment utility that allows for deterministic account creation. This enables "Counterfactual Deployment" where a user can know their address before the account is even deployed on-chain.

## 🛠 Development

### Prerequisites
- [Rust](https://www.rust-lang.org/)
- [Soroban CLI](https://developers.stellar.org/docs/smart-contracts/getting-started/setup)

### Build
```bash
cargo build --target wasm32-unknown-unknown --release
```

### Test
```bash
cargo test
```
