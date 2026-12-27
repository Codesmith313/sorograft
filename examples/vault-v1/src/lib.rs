//! A small vault: users deposit a token and withdraw it later, the admin sets
//! a fee. Version 1, the one "deployed". sorograft compares the two v2
//! variants next to it against this.
#![no_std]
use soroban_sdk::{contract, contracterror, contractevent, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub admin: Address,
    pub token: Address,
    pub fee_bps: u32,
}

#[contracttype]
pub enum DataKey {
    Config,
    Balance(Address),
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

    pub fn config(env: Env) -> Config {
        env.storage().instance().get(&DataKey::Config).unwrap()
    }
}
