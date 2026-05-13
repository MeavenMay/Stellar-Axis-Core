#![no_std]
use soroban_sdk::{contract, contractimpl, Env, BytesN, Address};

#[contract]
pub struct AxisFactory;

#[contractimpl]
impl AxisFactory {
    /// Deploy a new AxisAccount for the given owner.
    pub fn deploy(env: Env, wasm_hash: BytesN<32>, owner: BytesN<32>, salt: BytesN<32>) -> Address {
        // Deploy the contract using the provided WASM hash and salt.
        let address = env.deployer().with_address(env.current_contract_address(), salt).deploy(wasm_hash);
        
        // Initialize the new account.
        // We use the dynamic contract invocation here.
        env.invoke_contract::<()>(
            &address,
            &soroban_sdk::symbol_short!("init"),
            soroban_sdk::vec![&env, owner.into()],
        );
        
        address
    }
}
