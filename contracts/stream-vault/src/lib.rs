#![no_std]

pub mod errors;
pub mod events;
pub mod math;
pub mod storage;
pub mod types;

use soroban_sdk::{contract, contractimpl, token::TokenClient, Address, Env, Vec};

use crate::errors::StreamVaultError;
use crate::events::{
    StreamCanceled, StreamCreated, StreamPaused, StreamResumed, StreamToppedUp, StreamWithdrawn,
};
use crate::math::{
    compute_cancel_split, compute_pause_delta, compute_vested_amount, compute_withdrawable_amount,
};
use crate::storage::{
    append_recipient_stream, append_sender_stream, bump_instance, has_config, read_config,
    read_recipient_streams, read_sender_streams, read_stream, write_config, write_stream,
};
use crate::types::{Stream, StreamSchedule, StreamStatus, VaultConfig};

#[contract]
pub struct StreamVaultContract;

#[contractimpl]
impl StreamVaultContract {
    /// Initializes the vault with an `admin` address. Can only be called once.
    pub fn initialize(env: Env, admin: Address) -> Result<(), StreamVaultError> {
        if has_config(&env) {
            return Err(StreamVaultError::AlreadyInitialized);
        }
        admin.require_auth();

        let config = VaultConfig {
            admin,
            paused: false,
            stream_count: 0,
        };
        write_config(&env, &config);
        Ok(())
    }

    /// Admin circuit breaker to pause or unpause new stream creation.
    /// Existing streams remain withdrawable even when the vault is paused.
    pub fn set_vault_paused(env: Env, paused: bool) -> Result<(), StreamVaultError> {
        let mut config = read_config(&env)?;
        config.admin.require_auth();
        config.paused = paused;
        write_config(&env, &config);
        Ok(())
    }

    /// Creates a new SEP-41 token payment stream funded upfront by `sender`.
    ///
    /// Schedule invariants:
    /// - `total_amount > 0`
    /// - `sender != recipient`
    /// - `start_time <= cliff_time <= end_time` and `start_time < end_time`
    pub fn create_stream(
        env: Env,
        sender: Address,
        recipient: Address,
        token: Address,
        total_amount: i128,
        schedule: StreamSchedule,
        cancelable: bool,
    ) -> Result<u64, StreamVaultError> {
        let mut config = read_config(&env)?;
        if config.paused {
            return Err(StreamVaultError::VaultPaused);
        }

        sender.require_auth();

        let StreamSchedule {
            start_time,
            cliff_time,
            end_time,
        } = schedule;

        if total_amount <= 0 {
            return Err(StreamVaultError::InvalidAmount);
        }
        if sender == recipient {
            return Err(StreamVaultError::SameSenderAndRecipient);
        }
        if start_time >= end_time || cliff_time < start_time || cliff_time > end_time {
            return Err(StreamVaultError::InvalidSchedule);
        }

        let stream_id = config
            .stream_count
            .checked_add(1)
            .ok_or(StreamVaultError::MathOverflow)?;
        config.stream_count = stream_id;

        let stream = Stream {
            id: stream_id,
            sender: sender.clone(),
            recipient: recipient.clone(),
            token: token.clone(),
            total_amount,
            withdrawn_amount: 0,
            start_time,
            cliff_time,
            end_time,
            paused_at: 0,
            total_paused_duration: 0,
            cancelable,
            status: StreamStatus::Active,
        };

        // Effects before interaction
        write_config(&env, &config);
        write_stream(&env, &stream);
        append_sender_stream(&env, &sender, stream_id);
        append_recipient_stream(&env, &recipient, stream_id);

        // Lock tokens into contract custody
        let token_client = TokenClient::new(&env, &token);
        token_client.transfer(&sender, env.current_contract_address(), &total_amount);

        StreamCreated {
            stream_id,
            sender,
            recipient,
            token,
            total_amount,
            start_time,
            cliff_time,
            end_time,
            cancelable,
        }
        .publish(&env);

        Ok(stream_id)
    }

