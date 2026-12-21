use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum StreamVaultError {
    /// Contract has already been initialized.
    AlreadyInitialized = 1,
    /// Contract has not been initialized yet.
    NotInitialized = 2,
    /// Deposit or withdrawal amount must be strictly positive.
    InvalidAmount = 3,
    /// Stream timestamps are invalid (requires start_time <= cliff_time <= end_time and start_time < end_time).
    InvalidSchedule = 4,
    /// Sender and recipient addresses cannot be identical.
    SameSenderAndRecipient = 5,
    /// Requested stream ID does not exist.
    StreamNotFound = 6,
    /// Operation is not allowed for the stream's current status.
    InvalidStreamStatus = 7,
    /// Stream was created as non-cancelable.
    StreamNotCancelable = 8,
    /// No withdrawable tokens are currently available.
    NothingToWithdraw = 9,
    /// Requested withdrawal exceeds currently withdrawable amount.
    ExceedsWithdrawable = 10,
    /// Arithmetic overflow or underflow occurred.
    MathOverflow = 11,
    /// Vault is globally paused by admin for new stream creation.
    VaultPaused = 12,
    /// Caller is not authorized to perform this action on the stream.
    Unauthorized = 13,
}
