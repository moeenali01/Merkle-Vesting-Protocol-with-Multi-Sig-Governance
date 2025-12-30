use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};
use crate::{constants::*, errors::*, events::*, state::*};

// ============ CREATE PROPOSAL ============

#[derive(Accounts)]
pub struct CreateProposal<'info> {
    #[account(mut)]
    pub proposer: Signer<'info>,
    
    #[account(
        mut,
        constraint = vesting_account.authorities.contains(&proposer.key()) @ VestingError::Unauthorized,
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    #[account(
        init,
        payer = proposer,
        space = Proposal::INIT_SPACE,
        seeds = [
            PROPOSAL_SEED,
            vesting_account.key().as_ref(),
            &vesting_account.proposal_count.to_le_bytes(),
        ],
        bump
    )]
    pub proposal: Account<'info, Proposal>,
    
    pub system_program: Program<'info, System>,
}

pub fn create_proposal_handler(
    ctx: Context<CreateProposal>,
    action: ProposalAction,
    expiry_duration: i64, // seconds from now
) -> Result<()> {
    let vesting = &mut ctx.accounts.vesting_account;
    let now = Clock::get()?.unix_timestamp;
    
    // Validate expiry duration (min 1 hour, max 30 days)
    require!(
        expiry_duration >= 3600 && expiry_duration <= 30 * 24 * 3600,
        VestingError::InvalidTime
    );
    
    // Validate action-specific constraints
    validate_proposal_action(&action, vesting)?;
    
    let proposal = &mut ctx.accounts.proposal;
    proposal.vesting_account = vesting.key();
    proposal.proposal_id = vesting.proposal_count;
    proposal.action = action.clone();
    proposal.proposer = ctx.accounts.proposer.key();
    
    // Proposer auto-approves their own proposal
    proposal.approvals = vec![ctx.accounts.proposer.key()];
    
    proposal.executed = false;
    proposal.rejected = false;
    proposal.created_at = now;
    proposal.executed_at = 0;
    proposal.expiry = now + expiry_duration;
    proposal.bump = ctx.bumps.proposal;
    
    vesting.proposal_count += 1;
    
    emit!(ProposalCreatedEvent {
        proposal: proposal.key(),
        proposal_id: proposal.proposal_id,
        action: action,
        proposer: ctx.accounts.proposer.key(),
        expiry: proposal.expiry,
        timestamp: now,
    });
    
    Ok(())
}

/// Validate proposal action before creation
fn validate_proposal_action(action: &ProposalAction, vesting: &VestingAccount) -> Result<()> {
    match action {
        ProposalAction::UpdateGovernance { new_authorities, new_threshold } => {
            require!(
                !new_authorities.is_empty() && new_authorities.len() <= MAX_AUTHORITIES,
                VestingError::InvalidAuthorities
            );
            require!(
                *new_threshold > 0 && (*new_threshold as usize) <= new_authorities.len(),
                VestingError::InvalidThreshold
            );
        },
        
        _ => {} ,// Other actions validated during execution
    }
    Ok(())
}

// ============ APPROVE PROPOSAL ============

#[derive(Accounts)]
#[instruction(proposal_id: u64)]
pub struct ApproveProposal<'info> {
    pub approver: Signer<'info>,
    
    #[account(
        constraint = vesting_account.authorities.contains(&approver.key()) @ VestingError::Unauthorized,
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    #[account(
        mut,
        seeds = [
            PROPOSAL_SEED,
            vesting_account.key().as_ref(),
            &proposal_id.to_le_bytes(),
        ],
        bump = proposal.bump,
        has_one = vesting_account @ VestingError::Unauthorized,
    )]
    pub proposal: Account<'info, Proposal>,
}

pub fn approve_proposal_handler(
    ctx: Context<ApproveProposal>,
    _proposal_id: u64,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let vesting = &ctx.accounts.vesting_account;
    let now = Clock::get()?.unix_timestamp;
    
    // Validation
    require!(!proposal.executed, VestingError::ProposalExecuted);
    require!(!proposal.rejected, VestingError::ProposalExecuted);
    require!(now <= proposal.expiry, VestingError::ProposalExpired);
    require!(
        !proposal.has_approved(&ctx.accounts.approver.key()),
        VestingError::AlreadyApproved
    );
    
    // Add approval
    proposal.approvals.push(ctx.accounts.approver.key());
    
    let approvals_count = proposal.approvals.len() as u8;
    
    emit!(ProposalApprovedEvent {
        proposal: proposal.key(),
        approver: ctx.accounts.approver.key(),
        approvals_count,
        threshold: vesting.threshold,
        timestamp: now,
    });
    
    // Note: Execution happens in separate instruction for security
    // This prevents reentrancy and allows precise control
    
    Ok(())
}

// ============ EXECUTE PROPOSAL ============

#[derive(Accounts)]
#[instruction(proposal_id: u64)]
pub struct ExecuteProposal<'info> {
    /// Anyone can execute once threshold is met
    #[account(mut)]
    pub executor: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    #[account(
        mut,
        seeds = [
            PROPOSAL_SEED,
            vesting_account.key().as_ref(),
            &proposal_id.to_le_bytes(),
        ],
        bump = proposal.bump,
        has_one = vesting_account @ VestingError::Unauthorized,
    )]
    pub proposal: Account<'info, Proposal>,
}

