use anchor_lang::prelude::*;

/// On-chain counter account.
///
/// Stored at a PDA derived from `[COUNTER_SEED, authority]`, so each authority
/// owns exactly one counter and the client never has to manage a keypair.
#[account]
#[derive(InitSpace)]
pub struct Counter {
    /// The wallet allowed to increment this counter.
    pub authority: Pubkey,
    /// Current value: starts at 0 and grows by 1 on each `increment`.
    pub count: u64,
    /// Stored bump of the counter PDA.
    pub bump: u8,
}
