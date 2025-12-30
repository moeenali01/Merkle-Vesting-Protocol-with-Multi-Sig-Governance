use anchor_lang::prelude::*;
use crate::state::ProposalAction;

#[event]
pub struct ProposalCreatedEvent {
    pub proposal: Pubkey,
    pub proposal_id: u64,
    pub action: ProposalAction,
    pub proposer: Pubkey,
    pub expiry: i64,
    pub timestamp: i64,
}

#[event]
pub struct ProposalApprovedEvent {
    pub proposal: Pubkey,
    pub approver: Pubkey,
    pub approvals_count: u8,
    pub threshold: u8,
    pub timestamp: i64,
}

#[event]
pub struct ProposalExecutedEvent {
    pub proposal: Pubkey,
    pub action: ProposalAction,
    pub executor: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct ProposalCancelledEvent {
    pub proposal: Pubkey,
    pub canceller: Pubkey,
    pub timestamp: i64,
}


#[event]
pub struct VestingAccountCreated {
    pub vesting_account: Pubkey,
    pub company_name: String,
    pub mint: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct DistributorCreated {
    pub distributor: Pubkey,
    pub vesting_account: Pubkey,
    pub merkle_root: [u8; 32],
    pub max_total_claim: u64,
    pub max_num_nodes: u64,
    pub start_vesting: i64,
    pub end_vesting: i64,
    pub timestamp: i64,
}

#[event]
pub struct Claimed {
    pub distributor: Pubkey,
    pub claimant: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct MerkleRootUpdated {
    pub distributor: Pubkey,
    pub old_root: [u8; 32],
    pub new_root: [u8; 32],
    pub timestamp: i64,
}

#[event]
pub struct DistributorClosed {
    pub distributor: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct Paused {
    pub vesting_account: Pubkey,
    pub is_paused: bool,
    pub timestamp: i64,
}
