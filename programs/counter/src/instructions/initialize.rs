use anchor_lang::prelude::*;

use crate::constants::COUNTER_SEED;
use crate::state::Counter;

#[derive(Accounts)]
pub struct Initialize<'info> {
    /// The counter PDA created and owned by this program.
    #[account(
        init,
        payer = authority,
        space = 8 + Counter::INIT_SPACE,
        seeds = [COUNTER_SEED, authority.key().as_ref()],
        bump
    )]
    pub counter: Account<'info, Counter>,

    /// Pays for rent and becomes the counter's authority.
    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let counter = &mut ctx.accounts.counter;
    counter.authority = ctx.accounts.authority.key();
    counter.count = 0;
    counter.bump = ctx.bumps.counter;

    msg!(
        "Counter initialized to 0 for authority {}",
        counter.authority
    );
    Ok(())
}
