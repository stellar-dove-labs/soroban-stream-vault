use soroban_sdk::{contracttype, Address, Vec};

/// 100.00% expressed in basis points.
pub const BPS_DENOMINATOR: u32 = 10_000;

/// Maximum number of recipients per split pool to bound ledger footprint.
pub const MAX_RECIPIENTS: u32 = 32;

/// A single recipient's share allocation in basis points (1 bps = 0.01%).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecipientShare {
    pub address: Address,
    pub share_bps: u32,
}

/// Persistent metadata for a revenue split pool.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitPool {
    pub id: u64,
    pub creator: Address,
    pub token: Address,
    pub total_deposited: i128,
    pub total_claimed: i128,
    pub recipients: Vec<RecipientShare>,
}

/// Storage keys for the revenue splitter contract.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    PoolCount,
    Pool(u64),
    Claimed(u64, Address),
}
