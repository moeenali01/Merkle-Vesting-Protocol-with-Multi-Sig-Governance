use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
use crate::{constants::*, errors::*, events::*, state::*};

#[derive(Accounts)]
#[instruction(company_name: String)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    
    #[account(
        init,
        payer = signer,
        space = VestingAccount::INIT_SPACE,
        seeds = [VESTING_SEED, company_name.as_bytes()],
        bump
    )]
    pub vesting_account: Account<'info, VestingAccount>,
    
    pub mint: InterfaceAccount<'info, Mint>,
    
    #[account(
        init,
        payer = signer,
        token::mint = mint,
        token::authority = treasury,
        seeds = [TREASURY_SEED, company_name.as_bytes()],
        bump
    )]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Initialize>,
    company_name: String,
    authorities: Vec<Pubkey>,
    threshold: u8,
) -> Result<()> {
    require!(
        !company_name.is_empty() && company_name.len() <= MAX_COMPANY_NAME_LEN,
        VestingError::InvalidCompanyName
    );
    require!(
        !authorities.is_empty() && authorities.len() <= MAX_AUTHORITIES,
        VestingError::InvalidAuthorities
    );
    require!(
        threshold > 0 && threshold as usize <= authorities.len(),
        VestingError::InvalidThreshold
    );
    require!(
        authorities.contains(&ctx.accounts.signer.key()),
        VestingError::SignerNotAuthority
    );
    
    let vesting = &mut ctx.accounts.vesting_account;
    vesting.owner = ctx.accounts.signer.key();
    vesting.mint = ctx.accounts.mint.key();
    vesting.treasury = ctx.accounts.treasury.key();
    vesting.company_name = company_name.clone();
    vesting.authorities = authorities;
    vesting.threshold = threshold;
    vesting.is_paused = false;
    vesting.distributor_count = 0;
    vesting.vesting_bump = ctx.bumps.vesting_account;
    vesting.treasury_bump = ctx.bumps.treasury;
    
    emit!(VestingAccountCreated {
        vesting_account: vesting.key(),
        company_name,
        mint: ctx.accounts.mint.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}
