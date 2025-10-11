use anchor_lang::prelude::*;
use anchor_lang::solana_program::rent::{
    DEFAULT_EXEMPTION_THRESHOLD, DEFAULT_LAMPORTS_PER_BYTE_YEAR,
};
use anchor_lang::system_program::{transfer, Transfer};
use anchor_spl::token_interface::{
    token_metadata_initialize, Mint, Token2022, TokenMetadataInitialize,
};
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
        msg!("Starting tokenization process");
        let asset_record = &mut self.asset_record;
        let user_profile = &self.user_profile;
        let rwa_config = &self.rwa_config;

        // Compliance checks
        msg!("Checking compliance");
        require!(asset_record.is_verified, RwaError::AssetNotVerified);
        require!(
            asset_record.compliance_status == ComplianceStatus::Approved,
            RwaError::ComplianceNotApproved
        );
        if rwa_config.kyc_required {
            require!(user_profile.kyc_verified, RwaError::KycNotCompleted);
        }
        if rwa_config.accreditation_required {
            require!(
                user_profile.accreditation_status == AccreditationStatus::Verified,
                RwaError::AccreditationRequired
            );
        }
        msg!("Compliance checks passed");

        // Define token metadata
        let token_metadata = TokenMetadata {
            name: args.name.clone(),
            symbol: args.symbol.clone(),
            uri: args.metadata_uri.clone(),
            ..Default::default()
        };

        // Add 4 extra bytes for size of MetadataExtension (2 bytes for type, 2 bytes for length)
        let data_len = 4 + token_metadata.get_packed_len()
            .map_err(|_| RwaError::InvalidMetadataSize)?;

        // Calculate lamports required for the additional metadata
        let lamports =
            data_len as u64 * DEFAULT_LAMPORTS_PER_BYTE_YEAR * DEFAULT_EXEMPTION_THRESHOLD as u64;

        msg!("Transferring additional lamports for metadata: {}", lamports);
        
        // Transfer additional lamports to mint account for metadata
        transfer(
            CpiContext::new(
                self.system_program.to_account_info(),
                Transfer {
                    from: self.creator.to_account_info(),
                    to: self.asset_mint.to_account_info(),
                },
            ),
            lamports,
        )?;

        msg!("Initializing token metadata");
        let seeds: &[&[u8]] = &[b"rwa_config", &[rwa_config.bump]];
        let signer = &[&seeds[..]];
        // Initialize token metadata
        token_metadata_initialize(
            CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                TokenMetadataInitialize {
                    program_id: self.token_program.to_account_info(),
                    mint: self.asset_mint.to_account_info(),
                    metadata: self.asset_mint.to_account_info(),
                    mint_authority: self.rwa_config.to_account_info(),
                    update_authority: self.rwa_config.to_account_info(),
                },
                signer,
            ),
            args.name.clone(),
            args.symbol.clone(),
            args.metadata_uri.clone(),
        )?;

        msg!("Token metadata initialized successfully");

        // Update asset record fields
        msg!("Updating asset record");
        asset_record.mint = Some(self.asset_mint.key());
        asset_record.is_active = true;
        msg!("Asset record updated with mint: {}", self.asset_mint.key());

        msg!("Tokenization completed successfully!");
        Ok(())
    }
}