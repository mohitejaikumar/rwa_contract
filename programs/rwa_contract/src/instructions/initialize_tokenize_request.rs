use anchor_lang::prelude::*;

use crate::args::InitializeTokenizeRequestArgs;
use crate::events::AssetInitialized;
use crate::AssetRecord;

#[derive(Accounts)]
#[instruction(args: InitializeTokenizeRequestArgs)]
pub struct InitializeTokenizeRequest<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(
        init,
        payer = creator,
        space = 8 + AssetRecord::INIT_SPACE,
        seeds = [b"asset_record".as_ref(), args.asset_id.as_bytes()],
        bump
    )]
    pub asset_record: Account<'info, AssetRecord>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializeTokenizeRequest<'info> {
    pub fn initialize(
        &mut self,
        bumps: &InitializeTokenizeRequestBumps,
        args: &InitializeTokenizeRequestArgs,
    ) -> Result<()> {
        self.asset_record.set_inner(AssetRecord {
            asset_id: args.asset_id.clone(),
            name: args.name.clone(),
            creator: self.creator.key(),
            asset_class: args.asset_class.clone(),
            bump: bumps.asset_record,
            compliance_status: crate::ComplianceStatus::Pending,
            is_active: false,
            is_verified: false,
            last_valuation_update: 0,
            mint: None,
            total_supply: args.total_supply,
            valuation: args.valuation,
            padding: [0; 10],
        });

        emit!(AssetInitialized {
            asset_id: args.asset_id.clone(),
            name: args.name.clone(),
            creator: self.creator.key(),
            asset_class: args.asset_class.clone()
        });

        Ok(())
    }
}