    /// Withdraws vested tokens to the stream's `recipient`.
    ///
    /// Pass `requested_amount == 0` to withdraw the entire currently withdrawable balance,
    /// or a positive amount `<= withdrawable_amount` for a partial withdrawal.
    pub fn withdraw(
        env: Env,
        stream_id: u64,
        requested_amount: i128,
    ) -> Result<i128, StreamVaultError> {
        bump_instance(&env);
        let mut stream = read_stream(&env, stream_id)?;
        stream.recipient.require_auth();

        if requested_amount < 0 {
            return Err(StreamVaultError::InvalidAmount);
        }
        if matches!(
            stream.status,
            StreamStatus::Canceled | StreamStatus::Completed
        ) {
            return Err(StreamVaultError::InvalidStreamStatus);
        }

        let now = env.ledger().timestamp();
        let available = compute_withdrawable_amount(&stream, now)?;
        if available <= 0 {
            return Err(StreamVaultError::NothingToWithdraw);
        }

        let payout = if requested_amount == 0 {
            available
        } else {
            if requested_amount > available {
                return Err(StreamVaultError::ExceedsWithdrawable);
            }
            requested_amount
        };

        stream.withdrawn_amount = stream
            .withdrawn_amount
            .checked_add(payout)
            .ok_or(StreamVaultError::MathOverflow)?;

        let remaining = stream
            .total_amount
            .checked_sub(stream.withdrawn_amount)
            .ok_or(StreamVaultError::MathOverflow)?;

        if remaining == 0 {
            stream.status = StreamStatus::Completed;
            stream.paused_at = 0;
        }

        let recipient = stream.recipient.clone();
        let token = stream.token.clone();

        // Checks-Effects-Interactions: persist state before external token transfer
        write_stream(&env, &stream);

        let token_client = TokenClient::new(&env, &token);
        token_client.transfer(&env.current_contract_address(), &recipient, &payout);

        StreamWithdrawn {
            stream_id,
            recipient,
            amount: payout,
            remaining,
        }
        .publish(&env);

        Ok(payout)
    }

    /// Allows the stream `sender` to add additional tokens to an Active or Paused stream.
    pub fn top_up(env: Env, stream_id: u64, added_amount: i128) -> Result<i128, StreamVaultError> {
        bump_instance(&env);
        if added_amount <= 0 {
            return Err(StreamVaultError::InvalidAmount);
        }

        let mut stream = read_stream(&env, stream_id)?;
        stream.sender.require_auth();

        if !matches!(stream.status, StreamStatus::Active | StreamStatus::Paused) {
            return Err(StreamVaultError::InvalidStreamStatus);
        }

        let new_total = stream
            .total_amount
            .checked_add(added_amount)
            .ok_or(StreamVaultError::MathOverflow)?;
        stream.total_amount = new_total;

        let sender = stream.sender.clone();
        let token = stream.token.clone();

        write_stream(&env, &stream);

        let token_client = TokenClient::new(&env, &token);
        token_client.transfer(&sender, env.current_contract_address(), &added_amount);

        StreamToppedUp {
            stream_id,
            sender,
            added_amount,
            new_total_amount: new_total,
        }
        .publish(&env);

        Ok(new_total)
    }

    /// Freezes vesting accrual for an Active, cancelable stream. Callable only by `sender`.
    pub fn pause_stream(env: Env, stream_id: u64) -> Result<(), StreamVaultError> {
        bump_instance(&env);
        let mut stream = read_stream(&env, stream_id)?;
        stream.sender.require_auth();

        if !stream.cancelable {
            return Err(StreamVaultError::StreamNotCancelable);
        }
        if stream.status != StreamStatus::Active {
            return Err(StreamVaultError::InvalidStreamStatus);
        }

        let now = env.ledger().timestamp();
        stream.status = StreamStatus::Paused;
        stream.paused_at = now;
        write_stream(&env, &stream);

        StreamPaused {
            stream_id,
            paused_at: now,
        }
        .publish(&env);

        Ok(())
    }