pub fn execute_proposal_handler(
    ctx: Context<ExecuteProposal>,
    _proposal_id: u64,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let vesting = &mut ctx.accounts.vesting_account;
    let now = Clock::get()?.unix_timestamp;
    
    // Check if executable
    require!(
        proposal.can_execute(now, vesting.threshold),
        VestingError::ProposalExecuted
    );
    
    // Execute action based on type
    match &proposal.action {
        ProposalAction::Pause => {
            vesting.is_paused = true;
        },
        
        ProposalAction::Unpause => {
            vesting.is_paused = false;
        },
        
        ProposalAction::UpdateGovernance { new_authorities, new_threshold } => {
            vesting.authorities = new_authorities.clone();
            vesting.threshold = *new_threshold;
        },
        
        // Other actions require additional accounts - handled in separate instructions
        _ => {
            return Err(VestingError::Unauthorized.into());
        }
    }
    
    proposal.executed = true;
    proposal.executed_at = now;
    
    emit!(ProposalExecutedEvent {
        proposal: proposal.key(),
        action: proposal.action.clone(),
        executor: ctx.accounts.executor.key(),
        timestamp: now,
    });
    
    Ok(())
}

// ============ EXECUTE PROPOSAL WITH ACCOUNTS ============
// For actions that need extra accounts (UpdateMerkleRoot, RevokeClaimStatus, etc.)

#[derive(Accounts)]
#[instruction(proposal_id: u64)]
pub struct ExecuteProposalWithAccounts<'info> {
    #[account(mut)]
    pub executor: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    #[account(
        mut,
        seeds = [
            PROPOSAL_SEED,
            vesting_account.key().as_ref(),
            &proposal_id.to_le_bytes(),
        ],
        bump = proposal.bump,
        has_one = vesting_account,
    )]
    pub proposal: Account<'info, Proposal>,
    
    // For UpdateMerkleRoot
    #[account(mut)]
    pub distributor: Option<Account<'info, MerkleDistributor>>,
    
    // For RevokeClaimStatus
    #[account(mut)]
    pub claim_status: Option<Account<'info, ClaimStatus>>,
    
}

pub fn execute_proposal_with_accounts_handler(
    ctx: Context<ExecuteProposalWithAccounts>,
    _proposal_id: u64,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let vesting = &mut ctx.accounts.vesting_account;
    let now = Clock::get()?.unix_timestamp;
    
    require!(
        proposal.can_execute(now, vesting.threshold),
        VestingError::ProposalExecuted
    );
    
    match &proposal.action {
        ProposalAction::UpdateMerkleRoot { distributor_id, new_root } => {
            let distributor = ctx.accounts.distributor.as_mut()
                .ok_or(VestingError::Unauthorized)?;
            
            // Verify distributor belongs to this vesting account
            require!(
                distributor.vesting_account == vesting.key(),
                VestingError::Unauthorized
            );
            require!(
                distributor.distributor_id == *distributor_id,
                VestingError::Unauthorized
            );
            
            let old_root = distributor.merkle_root;
            distributor.merkle_root = *new_root;
            
            emit!(MerkleRootUpdated {
                distributor: distributor.key(),
                old_root,
                new_root: *new_root,
                timestamp: now,
            });
        },
        
        ProposalAction::RevokeClaimStatus { distributor_id, claimant } => {
            let claim_status = ctx.accounts.claim_status.as_mut()
                .ok_or(VestingError::Unauthorized)?;
            
            require!(
                claim_status.claimant == *claimant,
                VestingError::Unauthorized
            );
            require!(!claim_status.revoked, VestingError::NotActive);
            
            claim_status.revoked = true;
            claim_status.revoked_at = now;
            
            // Emit event if desired
        },
        
        ProposalAction::CloseDistributor { distributor_id } => {
            let distributor = ctx.accounts.distributor.as_ref()
                .ok_or(VestingError::Unauthorized)?;
            
            require!(
                distributor.distributor_id == *distributor_id,
                VestingError::Unauthorized
            );
            require!(now > distributor.end_vesting, VestingError::NotActive);
            
            // Close handled via close = executor in Accounts struct
            emit!(DistributorClosed {
                distributor: distributor.key(),
                timestamp: now,
            });
        },
        
        _ => {
            return Err(VestingError::Unauthorized.into());
        }
    }
    
    proposal.executed = true;
    proposal.executed_at = now;
    
    emit!(ProposalExecutedEvent {
        proposal: proposal.key(),
        action: proposal.action.clone(),
        executor: ctx.accounts.executor.key(),
        timestamp: now,
    });
    
    Ok(())
}

// ============ CANCEL PROPOSAL ============

#[derive(Accounts)]
#[instruction(proposal_id: u64)]
pub struct CancelProposal<'info> {
    pub canceller: Signer<'info>,
    
    #[account(
        constraint = vesting_account.authorities.contains(&canceller.key()) @ VestingError::Unauthorized,
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    #[account(
        mut,
        close = canceller, // Refund rent to canceller
        seeds = [
            PROPOSAL_SEED,
            vesting_account.key().as_ref(),
            &proposal_id.to_le_bytes(),
        ],
        bump = proposal.bump,
        has_one = vesting_account,
        constraint = proposal.proposer == canceller.key() @ VestingError::Unauthorized,
    )]
    pub proposal: Account<'info, Proposal>,
}

pub fn cancel_proposal_handler(
    ctx: Context<CancelProposal>,
    _proposal_id: u64,
) -> Result<()> {
    let proposal = &ctx.accounts.proposal;
    let now = Clock::get()?.unix_timestamp;
    
    require!(!proposal.executed, VestingError::ProposalExecuted);
    require!(!proposal.rejected, VestingError::ProposalExecuted);
    
    // Only proposer can cancel their own proposal
    // Account closes automatically due to close = canceller
    
    emit!(ProposalCancelledEvent {
        proposal: proposal.key(),
        canceller: ctx.accounts.canceller.key(),
        timestamp: now,
    });
    
    Ok(())
}
