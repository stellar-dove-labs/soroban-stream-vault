#![no_std]

pub mod errors;
pub mod events;
pub mod storage;
pub mod types;

use soroban_sdk::{contract, contractimpl, token::TokenClient, Address, Env, Vec};

use crate::errors::SplitterError;
use crate::events::{PoolCreated, PoolFunded, RecipientUpdated, ShareClaimed};
use crate::storage::{
    bump_instance, read_claimed, read_pool, read_pool_count, remove_claimed, write_claimed,
    write_pool, write_pool_count,
};
use crate::types::{RecipientShare, SplitPool, BPS_DENOMINATOR, MAX_RECIPIENTS};

#[contract]
pub struct RevenueSplitterContract;

#[contractimpl]
impl RevenueSplitterContract {
    /// Creates a new pull-based SEP-41 revenue split pool.
    ///
    /// Invariants enforced:
    /// - `1 <= recipients.len() <= MAX_RECIPIENTS`
    /// - Every recipient has `share_bps > 0`
    /// - No duplicate recipient addresses
    /// - Sum of all `share_bps == 10_000` (100.00%)
    pub fn create_pool(
        env: Env,
        creator: Address,
        token: Address,
        recipients: Vec<RecipientShare>,
    ) -> Result<u64, SplitterError> {
        creator.require_auth();

        let count = recipients.len();
        if count == 0 || count > MAX_RECIPIENTS {
            return Err(SplitterError::InvalidRecipientCount);
        }

        let mut total_bps: u32 = 0;
        for i in 0..count {
            let entry = recipients
                .get(i)
                .ok_or(SplitterError::InvalidRecipientCount)?;
            if entry.share_bps == 0 {
                return Err(SplitterError::ZeroShare);
            }

            // Check uniqueness against preceding entries
            for j in 0..i {
                let prev = recipients
                    .get(j)
                    .ok_or(SplitterError::InvalidRecipientCount)?;
                if prev.address == entry.address {
                    return Err(SplitterError::DuplicateRecipient);
                }
            }

            total_bps = total_bps
                .checked_add(entry.share_bps)
                .ok_or(SplitterError::MathOverflow)?;
        }

        if total_bps != BPS_DENOMINATOR {
            return Err(SplitterError::InvalidTotalShares);
        }

        let pool_id = read_pool_count(&env)
            .checked_add(1)
            .ok_or(SplitterError::MathOverflow)?;

        let pool = SplitPool {
            id: pool_id,
            creator: creator.clone(),
            token: token.clone(),
            total_deposited: 0,
            total_claimed: 0,
            recipients,
        };

        write_pool_count(&env, pool_id);
        write_pool(&env, &pool);

        PoolCreated {
            pool_id,
            creator,
            token,
            recipient_count: count,
        }
        .publish(&env);

        Ok(pool_id)
    }

    /// Deposits SEP-41 tokens into an existing split pool in O(1) storage operations.
    pub fn deposit(
        env: Env,
        pool_id: u64,
        depositor: Address,
        amount: i128,
    ) -> Result<i128, SplitterError> {
        bump_instance(&env);
        if amount <= 0 {
            return Err(SplitterError::InvalidAmount);
        }

        depositor.require_auth();

        let mut pool = read_pool(&env, pool_id)?;
        let new_total = pool
            .total_deposited
            .checked_add(amount)
            .ok_or(SplitterError::MathOverflow)?;
        pool.total_deposited = new_total;

        let token = pool.token.clone();
        write_pool(&env, &pool);

        let token_client = TokenClient::new(&env, &token);
        token_client.transfer(&depositor, env.current_contract_address(), &amount);

        PoolFunded {
            pool_id,
            depositor,
            amount,
            total_deposited: new_total,
        }
        .publish(&env);

        Ok(new_total)
    }

