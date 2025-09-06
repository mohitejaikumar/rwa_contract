use anchor_lang::prelude::*;

use crate::AssetClass;

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct InitializeTokenizeRequestArgs {
    pub asset_id: String,
    pub name: String,
    pub valuation: u64,
    pub total_supply: u64,
    pub asset_class: AssetClass,
}
