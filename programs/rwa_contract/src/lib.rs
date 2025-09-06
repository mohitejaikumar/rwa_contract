use anchor_lang::prelude::*;

pub mod args;
pub mod error;
pub mod events;
pub mod instructions;
pub mod states;

pub use args::*;
pub use instructions::*;
pub use states::*;

declare_id!("GaajDz5DK5qg1Fd7yTN78bZLokC1Zw468ukNkxU6vCF7");

#[program]
pub mod rwa_contract {

    use spl_transfer_hook_interface::instruction::TransferHookInstruction;

    use super::*;

    pub fn initialize_rwa_config(
        ctx: Context<InitializeRwaConfig>,
        args: InitializeRwaConfigArgs,
    ) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        ctx.accounts.initialize(&ctx.bumps, &args)?;
        Ok(())
    }

    pub fn verify_user_kyc(ctx: Context<VerifyUserKyc>) -> Result<()> {
        ctx.accounts.verify_user_kyc(&ctx.bumps)?;
        Ok(())
    }

    pub fn verify_asset(ctx: Context<VerifyAsset>) -> Result<()> {
        ctx.accounts.verify_asset()?;
        Ok(())
    }

    pub fn tokenize_asset(ctx: Context<TokenizeAsset>, args: TokenizeAssetArgs) -> Result<()> {
        ctx.accounts.tokenize(&args)?;
        Ok(())
    }

    pub fn mint_asset(ctx: Context<MintAsset>, amount: u64) -> Result<()> {
        ctx.accounts.mint_asset_tokens(amount)?;
        Ok(())
    }

    pub fn transfer_hook(ctx: Context<TransferHook>, amount: u64) -> Result<()> {
        ctx.accounts.transfer_hook(amount)?;
        Ok(())
    }

    pub fn initialize_tokenize_request(
        ctx: Context<InitializeTokenizeRequest>,
        args: InitializeTokenizeRequestArgs,
    ) -> Result<()> {
        ctx.accounts.initialize(&ctx.bumps, &args)?;
        Ok(())
    }

    pub fn initialize_extra_account_meta_list(
        ctx: Context<InitializeExtraAccountMetaList>,
    ) -> Result<()> {
        ctx.accounts
            .initialize_extra_account_meta_list(&ctx.bumps, &ctx.program_id)?;
        Ok(())
    }

    pub fn fallback<'info>(
        program_id: &Pubkey,
        accounts: &'info [AccountInfo<'info>],
        data: &[u8],
    ) -> Result<()> {
        let instruction = TransferHookInstruction::unpack(data)?;

        // match instruction discriminator to transfer hook interface execute instruction
        // token2022 program CPIs this instruction on token transfer
        match instruction {
            TransferHookInstruction::Execute { amount } => {
                let amount_bytes = amount.to_le_bytes();

                // invoke custom transfer hook instruction on our program
                __private::__global::transfer_hook(program_id, accounts, &amount_bytes)
            }
            _ => return Err(ProgramError::InvalidInstructionData.into()),
        }
    }
}