    /// Pulls all unclaimed accrued shares for `recipient` from `pool_id`.
    pub fn claim(env: Env, pool_id: u64, recipient: Address) -> Result<i128, SplitterError> {
        bump_instance(&env);
        recipient.require_auth();

        let mut pool = read_pool(&env, pool_id)?;
        let share_bps = find_recipient_bps(&pool, &recipient)?;

        let already_claimed = read_claimed(&env, pool_id, &recipient);
        let claimable = compute_claimable(pool.total_deposited, share_bps, already_claimed)?;
        if claimable <= 0 {
            return Err(SplitterError::NothingToClaim);
        }

        let new_recipient_claimed = already_claimed
            .checked_add(claimable)
            .ok_or(SplitterError::MathOverflow)?;
        pool.total_claimed = pool
            .total_claimed
            .checked_add(claimable)
            .ok_or(SplitterError::MathOverflow)?;

        let token = pool.token.clone();

        // Checks-Effects-Interactions: update balances before transfer
        write_claimed(&env, pool_id, &recipient, new_recipient_claimed);
        write_pool(&env, &pool);

        let token_client = TokenClient::new(&env, &token);
        token_client.transfer(&env.current_contract_address(), &recipient, &claimable);

        ShareClaimed {
            pool_id,
            recipient,
            amount: claimable,
            total_recipient_claimed: new_recipient_claimed,
        }
        .publish(&env);

        Ok(claimable)
    }

    /// Allows an existing recipient to rotate their payout address while preserving
    /// their exact share and claimed accounting.
    pub fn update_recipient(
        env: Env,
        pool_id: u64,
        current_recipient: Address,
        new_recipient: Address,
    ) -> Result<(), SplitterError> {
        bump_instance(&env);
        current_recipient.require_auth();

        let mut pool = read_pool(&env, pool_id)?;
        let mut found_index: Option<u32> = None;

        for i in 0..pool.recipients.len() {
            let entry = pool
                .recipients
                .get(i)
                .ok_or(SplitterError::InvalidRecipientCount)?;
            if entry.address == new_recipient {
                return Err(SplitterError::DuplicateRecipient);
            }
            if entry.address == current_recipient {
                found_index = Some(i);
            }
        }

        let idx = found_index.ok_or(SplitterError::NotARecipient)?;
        let mut updated = pool
            .recipients
            .get(idx)
            .ok_or(SplitterError::NotARecipient)?;
        updated.address = new_recipient.clone();
        pool.recipients.set(idx, updated);

        let migrated_claimed = read_claimed(&env, pool_id, &current_recipient);
        remove_claimed(&env, pool_id, &current_recipient);
        if migrated_claimed > 0 {
            write_claimed(&env, pool_id, &new_recipient, migrated_claimed);
        }
        write_pool(&env, &pool);

        RecipientUpdated {
            pool_id,
            old_recipient: current_recipient,
            new_recipient,
        }
        .publish(&env);

        Ok(())
    }

    /// Returns the split pool state and recipient table.
    pub fn get_pool(env: Env, pool_id: u64) -> Result<SplitPool, SplitterError> {
        read_pool(&env, pool_id)
    }

    /// Returns total number of created pools.
    pub fn pool_count(env: Env) -> u64 {
        read_pool_count(&env)
    }

    /// Returns how much `recipient` can currently claim from `pool_id`.
    pub fn claimable_amount(
        env: Env,
        pool_id: u64,
        recipient: Address,
    ) -> Result<i128, SplitterError> {
        let pool = read_pool(&env, pool_id)?;
        let share_bps = find_recipient_bps(&pool, &recipient)?;
        let already_claimed = read_claimed(&env, pool_id, &recipient);
        compute_claimable(pool.total_deposited, share_bps, already_claimed)
    }

    /// Returns cumulative amount already claimed by `recipient` from `pool_id`.
    pub fn claimed_amount(env: Env, pool_id: u64, recipient: Address) -> i128 {
        read_claimed(&env, pool_id, &recipient)
    }
}

fn find_recipient_bps(pool: &SplitPool, recipient: &Address) -> Result<u32, SplitterError> {
    for i in 0..pool.recipients.len() {
        if let Some(entry) = pool.recipients.get(i) {
            if &entry.address == recipient {
                return Ok(entry.share_bps);
            }
        }
    }
    Err(SplitterError::NotARecipient)
}

fn compute_claimable(
    total_deposited: i128,
    share_bps: u32,
    already_claimed: i128,
) -> Result<i128, SplitterError> {
    let entitled = total_deposited
        .checked_mul(i128::from(share_bps))
        .ok_or(SplitterError::MathOverflow)?
        .checked_div(i128::from(BPS_DENOMINATOR))
        .ok_or(SplitterError::MathOverflow)?;

    if entitled <= already_claimed {
        return Ok(0);
    }

    entitled
        .checked_sub(already_claimed)
        .ok_or(SplitterError::MathOverflow)
}

#[cfg(test)]
mod test;
