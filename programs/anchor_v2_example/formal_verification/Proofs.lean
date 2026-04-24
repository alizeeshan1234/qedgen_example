/-
Proofs.lean — user-owned preservation proofs.

`qedgen codegen` bootstraps this file once and never touches it again.
Spec.lean is regenerated; this file is durable. `qedgen check`
(and `qedgen reconcile`) flag orphan theorems (handler removed from
spec) and missing obligations (new `preserved_by` declared).
-/
import Spec

namespace AnchorV2Example

open QEDGen.Solana

-- Preservation obligations the spec expects.
-- Write each theorem against the signature generated in Spec.lean
-- (the handler's transition + the property predicate). Close with
-- tactics like `unfold`, `omega`, or `simp_all` as appropriate, or
-- `QEDGen.Solana.IndexedState.forall_update_pres` for per-account
-- invariants in Map-backed specs.
--
--   theorem lp_supply_overflow_safe_preserved_by_add_liquidity
--   theorem lp_supply_overflow_safe_preserved_by_init_pool
--   theorem lp_supply_overflow_safe_preserved_by_remove_liquidity
--   theorem vault_accounting_overflow_safe_preserved_by_add_liquidity
--   theorem vault_accounting_overflow_safe_preserved_by_close_token_account
--   theorem vault_accounting_overflow_safe_preserved_by_get_pool_reserves_eager
--   theorem vault_accounting_overflow_safe_preserved_by_get_pool_reserves_lazy
--   theorem vault_accounting_overflow_safe_preserved_by_init_pool
--   theorem vault_accounting_overflow_safe_preserved_by_init_token_account
--   theorem vault_accounting_overflow_safe_preserved_by_initialize
--   theorem vault_accounting_overflow_safe_preserved_by_remove_liquidity
--   theorem vault_accounting_overflow_safe_preserved_by_transfer_tokens

end AnchorV2Example
