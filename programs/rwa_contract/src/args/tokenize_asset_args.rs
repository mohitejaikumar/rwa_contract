use anchor_lang::prelude::*;

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct TokenizeAssetArgs {
    pub asset_id: String,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub metadata_uri: String,
}
