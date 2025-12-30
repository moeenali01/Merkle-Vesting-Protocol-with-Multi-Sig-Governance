// use anchor_lang::prelude::*;
// use crate::{constants::*, errors::*, events::*, state::*};

// #[derive(Accounts)]
// pub struct TogglePause<'info> {
//     pub authority: Signer<'info>,
    
//     #[account(
//         mut,
//         constraint = vesting_account.authorities.contains(&authority.key()) @ VestingError::Unauthorized,
//         seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
//         bump = vesting_account.vesting_bump,
//     )]
//     pub vesting_account: Account<'info, VestingAccount>,
// }

// pub fn toggle_pause_handler(ctx: Context<TogglePause>) -> Result<()> {
//     let vesting = &mut ctx.accounts.vesting_account;
    
//     // For single authority or require proposal for threshold > 1
//     vesting.is_paused = !vesting.is_paused;
    
//     emit!(Paused {
//         vesting_account: vesting.key(),
//         is_paused: vesting.is_paused,
//         timestamp: Clock::get()?.unix_timestamp,
//     });
    
//     Ok(())
// }

// // Revoke individual claim
// #[derive(Accounts)]
// pub struct RevokeClaimStatus<'info> {
//     pub owner: Signer<'info>,
    
//     #[account(
//         constraint = vesting_account.authorities.contains(&owner.key()) @ VestingError::Unauthorized,
//         seeds = [VESTING_SEED, vesting_account.company_name.as_bytes()],
//         bump = vesting_account.vesting_bump,
//     )]
//     pub vesting_account: Account<'info, VestingAccount>,
    
//     #[account(
//         constraint = distributor.revocable @ VestingError::NotActive,
//         has_one = vesting_account,
//         seeds = [
//             DISTRIBUTOR_SEED,
//             vesting_account.key().as_ref(),
//             &distributor.distributor_id.to_le_bytes(),
//         ],
//         bump = distributor.bump,
//     )]
//     pub distributor: Account<'info, MerkleDistributor>,
    
//     #[account(
//         mut,
//         has_one = distributor,
//         seeds = [
//             CLAIM_STATUS_SEED,
//             distributor.key().as_ref(),
//             claim_status.claimant.as_ref(),
//         ],
//         bump = claim_status.bump,
//     )]
//     pub claim_status: Account<'info, ClaimStatus>,
// }

// pub fn revoke_handler(ctx: Context<RevokeClaimStatus>) -> Result<()> {
//     let claim_status = &mut ctx.accounts.claim_status;
//     let now = Clock::get()?.unix_timestamp;
    
//     require!(!claim_status.revoked, VestingError::NotActive);
    
//     claim_status.revoked = true;
//     claim_status.revoked_at = now;
    
//     Ok(())
// }
