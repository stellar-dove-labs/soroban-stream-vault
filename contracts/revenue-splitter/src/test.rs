#![cfg(test)]

use soroban_sdk::{
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    vec, Address, Env,
};

use crate::errors::SplitterError;
use crate::types::RecipientShare;
use crate::{RevenueSplitterContract, RevenueSplitterContractClient};

struct SplitterFixture<'a> {
    env: Env,
    creator: Address,
    depositor: Address,
    alice: Address,
    bob: Address,
    carol: Address,
    token_id: Address,
    splitter_id: Address,
    splitter: RevenueSplitterContractClient<'a>,
}

fn setup<'a>() -> SplitterFixture<'a> {
    let env = Env::default();
    env.mock_all_auths();

    let creator = Address::generate(&env);
    let depositor = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let carol = Address::generate(&env);

    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let token_id = sac.address();
    StellarAssetClient::new(&env, &token_id).mint(&depositor, &500_000);

    let splitter_id = env.register(RevenueSplitterContract, ());
    let splitter = RevenueSplitterContractClient::new(&env, &splitter_id);

    SplitterFixture {
        env,
        creator,
        depositor,
        alice,
        bob,
        carol,
        token_id,
        splitter_id,
        splitter,
    }
}

#[test]
fn test_create_pool_validation_guards() {
    let f = setup();

    // Empty recipients
    assert_eq!(
        f.splitter
            .try_create_pool(&f.creator, &f.token_id, &vec![&f.env]),
        Err(Ok(SplitterError::InvalidRecipientCount))
    );

    // Shares do not sum to 10,000
    let bad_sum = vec![
        &f.env,
        RecipientShare {
            address: f.alice.clone(),
            share_bps: 6_000,
        },
        RecipientShare {
            address: f.bob.clone(),
            share_bps: 3_000,
        },
    ];
    assert_eq!(
        f.splitter
            .try_create_pool(&f.creator, &f.token_id, &bad_sum),
        Err(Ok(SplitterError::InvalidTotalShares))
    );

    // Zero share
    let zero_share = vec![
        &f.env,
        RecipientShare {
            address: f.alice.clone(),
            share_bps: 10_000,
        },
        RecipientShare {
            address: f.bob.clone(),
            share_bps: 0,
        },
    ];
    assert_eq!(
        f.splitter
            .try_create_pool(&f.creator, &f.token_id, &zero_share),
        Err(Ok(SplitterError::ZeroShare))
    );

    // Duplicate recipient
    let dup = vec![
        &f.env,
        RecipientShare {
            address: f.alice.clone(),
            share_bps: 5_000,
        },
        RecipientShare {
            address: f.alice.clone(),
            share_bps: 5_000,
        },
    ];
    assert_eq!(
        f.splitter.try_create_pool(&f.creator, &f.token_id, &dup),
        Err(Ok(SplitterError::DuplicateRecipient))
    );
}

