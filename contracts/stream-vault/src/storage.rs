use soroban_sdk::{Address, Env, Vec};

use crate::errors::StreamVaultError;
use crate::types::{DataKey, Stream, VaultConfig};

/// ~7 days of ledgers (assuming ~5s ledger close time).
pub const INSTANCE_TTL_THRESHOLD: u32 = 120_960;
/// ~30 days of ledgers.
pub const INSTANCE_TTL_EXTEND_TO: u32 = 518_400;

/// ~14 days of ledgers for persistent stream records.
pub const STREAM_TTL_THRESHOLD: u32 = 241_920;
/// ~60 days of ledgers for persistent stream records.
pub const STREAM_TTL_EXTEND_TO: u32 = 1_036_800;

pub fn has_config(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Config)
}

pub fn read_config(env: &Env) -> Result<VaultConfig, StreamVaultError> {
    env.storage()
        .instance()
        .get(&DataKey::Config)
        .ok_or(StreamVaultError::NotInitialized)
}

pub fn write_config(env: &Env, config: &VaultConfig) {
    env.storage().instance().set(&DataKey::Config, config);
    bump_instance(env);
}

pub fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND_TO);
}

pub fn read_stream(env: &Env, stream_id: u64) -> Result<Stream, StreamVaultError> {
    let key = DataKey::Stream(stream_id);
    let stream: Stream = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(StreamVaultError::StreamNotFound)?;
    env.storage()
        .persistent()
        .extend_ttl(&key, STREAM_TTL_THRESHOLD, STREAM_TTL_EXTEND_TO);
    Ok(stream)
}

pub fn write_stream(env: &Env, stream: &Stream) {
    let key = DataKey::Stream(stream.id);
    env.storage().persistent().set(&key, stream);
    env.storage()
        .persistent()
        .extend_ttl(&key, STREAM_TTL_THRESHOLD, STREAM_TTL_EXTEND_TO);
}

pub fn append_sender_stream(env: &Env, sender: &Address, stream_id: u64) {
    let key = DataKey::SenderStreams(sender.clone());
    let mut ids: Vec<u64> = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| Vec::new(env));
    ids.push_back(stream_id);
    env.storage().persistent().set(&key, &ids);
    env.storage()
        .persistent()
        .extend_ttl(&key, STREAM_TTL_THRESHOLD, STREAM_TTL_EXTEND_TO);
}

pub fn append_recipient_stream(env: &Env, recipient: &Address, stream_id: u64) {
    let key = DataKey::RecipientStreams(recipient.clone());
    let mut ids: Vec<u64> = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| Vec::new(env));
    ids.push_back(stream_id);
    env.storage().persistent().set(&key, &ids);
    env.storage()
        .persistent()
        .extend_ttl(&key, STREAM_TTL_THRESHOLD, STREAM_TTL_EXTEND_TO);
}

pub fn read_sender_streams(env: &Env, sender: &Address) -> Vec<u64> {
    let key = DataKey::SenderStreams(sender.clone());
    let ids: Vec<u64> = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| Vec::new(env));
    if !ids.is_empty() {
        env.storage()
            .persistent()
            .extend_ttl(&key, STREAM_TTL_THRESHOLD, STREAM_TTL_EXTEND_TO);
    }
    ids
}

pub fn read_recipient_streams(env: &Env, recipient: &Address) -> Vec<u64> {
    let key = DataKey::RecipientStreams(recipient.clone());
    let ids: Vec<u64> = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| Vec::new(env));
    if !ids.is_empty() {
        env.storage()
            .persistent()
            .extend_ttl(&key, STREAM_TTL_THRESHOLD, STREAM_TTL_EXTEND_TO);
    }
    ids
}
