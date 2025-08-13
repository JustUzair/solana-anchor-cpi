use anchor_lang::prelude::*;

declare_id!("3aLsvLgv2eCqDqAXvCRbLv2KEW73wUeRiCBPg2opSbV7");

#[program]
pub mod program_b {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: Program B");
        Ok(())
    }
}
/*
In Program B
We define pda (program-a) as the signer
like we mentioned in program-a, we can use the pda account as a signer, if you have the correct seeds and bump
This allows us to invoke the initialize function in program-b from program-a via cpi
*/
#[derive(Accounts)]
pub struct Initialize<'info> {
    pub pda_account: Signer<'info>,
}
