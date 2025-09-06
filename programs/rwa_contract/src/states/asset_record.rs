use anchor_lang::prelude::*;

use crate::AssetClass;

#[account]
#[derive(InitSpace)]
pub struct AssetRecord {
    #[max_len(10)]
    pub asset_id: String,
    #[max_len(32)]
    pub name: String,

    pub creator: Pubkey,

    pub mint: Option<Pubkey>,
    pub asset_class: AssetClass,

    pub valuation: u64,
    pub total_supply: u64,

    pub is_verified: bool,
    pub is_active: bool,

    pub last_valuation_update: i64,
    pub compliance_status: ComplianceStatus,

    pub bump: u8,
    pub padding: [u8; 10],
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, PartialEq, Eq, InitSpace)]
pub enum ComplianceStatus {
    Pending,
    UnderReview,
    Approved,
    Rejected,
    Suspended,
}
