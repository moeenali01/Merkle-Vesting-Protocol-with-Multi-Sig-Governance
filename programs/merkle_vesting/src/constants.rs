use anchor_lang::prelude::*;

#[constant]
pub const SEED: &str = "anchor";
pub const MAX_COMPANY_NAME_LEN: usize = 50;
pub const MAX_AUTHORITIES: usize = 5;
pub const MAX_PROOF_SIZE: usize = 20; // Max tree depth

pub const PROPOSAL_EXPIRY: i64 = 7 * 24 * 3600;

// Seeds
pub const VESTING_SEED: &[u8] = b"vesting";
pub const TREASURY_SEED: &[u8] = b"treasury";
pub const DISTRIBUTOR_SEED: &[u8] = b"distributor";
pub const CLAIM_STATUS_SEED: &[u8] = b"claim_status";
pub const PROPOSAL_SEED: &[u8] = b"proposal";

pub const DISCRIMINATOR: usize = 8;