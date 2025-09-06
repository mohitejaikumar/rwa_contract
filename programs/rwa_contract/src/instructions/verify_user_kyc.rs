use anchor_lang::prelude::*;

use crate::{
    error::RwaError, events::UserKycVerified, AccreditationStatus, RwaConfig, UserProfile,
};

#[derive(Accounts)]
pub struct VerifyUserKyc<'info> {
    #[account(mut)]
    pub compliance_officer: Signer<'info>,
    #[account(
       init_if_needed,
       payer = compliance_officer,
       space = 8 + UserProfile::INIT_SPACE,
       seeds = [b"user_profile".as_ref(), user_account.key().as_ref()],
       bump
    )]
    pub user_profile: Account<'info, UserProfile>,
    pub user_account: SystemAccount<'info>,
    #[account(seeds = [b"rwa_config"], bump = rwa_config.bump)]
    pub rwa_config: Account<'info, RwaConfig>,
    pub system_program: Program<'info, System>,
}

impl<'info> VerifyUserKyc<'info> {
    pub fn verify_user_kyc(&mut self, bumps: &VerifyUserKycBumps) -> Result<()> {
        let rwa_config = &self.rwa_config;
        let user_profile = &mut self.user_profile;
        if rwa_config.kyc_required {
            require!(
                rwa_config
                    .kyc_provider
                    .contains(&self.compliance_officer.key()),
                RwaError::UnauthorizedComplianceAction
            );
            user_profile.kyc_verified = true;
            user_profile.kyc_provider = Some(self.compliance_officer.key().to_string());

            user_profile.accreditation_status = AccreditationStatus::Verified;
            user_profile.bump = bumps.user_profile;
            user_profile.creator = self.user_account.key();

            emit!(UserKycVerified {
                creator: user_profile.creator,
                compliance_officer: self.compliance_officer.key(),
                timestamp: Clock::get()?.unix_timestamp,
            });
        }

        Ok(())
    }
}
