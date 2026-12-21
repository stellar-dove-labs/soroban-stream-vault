use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SplitterError {
    /// Pool must contain between 1 and MAX_RECIPIENTS recipients.
    InvalidRecipientCount = 1,
    /// Every recipient share must be strictly greater than zero basis points.
    ZeroShare = 2,
    /// Recipient shares must sum to exactly 10,000 basis points (100%).
    InvalidTotalShares = 3,
    /// Duplicate recipient address detected in pool configuration.
    DuplicateRecipient = 4,
    /// Deposit amount must be strictly positive.
    InvalidAmount = 5,
    /// Requested split pool ID does not exist.
    PoolNotFound = 6,
    /// Caller address is not a registered recipient of this pool.
    NotARecipient = 7,
    /// No claimable balance is currently available for this recipient.
    NothingToClaim = 8,
    /// Arithmetic overflow or underflow occurred.
    MathOverflow = 9,
}
