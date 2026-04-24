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
pub struct AddLiquidity {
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

impl AddLiquidity {
    #[qed(verified, spec = "../anchor_v2_example.qedspec", handler = "add_liquidity", spec_hash = "a12d8197a9b8598b")]
    #[inline(always)]
    pub fn handler(&mut self, amount_a: u64, amount_b: u64, bumps: &AddLiquidityBumps) -> Result<(), ProgramError> {
        guards::add_liquidity(self, amount_a, amount_b)?;
        // Spec effect (needs fill): token_a_amount add amount_a
        // Spec effect (needs fill): token_b_amount add amount_b
        // Spec transfer: provider_token_a_account -> token_a_vault amount=amount_a
        // Spec transfer: provider_token_b_account -> token_b_vault amount=amount_b
        todo!("fill non-mechanical effects, events, transfers, calls")
    }
}
