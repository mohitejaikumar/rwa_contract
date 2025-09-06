use anchor_lang::prelude::*;
use crate::{args::InitializeRwaConfigArgs, states::RwaConfig};

#[derive(Accounts)]
pub struct InitializeRwaConfig<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init, 
        payer = authority,
        space = 8 + RwaConfig::INIT_SPACE,
        seeds = [b"rwa_config".as_ref()],
        bump
    )]
    pub rwa_config: Account<'info, RwaConfig>,
    pub system_program: Program<'info, System>,
}


impl<'info> InitializeRwaConfig<'info> {

    pub fn initialize(&mut self, bumps: &InitializeRwaConfigBumps, args: &InitializeRwaConfigArgs) -> Result<()> {
        
        self.rwa_config.set_inner(RwaConfig {
            admin: self.authority.key(),
            transfer_fee_bps: args.transfer_fee_bps,
            kyc_required: args.kyc_required,
            accreditation_required: args.accreditation_required,
            kyc_provider: args.kyc_provider.clone(),
            custody_provider: args.custody_provider.clone(),
            oracle_program: args.oracle_program,
            tokenization_fee_bps: args.tokenization_fee_bps,
            asset_class: args.asset_class.clone(),
            bump: bumps.rwa_config,
            padding: [0; 10],
        });

        Ok(())
    }
}
