use anchor_lang::prelude::*;
use crate::{constants::*, errors::*, state::*, events::*};

#[derive(Accounts)]
#[instruction(distributor_id: u64)]
pub struct CloseDistributor<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    
    #[account(
        constraint = vesting_account.authorities.contains(&owner.key()) @ VestingError::Unauthorized,
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    #[account(
        mut,
        close = owner,
        has_one = vesting_account,
        seeds = [
            DISTRIBUTOR_SEED,
            vesting_account.key().as_ref(),
            &distributor_id.to_le_bytes(),
        ],
        bump = distributor.bump,
    )]
    pub distributor: Account<'info, MerkleDistributor>,
}

pub fn handler(ctx: Context<CloseDistributor>, _distributor_id: u64) -> Result<()> {
    let distributor = &ctx.accounts.distributor;
    let now = Clock::get()?.unix_timestamp;
    
    // Can only close after vesting ended
    require!(now > distributor.end_vesting, VestingError::NotActive);
    
    emit!(DistributorClosed {
        distributor: distributor.key(),
        timestamp: now,
    });
    
    Ok(())
}
