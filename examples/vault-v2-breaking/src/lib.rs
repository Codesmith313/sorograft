//! A small vault: users deposit a token and withdraw it later, the admin sets
//! a fee. Version 2, breaking: each change below breaks something that works on v1.
#![no_std]
use soroban_sdk::{contract, contracterror, contractevent, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub admin: Address,
    pub token: Address,
    pub fee_bps: u32,
    pub cap: i128,
}

#[contracttype]
pub enum DataKey {
    Config,
    Balance(Address, u32),
}

#[contracttype]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open = 0,
    Paused = 2,
}

#[contracterror]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    Paused = 1,
    InsufficientBalance = 2,
}

#[contractevent]
pub struct Deposited {
    #[topic]
    pub user: Address,
    pub amount: i128,
    pub memo: u32,
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        env.storage().instance().set(
            &DataKey::Config,
            &Config { admin, token, fee_bps: 0, cap: 0 },
        );
    }

    pub fn deposit(env: Env, from: Address, amount: u64) {
        from.require_auth();
        let key = DataKey::Balance(from.clone(), 0);
        let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        let amount = amount as i128;
        env.storage().persistent().set(&key, &(balance + amount));
        Deposited { user: from, amount, memo: 0 }.publish(&env);
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) -> Result<(), VaultError> {
        user.require_auth();
        let key = DataKey::Balance(user, 0);
        let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if balance < amount {
            return Err(VaultError::InsufficientBalance);
        }
        env.storage().persistent().set(&key, &(balance - amount));
        Ok(())
    }

    pub fn status(_env: Env) -> Status {
        Status::Open
    }

    pub fn config(env: Env) -> Config {
        env.storage().instance().get(&DataKey::Config).unwrap()
    }
}
