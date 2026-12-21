#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

use crate::errors::StreamVaultError;
use crate::types::{StreamSchedule, StreamStatus};
use crate::{StreamVaultContract, StreamVaultContractClient};

fn schedule(start_time: u64, cliff_time: u64, end_time: u64) -> StreamSchedule {
    StreamSchedule {
        start_time,
        cliff_time,
        end_time,
    }
}

struct TestFixture<'a> {
    env: Env,
    admin: Address,
    sender: Address,
    recipient: Address,
    token_id: Address,
    vault_id: Address,
    vault: StreamVaultContractClient<'a>,
}

fn setup<'a>() -> TestFixture<'a> {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);

    let admin = Address::generate(&env);
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);

    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let token_id = sac.address();
    StellarAssetClient::new(&env, &token_id).mint(&sender, &100_000);

    let vault_id = env.register(StreamVaultContract, ());
    let vault = StreamVaultContractClient::new(&env, &vault_id);
    vault.initialize(&admin);

    TestFixture {
        env,
        admin,
        sender,
        recipient,
        token_id,
        vault_id,
        vault,
    }
}

#[test]
fn test_initialize_twice_fails() {
    let f = setup();
    let res = f.vault.try_initialize(&f.admin);
    assert_eq!(res, Err(Ok(StreamVaultError::AlreadyInitialized)));
}

#[test]
fn test_create_stream_validation_guards() {
    let f = setup();

    // Zero / negative amount
    assert_eq!(
        f.vault.try_create_stream(
            &f.sender,
            &f.recipient,
            &f.token_id,
            &0,
            &schedule(1_000, 1_000, 2_000),
            &true,
        ),
        Err(Ok(StreamVaultError::InvalidAmount))
    );

    // Same sender and recipient
    assert_eq!(
        f.vault.try_create_stream(
            &f.sender,
            &f.sender,
            &f.token_id,
            &1_000,
            &schedule(1_000, 1_000, 2_000),
            &true,
        ),
        Err(Ok(StreamVaultError::SameSenderAndRecipient))
    );

    // Invalid schedule: start >= end
    assert_eq!(
        f.vault.try_create_stream(
            &f.sender,
            &f.recipient,
            &f.token_id,
            &1_000,
            &schedule(2_000, 2_000, 2_000),
            &true,
        ),
        Err(Ok(StreamVaultError::InvalidSchedule))
    );

    // Invalid schedule: cliff before start
    assert_eq!(
        f.vault.try_create_stream(
            &f.sender,
            &f.recipient,
            &f.token_id,
            &1_000,
            &schedule(1_500, 1_200, 2_500),
            &true,
        ),
        Err(Ok(StreamVaultError::InvalidSchedule))
    );

    // Invalid schedule: cliff after end
    assert_eq!(
        f.vault.try_create_stream(
            &f.sender,
            &f.recipient,
            &f.token_id,
            &1_000,
            &schedule(1_500, 3_000, 2_500),
            &true,
        ),
        Err(Ok(StreamVaultError::InvalidSchedule))
    );
}

