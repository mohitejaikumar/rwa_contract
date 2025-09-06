use anchor_lang::prelude::*;

use crate::AssetClass;

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitializeRwaConfigArgs {
    pub transfer_fee_bps: u16,
    pub kyc_required: bool,
    pub accreditation_required: bool,
    pub kyc_provider: Vec<Pubkey>,
    pub custody_provider: Vec<Pubkey>,
    pub oracle_program: Pubkey,
    pub tokenization_fee_bps: u64,
    pub asset_class: AssetClass,
}
