use anchor_lang::prelude::*;
use crate::{constants::*, errors::*, events::*, state::*};

#[derive(Accounts)]
#[instruction(distributor_id: u64)]
pub struct UpdateMerkleRoot<'info> {
    pub owner: Signer<'info>,
    
    #[account(
        constraint = vesting_account.authorities.contains(&owner.key()) @ VestingError::Unauthorized,
        seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
        bump = vesting_account.vesting_bump,
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    #[account(
        mut,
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

pub fn handler(
    ctx: Context<UpdateMerkleRoot>,
    _distributor_id: u64,
    new_root: [u8; 32],
) -> Result<()> {
    let distributor = &mut ctx.accounts.distributor;
    let old_root = distributor.merkle_root;
    
    distributor.merkle_root = new_root;
    
    emit!(MerkleRootUpdated {
        distributor: distributor.key(),
        old_root,
        new_root,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}
