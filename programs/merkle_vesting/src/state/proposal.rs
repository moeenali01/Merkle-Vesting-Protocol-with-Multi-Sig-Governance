use anchor_lang::prelude::*;
use crate::constants::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, InitSpace)]
pub enum ProposalAction {
    Pause,
    Unpause,
    UpdateMerkleRoot { distributor_id: u64, new_root: [u8; 32] },
    CloseDistributor { distributor_id: u64 },
    UpdateGovernance { 
        #[max_len(MAX_AUTHORITIES)]
        new_authorities: Vec<Pubkey>, 
        new_threshold: u8 
    },
    RevokeClaimStatus { distributor_id: u64, claimant: Pubkey },
}

#[account]
#[derive(InitSpace)]
pub struct Proposal {
    pub vesting_account: Pubkey,
    pub proposal_id: u64,
    pub action: ProposalAction,
    pub proposer: Pubkey,
    #[max_len(MAX_AUTHORITIES)]
    pub approvals: Vec<Pubkey>,
    pub executed: bool,
    pub rejected: bool,
    pub created_at: i64,
    pub executed_at: i64,
    pub expiry: i64,
    pub bump: u8,
}

impl Proposal {
    /// Check if proposal can be executed
    pub fn can_execute(&self, now: i64, threshold: u8) -> bool {
        !self.executed 
        && !self.rejected 
        && now <= self.expiry
        && self.approvals.len() >= threshold as usize
    }
    
    /// Check if authority already approved
    pub fn has_approved(&self, authority: &Pubkey) -> bool {
        self.approvals.contains(authority)
    }
}