    /// Resumes a Paused stream, recording the paused interval so no vesting is lost or jumped.
    pub fn resume_stream(env: Env, stream_id: u64) -> Result<(), StreamVaultError> {
        bump_instance(&env);
        let mut stream = read_stream(&env, stream_id)?;
        stream.sender.require_auth();

        if stream.status != StreamStatus::Paused {
            return Err(StreamVaultError::InvalidStreamStatus);
        }

        let now = env.ledger().timestamp();
        let pause_delta = compute_pause_delta(stream.start_time, stream.paused_at, now);
        stream.total_paused_duration = stream
            .total_paused_duration
            .checked_add(pause_delta)
            .ok_or(StreamVaultError::MathOverflow)?;
        stream.paused_at = 0;
        stream.status = StreamStatus::Active;

        let total_paused = stream.total_paused_duration;
        write_stream(&env, &stream);

        StreamResumed {
            stream_id,
            resumed_at: now,
            total_paused_duration: total_paused,
        }
        .publish(&env);

        Ok(())
    }

    /// Cancels a cancelable Active or Paused stream.
    ///
    /// Settles all accrued-but-unwithdrawn funds to `recipient` and refunds the unvested
    /// balance back to `sender`. Returns `(recipient_payout, sender_refund)`.
    pub fn cancel_stream(env: Env, stream_id: u64) -> Result<(i128, i128), StreamVaultError> {
        bump_instance(&env);
        let mut stream = read_stream(&env, stream_id)?;
        stream.sender.require_auth();

        if !stream.cancelable {
            return Err(StreamVaultError::StreamNotCancelable);
        }
        if !matches!(stream.status, StreamStatus::Active | StreamStatus::Paused) {
            return Err(StreamVaultError::InvalidStreamStatus);
        }

        let now = env.ledger().timestamp();
        let (recipient_payout, sender_refund) = compute_cancel_split(&stream, now)?;

        stream.withdrawn_amount = stream
            .withdrawn_amount
            .checked_add(recipient_payout)
            .ok_or(StreamVaultError::MathOverflow)?;
        stream.paused_at = 0;
        stream.status = StreamStatus::Canceled;

        let sender = stream.sender.clone();
        let recipient = stream.recipient.clone();
        let token = stream.token.clone();

        // Persist finalized state before external transfers
        write_stream(&env, &stream);

        let token_client = TokenClient::new(&env, &token);
        let vault_addr = env.current_contract_address();

        if recipient_payout > 0 {
            token_client.transfer(&vault_addr, &recipient, &recipient_payout);
        }
        if sender_refund > 0 {
            token_client.transfer(&vault_addr, &sender, &sender_refund);
        }

        StreamCanceled {
            stream_id,
            sender,
            recipient,
            recipient_payout,
            sender_refund,
        }
        .publish(&env);

        Ok((recipient_payout, sender_refund))
    }

    /// Returns global vault configuration.
    pub fn get_config(env: Env) -> Result<VaultConfig, StreamVaultError> {
        read_config(&env)
    }

    /// Returns full metadata and state for a stream.
    pub fn get_stream(env: Env, stream_id: u64) -> Result<Stream, StreamVaultError> {
        read_stream(&env, stream_id)
    }

    /// Returns cumulative vested tokens for `stream_id` at the current ledger timestamp.
    pub fn vested_amount(env: Env, stream_id: u64) -> Result<i128, StreamVaultError> {
        let stream = read_stream(&env, stream_id)?;
        compute_vested_amount(&stream, env.ledger().timestamp())
    }

    /// Returns currently withdrawable tokens for `stream_id` at the current ledger timestamp.
    pub fn withdrawable_amount(env: Env, stream_id: u64) -> Result<i128, StreamVaultError> {
        let stream = read_stream(&env, stream_id)?;
        compute_withdrawable_amount(&stream, env.ledger().timestamp())
    }

    /// Lists all stream IDs created by `sender`.
    pub fn get_sender_streams(env: Env, sender: Address) -> Vec<u64> {
        read_sender_streams(&env, &sender)
    }

    /// Lists all stream IDs assigned to `recipient`.
    pub fn get_recipient_streams(env: Env, recipient: Address) -> Vec<u64> {
        read_recipient_streams(&env, &recipient)
    }
}

#[cfg(test)]
mod test;
