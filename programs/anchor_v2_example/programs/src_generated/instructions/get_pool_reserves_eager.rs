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
pub struct GetPoolReservesEager {
    pub signer: Signer,
    #[account(seeds = AnchorV2ExampleAccount::seeds(pool), bump)]
    pub pool: Account<()>,
}

impl GetPoolReservesEager {
    #[qed(verified, spec = "../anchor_v2_example.qedspec", handler = "get_pool_reserves_eager", spec_hash = "bd55e1e2318ee84c")]
    #[inline(always)]
    pub fn handler(&self, bumps: &GetPoolReservesEagerBumps) -> Result<(), ProgramError> {
        guards::get_pool_reserves_eager(self)?;
        Ok(())
    }
}
