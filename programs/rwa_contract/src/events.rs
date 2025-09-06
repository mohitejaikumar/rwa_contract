use anchor_lang::prelude::*;

use crate::AssetClass;

#[event]
pub struct AssetTokenMinted {
    pub asset_id: String,
    pub creator: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct AssetTokenTransferred {
    pub mint: Pubkey,
    pub from: Pubkey,
    pub to: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct UserKycVerified {
    pub creator: Pubkey,
    pub compliance_officer: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct AssetVerified {
    pub asset_id: String,
    pub custody_officer: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct AssetInitialized {
    pub asset_id: String,
    pub creator: Pubkey,
    pub name: String,
    pub asset_class: AssetClass,
}
