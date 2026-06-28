use anchor_lang::prelude::*;

#[error_code]
pub enum CounterError {
    #[msg("Counter value overflowed u64")]
    Overflow,
}
