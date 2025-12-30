use anchor_lang::prelude::*;
use anchor_spl::token_interface::TokenAccount;
use crate::{constants::*, errors::*, events::*, state::*};

#[derive(Accounts)]
#[instruction(max_total_claim: u64)]
pub struct CreateDistributor<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    
    #[account(
        mut,
        constraint = vesting_account.authorities.contains(&owner.key()) @ VestingError::Unauthorized,
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    #[account(
        constraint = treasury.amount >= max_total_claim @ VestingError::InsufficientBalance,
        seeds = [TREASURY_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.treasury_bump,
    )]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    
    #[account(
        init,
        payer = owner,
        space = MerkleDistributor::INIT_SPACE,
        seeds = [
            DISTRIBUTOR_SEED,
            vesting_account.key().as_ref(),
            &vesting_account.distributor_count.to_le_bytes(),
        ],
        bump
    )]
    pub distributor: Account<'info, MerkleDistributor>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(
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
    let vesting = &mut ctx.accounts.vesting_account;
    let now = Clock::get()?.unix_timestamp;
    
    // Validation
    require!(!vesting.is_paused, VestingError::Paused);
    require!(max_total_claim > 0, VestingError::ZeroAmount);
    require!(max_num_nodes > 0, VestingError::ZeroAmount);
    require!(
        start_vesting >= now && end_vesting > start_vesting && 
        cliff >= start_vesting && cliff <= end_vesting,
        VestingError::InvalidTime
    );
    
    let distributor = &mut ctx.accounts.distributor;
    distributor.vesting_account = vesting.key();
    distributor.distributor_id = vesting.distributor_count;
    distributor.merkle_root = merkle_root;
    distributor.mint = vesting.mint;
    distributor.max_total_claim = max_total_claim;
    distributor.max_num_nodes = max_num_nodes;
    distributor.total_claimed = 0;
    distributor.num_claimed = 0;
    distributor.start_vesting = start_vesting;
    distributor.end_vesting = end_vesting;
    distributor.cliff = cliff;
    distributor.min_claim_interval = min_claim_interval;
    distributor.is_active = true;
    distributor.revocable = revocable;
    distributor.bump = ctx.bumps.distributor;
    
    vesting.distributor_count += 1;
    
    emit!(DistributorCreated {
        distributor: distributor.key(),
        vesting_account: vesting.key(),
        merkle_root,
        max_total_claim,
        max_num_nodes,
        start_vesting,
        end_vesting,
        timestamp: now,
    });
    
    Ok(())
}
