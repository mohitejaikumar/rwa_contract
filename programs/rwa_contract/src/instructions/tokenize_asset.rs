use anchor_lang::prelude::*;
use anchor_lang::solana_program::rent::{
    DEFAULT_EXEMPTION_THRESHOLD, DEFAULT_LAMPORTS_PER_BYTE_YEAR,
};
use anchor_lang::system_program::{transfer, Transfer};
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{token_metadata_initialize, Mint, TokenMetadataInitialize};
use spl_token_metadata_interface::state::TokenMetadata;
use spl_type_length_value::variable_len_pack::VariableLenPack;

use crate::args::TokenizeAssetArgs;
use crate::error::RwaError;
use crate::{AccreditationStatus, AssetRecord, ComplianceStatus, RwaConfig, UserProfile};

#[derive(Accounts)]
#[instruction(args: TokenizeAssetArgs)]
pub struct TokenizeAsset<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(
        has_one = creator,
        seeds = [b"user_profile".as_ref(), creator.key().as_ref()],
        bump
    )]
    pub user_profile: Account<'info, UserProfile>,
    #[account(
        mut,
        seeds = [b"asset_record".as_ref(), args.asset_id.as_bytes()],
        bump
    )]
    pub asset_record: Account<'info, AssetRecord>,
    #[account(
        init,
        payer = creator,
        mint::decimals = args.decimals,
        mint::authority = rwa_config,
        mint::token_program = token_program,
        extensions::metadata_pointer::authority = rwa_config,
        extensions::metadata_pointer::metadata_address = asset_mint,
        extensions::transfer_hook::authority = rwa_config,
        extensions::transfer_hook::program_id = crate::ID
    )]
    pub asset_mint: InterfaceAccount<'info, Mint>,
    #[account(
        seeds = [b"rwa_config".as_ref()],
        bump
    )]
    pub rwa_config: Account<'info, RwaConfig>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

impl<'info> TokenizeAsset<'info> {
    pub fn tokenize(&mut self, args: &TokenizeAssetArgs) -> Result<()> {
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

        asset_record.mint = Some(self.asset_mint.key());
        asset_record.is_active = true;

        // Add Metadata Extension
        let token_metadata = TokenMetadata {
            name: args.name.clone(),
            symbol: args.symbol.clone(),
            uri: args.metadata_uri.clone(),
            ..Default::default()
        };

        let data_len = 4 + token_metadata.get_packed_len().unwrap();

        let lamports =
            data_len as u64 * DEFAULT_LAMPORTS_PER_BYTE_YEAR * DEFAULT_EXEMPTION_THRESHOLD as u64;

        let _ = transfer(
            CpiContext::new(
                self.system_program.to_account_info(),
                Transfer {
                    from: self.creator.to_account_info(),
                    to: self.asset_mint.to_account_info(),
                },
            ),
            lamports,
        );

        token_metadata_initialize(
            CpiContext::new(
                self.token_program.to_account_info(),
                TokenMetadataInitialize {
                    program_id: self.token_program.to_account_info(),
                    metadata: self.asset_mint.to_account_info(),
                    mint: self.asset_mint.to_account_info(),
                    mint_authority: self.asset_mint.to_account_info(),
                    update_authority: self.rwa_config.to_account_info(),
                },
            ),
            token_metadata.name,
            token_metadata.symbol,
            token_metadata.uri,
        )?;

        Ok(())
    }
}
