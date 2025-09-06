use anchor_lang::prelude::*;

use crate::{error::RwaError, events::AssetVerified, AssetRecord, ComplianceStatus, RwaConfig};

#[derive(Accounts)]
pub struct VerifyAsset<'info> {
    #[account(mut)]
    pub custody_officer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"asset_record".as_ref(), asset.asset_id.as_bytes()],
        bump = asset.bump
    )]
    pub asset: Account<'info, AssetRecord>,
    #[account(
        seeds = [b"rwa_config"],
        bump = rwa_config.bump
    )]
    pub rwa_config: Account<'info, RwaConfig>,
}

impl<'info> VerifyAsset<'info> {
    pub fn verify_asset(&mut self) -> Result<()> {
        let asset = &mut self.asset;

        require!(
            self.rwa_config
                .custody_provider
                .contains(&self.custody_officer.key()),
            RwaError::UnauthorizedCustodyOfficer
        );

        asset.is_verified = true;
        asset.compliance_status = ComplianceStatus::Approved;

        emit!(AssetVerified {
            asset_id: asset.asset_id.clone(),
            custody_officer: self.custody_officer.key(),
            timestamp: Clock::get()?.unix_timestamp
        });

        Ok(())
    }
}
