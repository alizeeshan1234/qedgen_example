// User-owned. Regenerating the spec does NOT overwrite this file.
// Guard checks live in the sibling `crate::guards` module and ARE
// regenerated on every `qedgen codegen`. Drift between the spec
// handler block and the `spec_hash` below fires a compile_error!
// via the `#[qed(verified, ...)]` macro.

use anchor_lang::prelude::*;
use crate::state::*;
use crate::guards;
use qedgen_macros::qed;
use crate::errors::*;

#[derive(Accounts)]
pub struct RemoveLiquidity {
    #[account(mut)]
    pub provider: Signer,
    pub mint_a: Account<()>,
    pub mint_b: Account<()>,
    #[account(seeds = AnchorV2ExampleAccount::seeds(mint_authority), bump)]
    pub mint_authority: Account<()>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(pool), bump)]
    pub pool: Account<()>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(token_a_vault), bump)]
    pub token_a_vault: Account<Token>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(token_b_vault), bump)]
    pub token_b_vault: Account<Token>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(lp_mint), bump)]
    pub lp_mint: Account<()>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(provider_token_a_account), bump)]
    pub provider_token_a_account: Account<Token>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(provider_token_b_account), bump)]
    pub provider_token_b_account: Account<Token>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(provider_lp_token_account), bump)]
    pub provider_lp_token_account: Account<Token>,
    pub token_program: Program<()>,
}

impl RemoveLiquidity {
    #[qed(verified, spec = "../anchor_v2_example.qedspec", handler = "remove_liquidity", spec_hash = "413a6ae06c29abd1")]
    #[inline(always)]
    pub fn handler(&mut self, lp_amount: u64, bumps: &RemoveLiquidityBumps) -> Result<(), ProgramError> {
        guards::remove_liquidity(self, lp_amount)?;
        let out_a = mul_div_floor_u128(s.token_a_amount, lp_amount, s.total_lp_supply);
        let out_b = mul_div_floor_u128(s.token_b_amount, lp_amount, s.total_lp_supply);
        // Spec effect (needs fill): token_a_amount sub out_a
        // Spec effect (needs fill): token_b_amount sub out_b
        // Spec effect (needs fill): total_lp_supply sub lp_amount
        // Spec transfer: token_a_vault -> provider_token_a_account amount=out_a
        // Spec transfer: token_b_vault -> provider_token_b_account amount=out_b
        todo!("fill non-mechanical effects, events, transfers, calls")
    }
}
