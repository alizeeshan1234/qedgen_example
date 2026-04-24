//! Read `token_a_amount` + `token_b_amount` from Pool.
//!
//! Two variants, same result — compared in `cu_compare.rs`:
//!   - `get_pool_reserves_eager` uses `Account<Pool>` (full borsh deserialization)
//!   - `get_pool_reserves_lazy`  uses `LazyAccount<Pool>` (per-field deserialization)

use anchor_lang::prelude::*;
use anchor_lang::accounts::lazy_account::LazyAccount;

use crate::state::{Pool, LazyPool};

#[derive(Accounts)]
pub struct GetPoolReservesEager<'info> {
    #[account(
        seeds = [b"pool".as_ref(), pool.token_a_mint.as_ref(), pool.token_b_mint.as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
}

pub fn handler_eager(ctx: Context<GetPoolReservesEager>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    msg!(
        "reserves a={}, b={}",
        pool.token_a_amount,
        pool.token_b_amount
    );
    Ok(())
}

#[derive(Accounts)]
pub struct GetPoolReservesLazy<'info> {
    pub pool: LazyAccount<'info, Pool>,
}

pub fn handler_lazy(ctx: Context<GetPoolReservesLazy>) -> Result<()> {
    let a = *ctx.accounts.pool.load_token_a_amount()?;
    let b = *ctx.accounts.pool.load_token_b_amount()?;
    msg!("reserves a={}, b={}", a, b);
    Ok(())
}
