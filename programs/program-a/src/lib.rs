use anchor_lang::prelude::*;
use program_b::program::ProgramB;
declare_id!("7ijjWFV5ee5pSUChPMd4vYDMieYLXCyRzWMVRHiuKhXL");

#[program]
pub mod program_a {
    use anchor_lang::solana_program::{program::invoke_signed, system_instruction};

    use super::*;

    /*
    we get the pda account and the signer account.
    to invoke another solana program's instruction, we need to have correct seed of the PDA account.
    which allows us to sign the transaction. if the seed is not correct, the signature doesn't match
    and the cpi will fail.

    seeds and bumps need to be consistent and defined correctly to be able to invoke cpi correctly

    CpiContext::new_with_signer takes in the program and the instruction to invoke, and the signer's seed which in our case
    is b"BuildBear", signer's key and bump

    once you have the correct cpi_context you can use the context and invoke a call to program-b's initialize function
    */
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: Program A");
        let pda_account = ctx.accounts.pda_account.key();
        let signer = ctx.accounts.signer.key();
        let bump = ctx.bumps.pda_account;
        let account_infos = [
            ctx.accounts.pda_account.to_account_info(),
            ctx.accounts.signer.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ];
        let instruction = &system_instruction::transfer(&pda_account, &signer, 1_000_000_000);
        let signer_seeds: &[&[&[u8]]] = &[&[b"BuildBear", signer.as_ref(), &[bump]]];

        invoke_signed(instruction, &account_infos, signer_seeds)?;

        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.program_b.to_account_info(),
            program_b::cpi::accounts::Initialize {
                pda_account: ctx.accounts.pda_account.to_account_info(),
            },
            signer_seeds,
        );

        program_b::cpi::initialize(cpi_context)?;
        Ok(())
    }
}

/*
We define the pda_account as account info and pass in seeds and bump to be able to sign the transaction.
We also define the signer as a Signer type, which is required to sign the transaction and signer will invoke a call to program a which in turn invokes program b via cpi
*/
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        mut,
        seeds=[b"BuildBear",signer.key().as_ref()],
        bump
    )]
    pub pda_account: AccountInfo<'info>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub program_b: Program<'info, ProgramB>,
}
