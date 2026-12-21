use soroban_sdk::{contracttype, Address};

/// Lifecycle state of a payment stream.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum StreamStatus {
    /// Stream is actively accruing tokens according to its vesting curve.
    Active = 0,
    /// Stream accrual is temporarily frozen by the sender until resumed.
    Paused = 1,
    /// Stream was canceled early; accrued funds went to recipient and unvested funds returned to sender.
    Canceled = 2,
    /// Full stream balance has been withdrawn by the recipient.
    Completed = 3,
}

/// Vesting schedule timestamps (in Unix ledger seconds) for a payment stream.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct StreamSchedule {
    pub start_time: u64,
    pub cliff_time: u64,
    pub end_time: u64,
}

/// Persistent record for a single SEP-41 token payment stream.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stream {
    pub id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub token: Address,
    pub total_amount: i128,
    pub withdrawn_amount: i128,
    pub start_time: u64,
    pub cliff_time: u64,
    pub end_time: u64,
    /// Ledger timestamp when the stream was paused, or `0` if not paused.
    pub paused_at: u64,
    /// Total cumulative seconds the stream has spent paused after `start_time`.
    pub total_paused_duration: u64,
    pub cancelable: bool,
    pub status: StreamStatus,
}

/// Global contract configuration stored in instance storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultConfig {
    pub admin: Address,
    pub paused: bool,
    pub stream_count: u64,
}

/// Storage keys used across instance and persistent storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Config,
    Stream(u64),
    SenderStreams(Address),
    RecipientStreams(Address),
}
