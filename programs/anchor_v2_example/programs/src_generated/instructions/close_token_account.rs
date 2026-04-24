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
pub struct CloseTokenAccount {
    #[account(mut)]
    pub signer: Signer,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(token_account), bump)]
    pub token_account: Account<Token>,
    pub mint: Account<()>,
    pub system_program: Program<()>,
    pub token_program: Program<()>,
}

impl CloseTokenAccount {
    #[qed(verified, spec = "../anchor_v2_example.qedspec", handler = "close_token_account", spec_hash = "711d190a4ee8f578")]
    #[inline(always)]
    pub fn handler(&mut self, bumps: &CloseTokenAccountBumps) -> Result<(), ProgramError> {
        guards::close_token_account(self)?;
        Ok(())
    }
}