#[test]
fn test_cliff_and_linear_vesting_withdrawals() {
    let f = setup();
    let token = TokenClient::new(&f.env, &f.token_id);

    // Stream 10,000 from t=1000..2000 with cliff at t=1250 (25%)
    let stream_id = f.vault.create_stream(
        &f.sender,
        &f.recipient,
        &f.token_id,
        &10_000,
        &schedule(1_000, 1_250, 2_000),
        &true,
    );
    assert_eq!(stream_id, 1);
    assert_eq!(token.balance(&f.vault_id), 10_000);
    assert_eq!(token.balance(&f.sender), 90_000);

    // Index queries reflect stream
    assert_eq!(f.vault.get_sender_streams(&f.sender).len(), 1);
    assert_eq!(f.vault.get_recipient_streams(&f.recipient).len(), 1);

    // Before cliff: 0 vested, withdrawal rejected
    f.env.ledger().set_timestamp(1_249);
    assert_eq!(f.vault.vested_amount(&stream_id), 0);
    assert_eq!(f.vault.withdrawable_amount(&stream_id), 0);
    assert_eq!(
        f.vault.try_withdraw(&stream_id, &0),
        Err(Ok(StreamVaultError::NothingToWithdraw))
    );

    // Exactly at cliff (t=1250 -> 25% = 2,500)
    f.env.ledger().set_timestamp(1_250);
    assert_eq!(f.vault.vested_amount(&stream_id), 2_500);
    assert_eq!(f.vault.withdrawable_amount(&stream_id), 2_500);

    // Requesting more than available fails
    assert_eq!(
        f.vault.try_withdraw(&stream_id, &2_501),
        Err(Ok(StreamVaultError::ExceedsWithdrawable))
    );

    // Partial withdrawal of 1,000
    let paid = f.vault.withdraw(&stream_id, &1_000);
    assert_eq!(paid, 1_000);
    assert_eq!(token.balance(&f.recipient), 1_000);
    assert_eq!(f.vault.withdrawable_amount(&stream_id), 1_500);

    // Midpoint (t=1500 -> 50% = 5,000 vested, 4,000 remaining withdrawable)
    f.env.ledger().set_timestamp(1_500);
    assert_eq!(f.vault.vested_amount(&stream_id), 5_000);
    let paid_all = f.vault.withdraw(&stream_id, &0);
    assert_eq!(paid_all, 4_000);
    assert_eq!(token.balance(&f.recipient), 5_000);

    // Past end (t=3000 -> 100% = 10,000 vested, 5,000 left)
    f.env.ledger().set_timestamp(3_000);
    let final_paid = f.vault.withdraw(&stream_id, &0);
    assert_eq!(final_paid, 5_000);
    assert_eq!(token.balance(&f.recipient), 10_000);
    assert_eq!(token.balance(&f.vault_id), 0);

    let stream = f.vault.get_stream(&stream_id);
    assert_eq!(stream.status, StreamStatus::Completed);
    assert_eq!(
        f.vault.try_withdraw(&stream_id, &0),
        Err(Ok(StreamVaultError::InvalidStreamStatus))
    );
}

#[test]
fn test_pause_and_resume_freezes_vesting_cleanly() {
    let f = setup();

    // Stream 4,000 over 400s: start=1000, cliff=1100, end=1400
    let stream_id = f.vault.create_stream(
        &f.sender,
        &f.recipient,
        &f.token_id,
        &4_000,
        &schedule(1_000, 1_100, 1_400),
        &true,
    );

    // Advance to t=1100 -> active_elapsed=100 -> vested=1,000
    f.env.ledger().set_timestamp(1_100);
    assert_eq!(f.vault.vested_amount(&stream_id), 1_000);

    // Pause at t=1100
    f.vault.pause_stream(&stream_id);
    assert_eq!(f.vault.get_stream(&stream_id).status, StreamStatus::Paused);

    // Advance to t=1300 while paused -> vested stays frozen at 1,000
    f.env.ledger().set_timestamp(1_300);
    assert_eq!(f.vault.vested_amount(&stream_id), 1_000);

    // Recipient can still withdraw already-vested funds while paused
    let withdrawn = f.vault.withdraw(&stream_id, &1_000);
    assert_eq!(withdrawn, 1_000);
    assert_eq!(f.vault.withdrawable_amount(&stream_id), 0);

    // Resume at t=1300 (paused for 200s) -> seamless continuity, 0 new accrual yet
    f.vault.resume_stream(&stream_id);
    let resumed = f.vault.get_stream(&stream_id);
    assert_eq!(resumed.status, StreamStatus::Active);
    assert_eq!(resumed.total_paused_duration, 200);
    assert_eq!(f.vault.vested_amount(&stream_id), 1_000);

    // Advance 100s to t=1400 -> active_elapsed = 400 - 200 = 200 -> 50% vested = 2,000
    f.env.ledger().set_timestamp(1_400);
    assert_eq!(f.vault.vested_amount(&stream_id), 2_000);
    assert_eq!(f.vault.withdrawable_amount(&stream_id), 1_000);

    // Full vesting now completes at t=1600 (1400 + 200s pause)
    f.env.ledger().set_timestamp(1_600);
    assert_eq!(f.vault.vested_amount(&stream_id), 4_000);
    assert_eq!(f.vault.withdraw(&stream_id, &0), 3_000);
    assert_eq!(
        f.vault.get_stream(&stream_id).status,
        StreamStatus::Completed
    );
}

