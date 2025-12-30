use anchor_lang::prelude::*;
#[account]
#[derive(InitSpace)]
pub struct MerkleDistributor {
    pub vesting_account: Pubkey,             
    pub distributor_id: u64,                   
    pub merkle_root: [u8; 32],                  
    pub mint: Pubkey,                           
    
    // Distribution limits
    pub max_total_claim: u64,                   
    pub max_num_nodes: u64,                     
    pub total_claimed: u64,                     
    pub num_claimed: u64,                       
    
    // Vesting schedule (global for this distribution)
    pub start_vesting: i64,                     
    pub end_vesting: i64,                       
    pub cliff: i64,                             
    
    // Rate limiting
    pub min_claim_interval: i64,                
    
    // Status
    pub is_active: bool,                        
    pub revocable: bool,                        
    
    pub bump: u8,                              
}

#[account]
#[derive(InitSpace)]
pub struct ClaimStatus {
    pub distributor: Pubkey,                    
    pub claimant: Pubkey,                       
    pub total_allocation: u64,                  
    pub total_claimed: u64,                     
    pub last_claim_time: i64,                   
    pub first_claimed_at: i64,                   
    pub revoked: bool,                          
    pub revoked_at: i64,                        
    pub bump: u8,                              
}