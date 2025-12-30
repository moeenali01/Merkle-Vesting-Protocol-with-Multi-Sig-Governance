use anchor_lang::prelude::*;
use crate::constants::*;

#[account]
#[derive(InitSpace)]
pub struct VestingAccount {
    pub owner: Pubkey,                          
    pub mint: Pubkey,                           
    pub treasury: Pubkey, 
    #[max_len(MAX_COMPANY_NAME_LEN)]                     
    pub company_name: String, 
    #[max_len(MAX_AUTHORITIES)]                  
    pub authorities: Vec<Pubkey>,               
    pub threshold: u8,                          
    pub is_paused: bool,                        
    pub distributor_count: u64,  
    pub proposal_count: u64,               
    pub vesting_bump: u8,                       
    pub treasury_bump: u8,                      
}