#[test]
fn test_multi_deposit_and_proportional_claims() {
    let f = setup();
    let token = TokenClient::new(&f.env, &f.token_id);

    // 50% Alice, 30% Bob, 20% Carol
    let recipients = vec![
        &f.env,
        RecipientShare {
            address: f.alice.clone(),
            share_bps: 5_000,
        },
        RecipientShare {
            address: f.bob.clone(),
            share_bps: 3_000,
        },
        RecipientShare {
            address: f.carol.clone(),
            share_bps: 2_000,
        },
    ];

    let pool_id = f.splitter.create_pool(&f.creator, &f.token_id, &recipients);
    assert_eq!(pool_id, 1);
    assert_eq!(f.splitter.pool_count(), 1);

    // Deposit #1: 10,000
    assert_eq!(f.splitter.deposit(&pool_id, &f.depositor, &10_000), 10_000);
    assert_eq!(f.splitter.claimable_amount(&pool_id, &f.alice), 5_000);
    assert_eq!(f.splitter.claimable_amount(&pool_id, &f.bob), 3_000);
    assert_eq!(f.splitter.claimable_amount(&pool_id, &f.carol), 2_000);

    // Alice claims after Deposit #1
    assert_eq!(f.splitter.claim(&pool_id, &f.alice), 5_000);
    assert_eq!(token.balance(&f.alice), 5_000);
    assert_eq!(
        f.splitter.try_claim(&pool_id, &f.alice),
        Err(Ok(SplitterError::NothingToClaim))
    );

    // Deposit #2: 20,000 (total deposited = 30,000)
    assert_eq!(f.splitter.deposit(&pool_id, &f.depositor, &20_000), 30_000);

    // Alice gets 50% of 20k = 10k; Bob gets 30% of 30k = 9k; Carol gets 20% of 30k = 6k
    assert_eq!(f.splitter.claim(&pool_id, &f.alice), 10_000);
    assert_eq!(f.splitter.claim(&pool_id, &f.bob), 9_000);
    assert_eq!(f.splitter.claim(&pool_id, &f.carol), 6_000);

    assert_eq!(token.balance(&f.alice), 15_000);
    assert_eq!(token.balance(&f.bob), 9_000);
    assert_eq!(token.balance(&f.carol), 6_000);
    assert_eq!(token.balance(&f.splitter_id), 0);
}

#[test]
fn test_update_recipient_migrates_claimed_state() {
    let f = setup();
    let token = TokenClient::new(&f.env, &f.token_id);
    let new_alice = Address::generate(&f.env);

    let recipients = vec![
        &f.env,
        RecipientShare {
            address: f.alice.clone(),
            share_bps: 7_000,
        },
        RecipientShare {
            address: f.bob.clone(),
            share_bps: 3_000,
        },
    ];
    let pool_id = f.splitter.create_pool(&f.creator, &f.token_id, &recipients);

    // Deposit 10,000 and Alice claims her 7,000
    f.splitter.deposit(&pool_id, &f.depositor, &10_000);
    assert_eq!(f.splitter.claim(&pool_id, &f.alice), 7_000);

    // Alice rotates payout address to new_alice
    f.splitter.update_recipient(&pool_id, &f.alice, &new_alice);

    // Old Alice is no longer a recipient
    assert_eq!(
        f.splitter.try_claim(&pool_id, &f.alice),
        Err(Ok(SplitterError::NotARecipient))
    );
    // New Alice inherits the 7,000 already claimed, so cannot double-claim
    assert_eq!(f.splitter.claimed_amount(&pool_id, &new_alice), 7_000);
    assert_eq!(
        f.splitter.try_claim(&pool_id, &new_alice),
        Err(Ok(SplitterError::NothingToClaim))
    );

    // On next deposit of 10,000, new_alice receives 7,000
    f.splitter.deposit(&pool_id, &f.depositor, &10_000);
    assert_eq!(f.splitter.claim(&pool_id, &new_alice), 7_000);
    assert_eq!(token.balance(&new_alice), 7_000);
}

#[test]
fn test_rounding_never_exceeds_solvency() {
    let f = setup();
    let token = TokenClient::new(&f.env, &f.token_id);

    // 33.33% / 33.33% / 33.34% split on odd amount 100
    let recipients = vec![
        &f.env,
        RecipientShare {
            address: f.alice.clone(),
            share_bps: 3_333,
        },
        RecipientShare {
            address: f.bob.clone(),
            share_bps: 3_333,
        },
        RecipientShare {
            address: f.carol.clone(),
            share_bps: 3_334,
        },
    ];
    let pool_id = f.splitter.create_pool(&f.creator, &f.token_id, &recipients);
    f.splitter.deposit(&pool_id, &f.depositor, &100);

    let a = f.splitter.claim(&pool_id, &f.alice);
    let b = f.splitter.claim(&pool_id, &f.bob);
    let c = f.splitter.claim(&pool_id, &f.carol);

    assert_eq!(a, 33);
    assert_eq!(b, 33);
    assert_eq!(c, 33);
    assert!(a + b + c <= 100);
    assert_eq!(token.balance(&f.splitter_id), 1); // 1 stroop dust safely retained
}
