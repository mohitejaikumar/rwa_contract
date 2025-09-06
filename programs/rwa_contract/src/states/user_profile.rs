use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct UserProfile {
    pub creator: Pubkey,
    pub kyc_verified: bool,
    #[max_len(100)]
    pub kyc_provider: Option<String>,
    pub accreditation_status: AccreditationStatus,
    pub bump: u8,
    pub padding: [u8; 10],
}

#[derive(AnchorDeserialize, AnchorSerialize, Clone, PartialEq, Eq, InitSpace)]
pub enum AccreditationStatus {
    NotRequired,
    Required,
    Pending,
    Verified,
    Expired,
}
