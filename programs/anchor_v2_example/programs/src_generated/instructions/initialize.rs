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
pub struct Initialize {
    pub signer: Signer,
}

impl Initialize {
    #[qed(verified, spec = "../anchor_v2_example.qedspec", handler = "initialize", spec_hash = "8f6a0b4972d2669f")]
    #[inline(always)]
    pub fn handler(&self) -> Result<(), ProgramError> {
        guards::initialize(self)?;
        Ok(())
    }
}
