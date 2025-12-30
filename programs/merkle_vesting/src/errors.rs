use anchor_lang::prelude::*;

#[error_code]
pub enum VestingError {
    #[msg("Contract is paused")]
    Paused,
    
    #[msg("Unauthorized")]
    Unauthorized,
    
    #[msg("Invalid company name")]
    InvalidCompanyName,
    
    #[msg("Invalid authorities")]
    InvalidAuthorities,
    
    #[msg("Invalid threshold")]
    InvalidThreshold,
    
    #[msg("Signer not in authorities")]
    SignerNotAuthority,
    
    #[msg("Invalid time parameters")]
    InvalidTime,
    
    #[msg("Amount is zero")]
    ZeroAmount,
    
    #[msg("Math overflow")]
    Overflow,
    
    #[msg("Insufficient treasury balance")]
    InsufficientBalance,
    
    #[msg("Claim not available yet (before cliff)")]
    BeforeCliff,
    
    #[msg("Nothing to claim")]
    NothingToClaim,
    
    #[msg("Claim too soon (rate limit)")]
    RateLimited,
    
    #[msg("Invalid merkle proof")]
    InvalidProof,
    
    #[msg("Distribution not active")]
    NotActive,
    
    #[msg("Distribution expired")]
    Expired,
    
    #[msg("Proposal executed")]
    ProposalExecuted,
    
    #[msg("Proposal expired")]
    ProposalExpired,
    
    #[msg("Already approved")]
    AlreadyApproved,
    
    #[msg("Invalid proof size")]
    InvalidProofSize,

    #[msg("Proposal already cancelled")]
    ProposalCancelled,
}
