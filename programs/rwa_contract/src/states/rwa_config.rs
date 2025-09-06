use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct RwaConfig {
    pub admin: Pubkey,
    pub transfer_fee_bps: u16,
    pub kyc_required: bool,
    pub accreditation_required: bool,
    #[max_len(5)]
    pub kyc_provider: Vec<Pubkey>,
    #[max_len(5)]
    pub custody_provider: Vec<Pubkey>,
    pub oracle_program: Pubkey,
    pub tokenization_fee_bps: u64,
    pub asset_class: AssetClass,
    pub bump: u8,

    pub padding: [u8; 10],
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub enum AssetClass {
    RealEstate,
    Equipment,
    Commodity,
    ArtAndCollectibles,
    IntellectualProperty,
    Infrastructure,
    Other,
}
