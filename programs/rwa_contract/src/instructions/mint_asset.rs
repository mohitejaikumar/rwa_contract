use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::{self, Token2022},
    token_interface::{Mint, TokenAccount},
};

use crate::{
    error::RwaError, events::AssetTokenMinted, AccreditationStatus, AssetRecord, ComplianceStatus,
    RwaConfig, UserProfile,
};

#[derive(Accounts)]
pub struct MintAsset<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        has_one = creator,
        seeds = [b"user_profile".as_ref(), creator.key().as_ref()],
        bump
    )]
    pub user_profile: Account<'info, UserProfile>,

    #[account(
        seeds = [b"asset_record".as_ref(), asset_record.asset_id.as_bytes()],
        bump
    )]
    pub asset_record: Account<'info, AssetRecord>,

    #[account(mut)]
    pub asset_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init_if_needed,
        payer = creator,
        associated_token::mint = asset_mint,
        associated_token::authority = creator
    )]
    pub destination_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        seeds = [b"rwa_config".as_ref()],
        bump
    )]
    pub rwa_config: Account<'info, RwaConfig>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> MintAsset<'info> {
    pub fn mint_asset_tokens(&mut self, amount: u64) -> Result<()> {
        let asset_record = &mut self.asset_record;
        let user_profile = &self.user_profile;
        let rwa_config = &self.rwa_config;

        // Compliance checks
        require!(asset_record.is_verified, RwaError::AssetNotVerified);
        require!(
            asset_record.compliance_status == ComplianceStatus::Approved,
            RwaError::ComplianceNotApproved
        );

        // KYC and accreditation checks
        if rwa_config.kyc_required {
            require!(user_profile.kyc_verified, RwaError::KycNotCompleted);
        }

        if rwa_config.accreditation_required {
            require!(
                user_profile.accreditation_status == AccreditationStatus::Verified,
                RwaError::AccreditationRequired
            );
        }
        // check supply limits
        let current_supply = self.asset_mint.supply;
        require!(
            current_supply + amount <= asset_record.total_supply,
            RwaError::ExceedsMaxSupply
        );

        let seeds: &[&[u8]] = &[b"rwa_config", &[rwa_config.bump]];
        let signer = &[&seeds[..]];

        token_2022::mint_to(
            CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                token_2022::MintTo {
                    mint: self.asset_mint.to_account_info(),
                    to: self.destination_token_account.to_account_info(),
                    authority: self.rwa_config.to_account_info(),
                },
                signer,
            ),
            amount,
        )?;

        emit!(AssetTokenMinted {
            asset_id: asset_record.asset_id.clone(),
            creator: self.creator.key(),
            amount: amount,
            timestamp: Clock::get()?.unix_timestamp
        });

        Ok(())
    }
}