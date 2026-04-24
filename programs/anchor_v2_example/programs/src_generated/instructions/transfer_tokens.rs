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
pub struct TransferTokens {
    #[account(mut)]
    pub sender: Signer,
    pub receiver: Account<()>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(sender_token_account), bump)]
    pub sender_token_account: Account<Token>,
    #[account(mut, seeds = AnchorV2ExampleAccount::seeds(recipient_token_account), bump)]
    pub recipient_token_account: Account<Token>,
    pub mint: Account<()>,
    pub token_program: Program<()>,
}

impl TransferTokens {
    #[qed(verified, spec = "../anchor_v2_example.qedspec", handler = "transfer_tokens", spec_hash = "1d92ee69460bbffa")]
    #[inline(always)]
    pub fn handler(&mut self, amount: u64, bumps: &TransferTokensBumps) -> Result<(), ProgramError> {
        guards::transfer_tokens(self, amount)?;
        // Spec transfer: sender_token_account -> recipient_token_account amount=amount
        todo!("fill non-mechanical effects, events, transfers, calls")
    }
}
