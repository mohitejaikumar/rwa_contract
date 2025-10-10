use anchor_lang::prelude::*;
use anchor_lang::system_program::{create_account, CreateAccount};
use anchor_spl::token_interface::{
    token_metadata_initialize, Token2022, TokenMetadataInitialize,
};
use anchor_spl::token_2022::spl_token_2022::{
    extension::{ExtensionType, metadata_pointer::instruction::initialize as init_metadata_pointer},
    instruction::initialize_mint2,
    state::Mint as MintState,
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
    /// CHECK: Manually created and initialized with proper space allocation
    #[account(mut)]
    pub asset_mint: Signer<'info>,
    #[account(
        seeds = [b"rwa_config".as_ref()],
        bump
    )]
    pub rwa_config: Account<'info, RwaConfig>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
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

        // Step 1: Calculate the space needed for metadata first
        msg!("Calculating total mint space needed");
        let token_metadata = TokenMetadata {
            name: args.name.clone(),
            symbol: args.symbol.clone(),
            uri: args.metadata_uri.clone(),
            ..Default::default()
        };
        
        let metadata_len = token_metadata
            .get_packed_len()
            .map_err(|_| RwaError::InvalidMetadataSize)?;
        msg!("Metadata packed length: {}", metadata_len);
        
        // Calculate total space: base mint + metadata pointer extension + metadata TLV
        let metadata_tlv_len = 4 + metadata_len; // TLV overhead (4 bytes) + data
        let extension_types = vec![ExtensionType::MetadataPointer];
        let base_space = ExtensionType::try_calculate_account_len::<MintState>(&extension_types)
            .map_err(|_| RwaError::InvalidMetadataSize)?;
        let total_space = base_space + metadata_tlv_len;
        
        msg!("Space calculation: base={}, metadata_tlv={}, total={}", base_space, metadata_tlv_len, total_space);
        
        // Step 2: Create the mint account with the full space
        let rent = Rent::get()?;
        let lamports = rent.minimum_balance(total_space);
        msg!("Creating mint account with {} bytes and {} lamports", total_space, lamports);
        
        create_account(
            CpiContext::new(
                self.system_program.to_account_info(),
                CreateAccount {
                    from: self.creator.to_account_info(),
                    to: self.asset_mint.to_account_info(),
                },
            ),
            lamports,
            total_space as u64,
            &self.token_program.key(),
        )?;
        msg!("Mint account created successfully");
        
        // Step 3: Initialize the mint FIRST (before any extensions)
        msg!("Initializing mint with decimals={}", args.decimals);
        let init_mint_ix = initialize_mint2(
            &self.token_program.key(),
            &self.asset_mint.key(),
            &self.creator.key(),
            None,
            args.decimals,
        )?;
        
        anchor_lang::solana_program::program::invoke(
            &init_mint_ix,
            &[
                self.asset_mint.to_account_info(),
                self.token_program.to_account_info(),
            ],
        )?;
        msg!("Mint initialized successfully");
        
        // Step 4: Initialize metadata pointer extension AFTER mint
        msg!("Initializing metadata pointer extension");
        let init_metadata_pointer_ix = init_metadata_pointer(
            &self.token_program.key(),
            &self.asset_mint.key(),
            Some(self.creator.key()),
            Some(self.asset_mint.key()),
        )?;
        
        anchor_lang::solana_program::program::invoke(
            &init_metadata_pointer_ix,
            &[
                self.asset_mint.to_account_info(),
                self.token_program.to_account_info(),
            ],
        )?;
        msg!("Metadata pointer initialized");
        
        // Step 5: Initialize token metadata (now there's enough space!)
        msg!("Initializing token metadata");
        token_metadata_initialize(
            CpiContext::new(
                self.token_program.to_account_info(),
                TokenMetadataInitialize {
                    program_id: self.token_program.to_account_info(),
                    metadata: self.asset_mint.to_account_info(),
                    update_authority: self.creator.to_account_info(),
                    mint_authority: self.creator.to_account_info(),
                    mint: self.asset_mint.to_account_info(),
                }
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
