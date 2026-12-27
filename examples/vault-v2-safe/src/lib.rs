//! A small vault: users deposit a token and withdraw it later, the admin sets
//! a fee. Version 2, safe: only additions. `sorograft check` calls this compatible.
#![no_std]
use soroban_sdk::{contract, contracterror, contractevent, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub token: Address,
    pub admin: Address,
    pub fee_bps: u32,
}

#[contracttype]
pub enum DataKey {
    Config,
    Balance(Address),
    // New variant: old data never used it, so nothing stored breaks.
    Paused,
}

#[contracttype]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open = 0,
    Paused = 1,
}

#[contracterror]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    InsufficientBalance = 1,
    Paused = 2,
    ZeroAmount = 3,
}

#[contractevent]
pub struct Deposited {
    #[topic]
    pub user: Address,
    pub amount: i128,
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        env.storage().instance().set(
            &DataKey::Config,
            &Config { admin, token, fee_bps: 0 },
        );
    }

    pub fn deposit(env: Env, user: Address, amount: i128) {
        user.require_auth();
        let key = DataKey::Balance(user.clone());
        let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        env.storage().persistent().set(&key, &(balance + amount));
        Deposited { user, amount }.publish(&env);
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) -> Result<(), VaultError> {
        user.require_auth();
        let key = DataKey::Balance(user);
        let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if balance < amount {
            return Err(VaultError::InsufficientBalance);
        }
        env.storage().persistent().set(&key, &(balance - amount));
        Ok(())
    }

    pub fn balance(env: Env, user: Address) -> i128 {
        env.storage().persistent().get(&DataKey::Balance(user)).unwrap_or(0)
    }

    pub fn status(_env: Env) -> Status {
        Status::Open
    }

    /// New function: additions are safe.
    pub fn total_fee_bps(env: Env) -> u32 {
        Self::config(env).fee_bps
    }

    pub fn config(env: Env) -> Config {
        env.storage().instance().get(&DataKey::Config).unwrap()
    }
}
