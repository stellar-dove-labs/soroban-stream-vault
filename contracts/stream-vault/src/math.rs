use crate::errors::StreamVaultError;
use crate::types::{Stream, StreamStatus};

/// Computes the total cumulative vested amount for `stream` at ledger timestamp `now`.
///
/// Accounts for cliff periods and any cumulative pause intervals without losing
/// vesting precision or allowing outflows to exceed `total_amount`.
pub fn compute_vested_amount(stream: &Stream, now: u64) -> Result<i128, StreamVaultError> {
    match stream.status {
        StreamStatus::Completed => return Ok(stream.total_amount),
        StreamStatus::Canceled => return Ok(stream.withdrawn_amount),
        StreamStatus::Active | StreamStatus::Paused => {}
    }

    let reference_time = if stream.status == StreamStatus::Paused && stream.paused_at > 0 {
        stream.paused_at
    } else {
        now
    };

    if reference_time <= stream.start_time {
        return Ok(0);
    }

    let raw_elapsed = reference_time
        .checked_sub(stream.start_time)
        .ok_or(StreamVaultError::MathOverflow)?;
    let active_elapsed = raw_elapsed.saturating_sub(stream.total_paused_duration);

    let cliff_duration = stream
        .cliff_time
        .checked_sub(stream.start_time)
        .ok_or(StreamVaultError::MathOverflow)?;
    if active_elapsed < cliff_duration {
        return Ok(0);
    }

    let total_duration = stream
        .end_time
        .checked_sub(stream.start_time)
        .ok_or(StreamVaultError::MathOverflow)?;
    if total_duration == 0 {
        return Err(StreamVaultError::InvalidSchedule);
    }

    if active_elapsed >= total_duration {
        return Ok(stream.total_amount);
    }

    let numerator = stream
        .total_amount
        .checked_mul(i128::from(active_elapsed))
        .ok_or(StreamVaultError::MathOverflow)?;
    let vested = numerator
        .checked_div(i128::from(total_duration))
        .ok_or(StreamVaultError::MathOverflow)?;

    Ok(vested.min(stream.total_amount))
}

/// Computes the amount currently available for the recipient to withdraw at `now`.
pub fn compute_withdrawable_amount(stream: &Stream, now: u64) -> Result<i128, StreamVaultError> {
    if matches!(
        stream.status,
        StreamStatus::Canceled | StreamStatus::Completed
    ) {
        return Ok(0);
    }

    let vested = compute_vested_amount(stream, now)?;
    if vested <= stream.withdrawn_amount {
        return Ok(0);
    }

    vested
        .checked_sub(stream.withdrawn_amount)
        .ok_or(StreamVaultError::MathOverflow)
}

/// Computes `(recipient_payout, sender_refund)` when canceling a stream at `now`.
///
/// Conservation invariant:
/// `stream.withdrawn_amount + recipient_payout + sender_refund == stream.total_amount`
pub fn compute_cancel_split(stream: &Stream, now: u64) -> Result<(i128, i128), StreamVaultError> {
    let vested = compute_vested_amount(stream, now)?;
    let effective_vested = vested.max(stream.withdrawn_amount);

    let recipient_payout = effective_vested
        .checked_sub(stream.withdrawn_amount)
        .ok_or(StreamVaultError::MathOverflow)?;
    let sender_refund = stream
        .total_amount
        .checked_sub(effective_vested)
        .ok_or(StreamVaultError::MathOverflow)?;

    Ok((recipient_payout, sender_refund))
}

/// Computes the additional pause duration to record when resuming a stream at `now`.
pub fn compute_pause_delta(start_time: u64, paused_at: u64, now: u64) -> u64 {
    if now <= start_time {
        return 0;
    }
    let effective_pause_start = paused_at.max(start_time);
    now.saturating_sub(effective_pause_start)
}
