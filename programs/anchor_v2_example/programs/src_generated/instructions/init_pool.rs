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
pub struct InitPool {
    #[account(mut)]
    pub signer: Signer,
    #[account(init, payer = signer, seeds = AnchorV2ExampleAccount::seeds(mint_authority), bump)]
    pub mint_authority: Account<()>,
    pub mint_a: Account<()>,
    pub mint_b: Account<()>,
    #[account(mut, init, payer = signer, seeds = AnchorV2ExampleAccount::seeds(pool), bump)]
    pub pool: Account<()>,
    #[account(mut, init, payer = signer, seeds = AnchorV2ExampleAccount::seeds(token_a_vault), bump)]
    pub token_a_vault: Account<Token>,
    #[account(mut, init, payer = signer, seeds = AnchorV2ExampleAccount::seeds(token_b_vault), bump)]
    pub token_b_vault: Account<Token>,
    #[account(mut, init, payer = signer, seeds = AnchorV2ExampleAccount::seeds(lp_mint), bump)]
    pub lp_mint: Account<()>,
    pub system_program: Program<()>,
    pub token_program: Program<()>,
}

impl InitPool {
    #[qed(verified, spec = "../anchor_v2_example.qedspec", handler = "init_pool", spec_hash = "5782553f392823a6")]
    #[inline(always)]
    pub fn handler(&mut self, bumps: &InitPoolBumps) -> Result<(), ProgramError> {
        guards::init_pool(self)?;
        // Spec effect (needs fill): token_a_amount set 0
        // Spec effect (needs fill): token_b_amount set 0
        // Spec effect (needs fill): total_lp_supply set 0
        todo!("fill non-mechanical effects, events, transfers, calls")
    }
}
