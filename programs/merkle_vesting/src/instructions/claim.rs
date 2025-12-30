use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};
use crate::{constants::*, errors::*, events::*, state::*};

#[derive(Accounts)]
// #[instruction(index: u64, total_allocation: u64, start_vesting: i64, end_vesting: i64, cliff: i64, merkle_proof: Vec<[u8; 32]>)]

pub struct Claim<'info> {
    #[account(mut)]
    pub claimant: Signer<'info>,
    
    #[account(
        mut,
        seeds = [
            DISTRIBUTOR_SEED,
            distributor.vesting_account.as_ref(),
            &distributor.distributor_id.to_le_bytes(),
        ],
        bump = distributor.bump,
    )]
    pub distributor: Account<'info, MerkleDistributor>,
    
    #[account(
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
        constraint = !vesting_account.is_paused @ VestingError::Paused,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    pub mint: InterfaceAccount<'info, Mint>,
    
    #[account(
        mut,
        seeds = [TREASURY_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.treasury_bump,
    )]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    
    #[account(
        init_if_needed,
        payer = claimant,
        associated_token::mint = mint,
        associated_token::authority = claimant,
    )]
    pub claimant_token_account: InterfaceAccount<'info, TokenAccount>,
    
    #[account(
        init_if_needed,
        payer = claimant,
        space = ClaimStatus::INIT_SPACE,
        seeds = [
            CLAIM_STATUS_SEED,
            distributor.key().as_ref(),
            claimant.key().as_ref(),
        ],
        bump
    )]
    pub claim_status: Account<'info, ClaimStatus>,
    
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Claim>,
    index: u64,
    total_allocation: u64,
    start_vesting: i64,
    end_vesting: i64,
    cliff: i64,
    merkle_proof: Vec<[u8; 32]>,
) -> Result<()> {
    let distributor = &mut ctx.accounts.distributor;
    let claim_status = &mut ctx.accounts.claim_status;
    let vesting = &ctx.accounts.vesting_account;
    let now = Clock::get()?.unix_timestamp;
    
    // Validation
    require!(distributor.is_active, VestingError::NotActive);
    require!(now <= end_vesting, VestingError::Expired);
    require!(merkle_proof.len() <= MAX_PROOF_SIZE, VestingError::InvalidProofSize);
    
    // Initialize claim_status on first claim
    let is_first_claim = claim_status.total_allocation == 0;
    if is_first_claim {
        // Verify merkle proof
        let leaf_hash = hash_leaf(
            index,
            ctx.accounts.claimant.key(),
            total_allocation,
            start_vesting,
            end_vesting,
            cliff,
        );
        
        require!(
            verify_proof(&merkle_proof, distributor.merkle_root, leaf_hash),
            VestingError::InvalidProof
        );
        
        // Initialize
        claim_status.distributor = distributor.key();
        claim_status.claimant = ctx.accounts.claimant.key();
        claim_status.total_allocation = total_allocation;
        claim_status.total_claimed = 0;
        claim_status.last_claim_time = 0;
        claim_status.first_claimed_at = now;
        claim_status.revoked = false;
        claim_status.revoked_at = 0;
        claim_status.bump = ctx.bumps.claim_status;
        
        distributor.num_claimed += 1;
    } else {
        // Verify parameters match stored allocation
        require!(
            claim_status.total_allocation == total_allocation,
            VestingError::InvalidProof
        );
        
        // Rate limiting
        if claim_status.last_claim_time > 0 {
            let elapsed = now - claim_status.last_claim_time;
            require!(
                elapsed >= distributor.min_claim_interval,
                VestingError::RateLimited
            );
        }
    }
    
    // Check not revoked
    require!(!claim_status.revoked, VestingError::NotActive);
    
    // Check cliff (use leaf cliff, not distributor cliff for flexibility)
    require!(now >= cliff, VestingError::BeforeCliff);
    
    // Calculate vested amount (linear vesting between start and end)
    let vested_amount = if now >= end_vesting {
        total_allocation
    } else {
        let elapsed = (now - start_vesting) as u128;
        let duration = (end_vesting - start_vesting) as u128;
        ((total_allocation as u128 * elapsed) / duration) as u64
    };
    
    // Calculate claimable
    let claimable = vested_amount
        .checked_sub(claim_status.total_claimed)
        .ok_or(VestingError::Overflow)?;
    
    require!(claimable > 0, VestingError::NothingToClaim);
    
    // Check distributor limits
    let new_total_claimed = distributor.total_claimed
        .checked_add(claimable)
        .ok_or(VestingError::Overflow)?;
    require!(
        new_total_claimed <= distributor.max_total_claim,
        VestingError::InsufficientBalance
    );
    
    // Transfer tokens
    let company_name = vesting.company_name.as_bytes();
    let signer_seeds: &[&[&[u8]]] = &[
        &[TREASURY_SEED, company_name, &[vesting.treasury_bump]],
    ];
    
    let cpi_accounts = TransferChecked {
        from: ctx.accounts.treasury.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.claimant_token_account.to_account_info(),
        authority: ctx.accounts.treasury.to_account_info(),
    };
    
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );
    
    token_interface::transfer_checked(cpi_ctx, claimable, ctx.accounts.mint.decimals)?;
    
    // Update state
    claim_status.total_claimed = claim_status.total_claimed
        .checked_add(claimable)
        .ok_or(VestingError::Overflow)?;
    claim_status.last_claim_time = now;
    
    distributor.total_claimed = new_total_claimed;
    
    emit!(Claimed {
        distributor: distributor.key(),
        claimant: ctx.accounts.claimant.key(),
        amount: claimable,
        timestamp: now,
    });
    
    Ok(())
}

/// Hash leaf data (must match off-chain)
fn hash_leaf(
    index: u64,
    claimant: Pubkey,
    amount: u64,
    start: i64,
    end: i64,
    cliff: i64,
) -> [u8; 32] {
    solana_program::keccak::hashv(&[
        &index.to_le_bytes(),
        claimant.as_ref(),
        &amount.to_le_bytes(),
        &start.to_le_bytes(),
        &end.to_le_bytes(),
        &cliff.to_le_bytes(),
    ]).0
}

/// Verify merkle proof
fn verify_proof(proof: &[[u8; 32]], root: [u8; 32], leaf: [u8; 32]) -> bool {
    let mut computed = leaf;
    
    for proof_element in proof {
        computed = if computed <= *proof_element {
            solana_program::keccak::hashv(&[&computed, proof_element]).0
        } else {
            solana_program::keccak::hashv(&[proof_element, &computed]).0
        };
    }
    
    computed == root
}
