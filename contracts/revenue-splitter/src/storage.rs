use soroban_sdk::{Address, Env};

use crate::errors::SplitterError;
use crate::types::{DataKey, SplitPool};

pub const INSTANCE_TTL_THRESHOLD: u32 = 120_960;
pub const INSTANCE_TTL_EXTEND_TO: u32 = 518_400;

pub const POOL_TTL_THRESHOLD: u32 = 241_920;
pub const POOL_TTL_EXTEND_TO: u32 = 1_036_800;

pub fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND_TO);
}

pub fn read_pool_count(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&DataKey::PoolCount)
        .unwrap_or(0)
}

pub fn write_pool_count(env: &Env, count: u64) {
    env.storage().instance().set(&DataKey::PoolCount, &count);
    bump_instance(env);
}

pub fn read_pool(env: &Env, pool_id: u64) -> Result<SplitPool, SplitterError> {
    let key = DataKey::Pool(pool_id);
    let pool: SplitPool = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(SplitterError::PoolNotFound)?;
    env.storage()
        .persistent()
        .extend_ttl(&key, POOL_TTL_THRESHOLD, POOL_TTL_EXTEND_TO);
    Ok(pool)
}

pub fn write_pool(env: &Env, pool: &SplitPool) {
    let key = DataKey::Pool(pool.id);
    env.storage().persistent().set(&key, pool);
    env.storage()
        .persistent()
        .extend_ttl(&key, POOL_TTL_THRESHOLD, POOL_TTL_EXTEND_TO);
}

pub fn read_claimed(env: &Env, pool_id: u64, recipient: &Address) -> i128 {
    let key = DataKey::Claimed(pool_id, recipient.clone());
    let amount: i128 = env.storage().persistent().get(&key).unwrap_or(0);
    if amount > 0 {
        env.storage()
            .persistent()
            .extend_ttl(&key, POOL_TTL_THRESHOLD, POOL_TTL_EXTEND_TO);
    }
    amount
}

pub fn write_claimed(env: &Env, pool_id: u64, recipient: &Address, amount: i128) {
    let key = DataKey::Claimed(pool_id, recipient.clone());
    env.storage().persistent().set(&key, &amount);
    env.storage()
        .persistent()
        .extend_ttl(&key, POOL_TTL_THRESHOLD, POOL_TTL_EXTEND_TO);
}

pub fn remove_claimed(env: &Env, pool_id: u64, recipient: &Address) {
    let key = DataKey::Claimed(pool_id, recipient.clone());
    env.storage().persistent().remove(&key);
}
