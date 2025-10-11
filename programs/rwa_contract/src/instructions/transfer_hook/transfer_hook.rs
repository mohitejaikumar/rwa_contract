use std::cell::RefMut;

use crate::error::RwaError;
use crate::events::AssetTokenTransferred;
use crate::{AccreditationStatus, RwaConfig, UserProfile};
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_hook::TransferHookAccount;
use anchor_spl::token_2022::spl_token_2022::extension::BaseStateWithExtensionsMut;
use anchor_spl::token_2022::spl_token_2022::extension::PodStateWithExtensionsMut;
use anchor_spl::token_2022::spl_token_2022::pod::PodAccount;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

#[derive(Accounts)]
pub struct TransferHook<'info> {
    #[account(
        token::mint = mint,
        token::authority = owner
    )]
    pub source_token: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        token::mint = mint,
    )]
    pub destination_token: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: This is the owner of the token account
    pub owner: UncheckedAccount<'info>,
    #[account(
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump
    )]
    /// CHECK: This is extra account meta list 
    pub extra_account_meta_list: UncheckedAccount<'info>,
    #[account(
        seeds = [b"rwa_config".as_ref()],
        bump
    )]
    pub rwa_config: Account<'info, RwaConfig>,
    #[account(
        seeds = [b"user_profile".as_ref(), owner.key().as_ref()],
        bump
    )]
    pub sender_user_profile: Account<'info, UserProfile>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl<'info> TransferHook<'info> {
    pub fn transfer_hook(&mut self, amount: u64) -> Result<()> {
        self.assert_is_transferring()?;

        let rwa_config = &self.rwa_config;
        let user_profile = &self.sender_user_profile;
        msg!(
            "Calling from Transfer Hook {}, amount {}",
            user_profile.key(),
            amount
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

        emit!(AssetTokenTransferred {
            mint: self.mint.key(),
            from: self.source_token.key(),
            to: self.destination_token.key(),
            amount: amount,
            timestamp: Clock::get()?.unix_timestamp
        });

        Ok(())
    }

    // this check is to assert that this transfer hook only should be invoked by token2022 program on token transfer 
    fn assert_is_transferring(&self) -> Result<()> {
        let source_token_info = self.source_token.to_account_info();
        let mut account_data_ref: RefMut<&mut [u8]> = source_token_info.try_borrow_mut_data()?;
        let mut account = PodStateWithExtensionsMut::<PodAccount>::unpack(*account_data_ref)?;
        let account_extension = account.get_extension_mut::<TransferHookAccount>()?;

        if !bool::from(account_extension.transferring) {
            return err!(RwaError::IsNotCurrentlyTransferring);
        }

        Ok(())
    }
}
