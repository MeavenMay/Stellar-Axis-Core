#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, Symbol, Vec, BytesN, auth::Context};

#[contract]
pub struct AxisAccount;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Owner,
    Policy,
}

#[contractimpl]
impl AxisAccount {
    /// Initialize the account with an owner and an optional policy.
    pub fn init(env: Env, owner: BytesN<32>) {
        if env.storage().instance().has(&DataKey::Owner) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Owner, &owner);
    }

    /// The __check_auth function is the core of Soroban's native account abstraction.
    /// It is called by the host to verify that a transaction is authorized.
    #[allow(non_snake_case)]
    pub fn __check_auth(
        env: Env,
        signature: BytesN<64>,
        payload: BytesN<32>,
        _auth_context: Vec<Context>,
    ) {
        let owner: BytesN<32> = env.storage().instance().get(&DataKey::Owner).unwrap();
        
        // In a production Axis account, this would support:
        // 1. Ed25519 signatures
        // 2. Secp256r1 (Passkeys/WebAuthn)
        // 3. Multi-sig aggregation
        
        // For the MVP, we verify a standard Ed25519 signature.
        env.crypto().ed25519_verify(&owner, &payload.into(), &signature.into());
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, BytesN as _};

    #[test]
    fn test_init() {
        let env = Env::default();
        let contract_id = env.register_contract(None, AxisAccount);
        let client = AxisAccountClient::new(&env, &contract_id);

        let owner = BytesN::from_array(&env, &[0u8; 32]);
        client.init(&owner);
    }
}
