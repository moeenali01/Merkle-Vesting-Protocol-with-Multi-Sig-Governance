use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod state;
pub mod instructions;

use instructions::*;
use state::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod pure_merkle_vesting {
    use super::*;
    
    pub fn initialize(
        ctx: Context<Initialize>,
        company_name: String,
        authorities: Vec<Pubkey>,
        threshold: u8,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, company_name, authorities, threshold)
    }
    
    pub fn create_distributor(
        ctx: Context<CreateDistributor>,
        merkle_root: [u8; 32],
        max_total_claim: u64,
        max_num_nodes: u64,
        start_vesting: i64,
        end_vesting: i64,
        cliff: i64,
        min_claim_interval: i64,
        revocable: bool,
    ) -> Result<()> {
        instructions::create_distributor::handler(
            ctx,
            merkle_root,
            max_total_claim,
            max_num_nodes,
            start_vesting,
            end_vesting,
            cliff,
            min_claim_interval,
            revocable,
        )
    }
    
    pub fn claim(
        ctx: Context<Claim>,
        index: u64,
        total_allocation: u64,
        start_vesting: i64,
        end_vesting: i64,
        cliff: i64,
        merkle_proof: Vec<[u8; 32]>,
    ) -> Result<()> {
        instructions::claim::handler(
            ctx,
            index,
            total_allocation,
            start_vesting,
            end_vesting,
            cliff,
            merkle_proof,
        )
    }
    
    pub fn update_merkle_root(
        ctx: Context<UpdateMerkleRoot>,
        distributor_id: u64,
        new_root: [u8; 32],
    ) -> Result<()> {
        instructions::update_merkle_root::handler(ctx, distributor_id, new_root)
    }
    
    pub fn close_distributor(
        ctx: Context<CloseDistributor>,
        distributor_id: u64,
    ) -> Result<()> {
        instructions::close_distributor::handler(ctx, distributor_id)
    }
    
    

       
    pub fn create_proposal(
        ctx: Context<CreateProposal>,
        action: ProposalAction,
        expiry_duration: i64,
    ) -> Result<()> {
        instructions::multisig::create_proposal_handler(ctx, action, expiry_duration)
    }
    
    pub fn approve_proposal(
        ctx: Context<ApproveProposal>,
        proposal_id: u64,
    ) -> Result<()> {
        instructions::multisig::approve_proposal_handler(ctx, proposal_id)
    }
    
    pub fn execute_proposal(
        ctx: Context<ExecuteProposal>,
        proposal_id: u64,
    ) -> Result<()> {
        instructions::multisig::execute_proposal_handler(ctx, proposal_id)
    }
    
    pub fn execute_proposal_with_accounts(
        ctx: Context<ExecuteProposalWithAccounts>,
        proposal_id: u64,
    ) -> Result<()> {
        instructions::multisig::execute_proposal_with_accounts_handler(ctx, proposal_id)
    }
    
    pub fn cancel_proposal(
        ctx: Context<CancelProposal>,
        proposal_id: u64,
    ) -> Result<()> {
        instructions::multisig::cancel_proposal_handler(ctx, proposal_id)
    }
}