#[test]
fn test_cancel_stream_conserves_exact_total_amount() {
    let f = setup();
    let token = TokenClient::new(&f.env, &f.token_id);

    // Non-divisible amount (10,003 over 1000s) to verify zero-dust conservation
    let total = 10_003_i128;
    let stream_id = f.vault.create_stream(
        &f.sender,
        &f.recipient,
        &f.token_id,
        &total,
        &schedule(1_000, 1_000, 2_000),
        &true,
    );

    // Partial withdraw at t=1333
    f.env.ledger().set_timestamp(1_333);
    let w1 = f.vault.withdraw(&stream_id, &1_000);
    assert_eq!(w1, 1_000);

    // Cancel at t=1777
    f.env.ledger().set_timestamp(1_777);
    let (recipient_payout, sender_refund) = f.vault.cancel_stream(&stream_id);

    // Conservation invariant: withdrawn + recipient_payout + sender_refund == total
    assert_eq!(w1 + recipient_payout + sender_refund, total);
    assert_eq!(token.balance(&f.recipient), w1 + recipient_payout);
    assert_eq!(token.balance(&f.sender), 100_000 - total + sender_refund);
    assert_eq!(token.balance(&f.vault_id), 0);
    assert_eq!(
        f.vault.get_stream(&stream_id).status,
        StreamStatus::Canceled
    );
}

#[test]
fn test_non_cancelable_stream_cannot_be_paused_or_canceled() {
    let f = setup();
    let stream_id = f.vault.create_stream(
        &f.sender,
        &f.recipient,
        &f.token_id,
        &5_000,
        &schedule(1_000, 1_000, 2_000),
        &false,
    );

    assert_eq!(
        f.vault.try_pause_stream(&stream_id),
        Err(Ok(StreamVaultError::StreamNotCancelable))
    );
    assert_eq!(
        f.vault.try_cancel_stream(&stream_id),
        Err(Ok(StreamVaultError::StreamNotCancelable))
    );
}

#[test]
fn test_top_up_and_vault_pause_circuit_breaker() {
    let f = setup();
    let token = TokenClient::new(&f.env, &f.token_id);

    let stream_id = f.vault.create_stream(
        &f.sender,
        &f.recipient,
        &f.token_id,
        &10_000,
        &schedule(1_000, 1_000, 2_000),
        &true,
    );

    // Top up by 5,000 -> total becomes 15,000
    let new_total = f.vault.top_up(&stream_id, &5_000);
    assert_eq!(new_total, 15_000);
    assert_eq!(token.balance(&f.vault_id), 15_000);

    // Admin pauses new stream creation
    f.vault.set_vault_paused(&true);
    assert_eq!(
        f.vault.try_create_stream(
            &f.sender,
            &f.recipient,
            &f.token_id,
            &1_000,
            &schedule(1_000, 1_000, 2_000),
            &true,
        ),
        Err(Ok(StreamVaultError::VaultPaused))
    );

    // Existing stream withdrawals still succeed while vault creation is paused
    f.env.ledger().set_timestamp(2_000);
    assert_eq!(f.vault.withdraw(&stream_id, &0), 15_000);
    assert_eq!(token.balance(&f.recipient), 15_000);
}
