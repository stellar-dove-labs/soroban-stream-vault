use soroban_sdk::{contractevent, Address};

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolCreated {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub creator: Address,
    pub token: Address,
    pub recipient_count: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolFunded {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub depositor: Address,
    pub amount: i128,
    pub total_deposited: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShareClaimed {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub recipient: Address,
    pub amount: i128,
    pub total_recipient_claimed: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecipientUpdated {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub old_recipient: Address,
    pub new_recipient: Address,
}
