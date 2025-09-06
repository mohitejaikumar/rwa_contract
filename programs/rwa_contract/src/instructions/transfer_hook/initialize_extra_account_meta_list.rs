use anchor_lang::{
    prelude::*,
    system_program::{create_account, CreateAccount},
};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenInterface},
};
use spl_tlv_account_resolution::{
    account::ExtraAccountMeta, seeds::Seed, state::ExtraAccountMetaList,
};
use spl_transfer_hook_interface::instruction::ExecuteInstruction;

#[derive(Accounts)]
pub struct InitializeExtraAccountMetaList<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump
    )]
    /// CHECK: This is the extra account meta list
    pub extra_account_meta_list: AccountInfo<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeExtraAccountMetaList<'info> {
    pub fn initialize_extra_account_meta_list(
        &mut self,
        bump: &InitializeExtraAccountMetaListBumps,
        program_id: &Pubkey,
    ) -> Result<()> {
        let token_program = &self.token_program.key();
        let associate_token_program = &self.associated_token_program.key();
        let account_metas = vec![
            ExtraAccountMeta::new_with_pubkey(
                &spl_tlv_account_resolution::solana_pubkey::Pubkey::new_from_array(
                    token_program.to_bytes(),
                ),
                false,
                false,
            ),
            ExtraAccountMeta::new_with_pubkey(
                &spl_tlv_account_resolution::solana_pubkey::Pubkey::new_from_array(
                    associate_token_program.to_bytes(),
                ),
                false,
                false,
            ),
            ExtraAccountMeta::new_with_seeds(
                &[Seed::Literal {
                    bytes: "rwa_config".as_bytes().to_vec(),
                }],
                false,
                false,
            ),
            ExtraAccountMeta::new_with_seeds(
                &[
                    Seed::Literal {
                        bytes: "user_profile".as_bytes().to_vec(),
                    },
                    Seed::AccountKey { index: 3 },
                ],
                false,
                false,
            ),
        ];

        // calc size
        let account_size = ExtraAccountMetaList::size_of(account_metas.len())
            .map_err(anchor_lang::error::Error::from)? as u64;

        // calc lamports
        let lamports = Rent::get()?.minimum_balance(account_size as usize);

        let mint = self.mint.key();
        let signer_seeds: &[&[&[u8]]] = &[&[
            b"extra-account-metas",
            &mint.as_ref(),
            &[bump.extra_account_meta_list],
        ]];

        create_account(
            CpiContext::new_with_signer(
                self.system_program.to_account_info(),
                CreateAccount {
                    from: self.payer.to_account_info(),
                    to: self.extra_account_meta_list.to_account_info(),
                },
                signer_seeds,
            ),
            lamports,
            account_size,
            program_id,
        )?;

        let collected_metas: Vec<ExtraAccountMeta> = account_metas
            .into_iter()
            .map(|meta_result| meta_result.map_err(Into::into))
            .collect::<Result<Vec<_>>>()?;

        ExtraAccountMetaList::init::<ExecuteInstruction>(
            &mut self.extra_account_meta_list.try_borrow_mut_data()?,
            &collected_metas,
        )?;

        Ok(())
    }
}
