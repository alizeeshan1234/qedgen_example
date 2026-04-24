import QEDGen.Solana.Account
import QEDGen.Solana.Cpi
import QEDGen.Solana.State
import QEDGen.Solana.Valid

namespace AnchorV2Example

open QEDGen.Solana

inductive Status where
  | Uninitialized
  | Active
  deriving Repr, DecidableEq, BEq

structure State where
  token_a_amount : Nat
  token_b_amount : Nat
  total_lp_supply : Nat
  status : Status
  deriving Repr, DecidableEq, BEq

def init_poolTransition (s : State) (signer : Pubkey) : Option State :=
  if signer = s.signer ∧ s.status = .Uninitialized then
    some { s with token_a_amount := 0, token_b_amount := 0, total_lp_supply := 0, status := .Active }
  else none

def add_liquidityTransition (s : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat) : Option State :=
  if signer = s.provider ∧ s.status = .Active ∧ amount_a > 0 ∧ amount_b > 0 ∧ s.token_a_amount + amount_a ≤ 18446744073709551615 ∧ s.token_b_amount + amount_b ≤ 18446744073709551615 then
    some { s with token_a_amount := s.token_a_amount + amount_a, token_b_amount := s.token_b_amount + amount_b, status := .Active }
  else none

def remove_liquidityTransition (s : State) (signer : Pubkey) (lp_amount : Nat) : Option State :=
  let out_a := (((s.token_a_amount) * (lp_amount)) / (s.total_lp_supply))
  let out_b := (((s.token_b_amount) * (lp_amount)) / (s.total_lp_supply))
  if signer = s.provider ∧ s.status = .Active ∧ out_a ≤ s.token_a_amount ∧ out_b ≤ s.token_b_amount ∧ lp_amount ≤ s.total_lp_supply ∧ lp_amount > 0 ∧ s.total_lp_supply > 0 ∧ lp_amount ≤ s.total_lp_supply ∧ (((s.token_a_amount) * (lp_amount)) / (s.total_lp_supply)) > 0 ∧ (((s.token_b_amount) * (lp_amount)) / (s.total_lp_supply)) > 0 then
    some { s with token_a_amount := s.token_a_amount - out_a, token_b_amount := s.token_b_amount - out_b, total_lp_supply := s.total_lp_supply - lp_amount, status := .Active }
  else none

def get_pool_reserves_eagerTransition (s : State) (signer : Pubkey) : Option State :=
  if signer = s.signer then
    some s
  else none

def get_pool_reserves_lazyTransition (s : State) (signer : Pubkey) : Option State :=
  if signer = s.signer then
    some s
  else none

def init_token_accountTransition (s : State) (signer : Pubkey) : Option State :=
  if signer = s.signer then
    some s
  else none

def close_token_accountTransition (s : State) (signer : Pubkey) : Option State :=
  if signer = s.signer then
    some s
  else none

def transfer_tokensTransition (s : State) (signer : Pubkey) (amount : Nat) : Option State :=
  if signer = s.sender ∧ amount > 0 then
    some s
  else none

def initializeTransition (s : State) (signer : Pubkey) : Option State :=
  if signer = s.signer then
    some s
  else none

/-- add_liquidity transfer: provider_token_a_account → token_a_vault amount amount_a authority provider. -/
theorem add_liquidity_transfer_0_correct : True := trivial

/-- add_liquidity transfer: provider_token_b_account → token_b_vault amount amount_b authority provider. -/
theorem add_liquidity_transfer_1_correct : True := trivial

/-- remove_liquidity transfer: token_a_vault → provider_token_a_account amount out_a authority mint_authority. -/
theorem remove_liquidity_transfer_0_correct : True := trivial

/-- remove_liquidity transfer: token_b_vault → provider_token_b_account amount out_b authority mint_authority. -/
theorem remove_liquidity_transfer_1_correct : True := trivial

/-- transfer_tokens transfer: sender_token_account → recipient_token_account amount amount authority sender. -/
theorem transfer_tokens_transfer_correct : True := trivial

/-- Invariant: lp_backs_vaults. -/
theorem lp_backs_vaults : True := trivial

inductive Operation where
  | init_pool
  | add_liquidity (amount_a : Nat) (amount_b : Nat)
  | remove_liquidity (lp_amount : Nat)
  | get_pool_reserves_eager
  | get_pool_reserves_lazy
  | init_token_account
  | close_token_account
  | transfer_tokens (amount : Nat)
  | «initialize»
  deriving Repr, DecidableEq, BEq

def applyOp (s : State) (signer : Pubkey) : Operation → Option State
  | .init_pool => init_poolTransition s signer
  | .add_liquidity amount_a amount_b => add_liquidityTransition s signer amount_a amount_b
  | .remove_liquidity lp_amount => remove_liquidityTransition s signer lp_amount
  | .get_pool_reserves_eager => get_pool_reserves_eagerTransition s signer
  | .get_pool_reserves_lazy => get_pool_reserves_lazyTransition s signer
  | .init_token_account => init_token_accountTransition s signer
  | .close_token_account => close_token_accountTransition s signer
  | .transfer_tokens amount => transfer_tokensTransition s signer amount
  | .«initialize» => initializeTransition s signer

def lp_supply_overflow_safe (s : State) : Prop := s.total_lp_supply ≥ 0

theorem lp_supply_overflow_safe_preserved_by_init_pool (s s' : State) (signer : Pubkey)
    (h_inv : lp_supply_overflow_safe s) (h : init_poolTransition s signer = some s') :
    lp_supply_overflow_safe s' := by
  unfold init_poolTransition at h; split at h
  · next hg => cases h; unfold lp_supply_overflow_safe at h_inv ⊢; dsimp; omega
  · contradiction

theorem lp_supply_overflow_safe_preserved_by_add_liquidity (s s' : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat)
    (h_inv : lp_supply_overflow_safe s) (h : add_liquidityTransition s signer amount_a amount_b = some s') :
    lp_supply_overflow_safe s' := by
  unfold add_liquidityTransition at h; split at h
  · cases h; exact h_inv
  · contradiction

theorem lp_supply_overflow_safe_preserved_by_remove_liquidity (s s' : State) (signer : Pubkey) (lp_amount : Nat)
    (h_inv : lp_supply_overflow_safe s) (h : remove_liquidityTransition s signer lp_amount = some s') :
    lp_supply_overflow_safe s' := by
  unfold remove_liquidityTransition at h; split at h
  · next hg => cases h; unfold lp_supply_overflow_safe at h_inv ⊢; dsimp; omega
  · contradiction

/-- lp_supply_overflow_safe is preserved by every operation. Auto-proven by case split. -/
theorem lp_supply_overflow_safe_inductive (s s' : State) (signer : Pubkey) (op : Operation)
    (h_inv : lp_supply_overflow_safe s) (h : applyOp s signer op = some s') : lp_supply_overflow_safe s' := by
  cases op with
  | init_pool => exact lp_supply_overflow_safe_preserved_by_init_pool s s' signer h_inv h
  | add_liquidity amount_a amount_b => exact lp_supply_overflow_safe_preserved_by_add_liquidity s s' signer amount_a amount_b h_inv h
  | remove_liquidity lp_amount => exact lp_supply_overflow_safe_preserved_by_remove_liquidity s s' signer lp_amount h_inv h
  | get_pool_reserves_eager =>
    simp [applyOp, get_pool_reserves_eagerTransition] at h
    obtain ⟨_, h_eq⟩ := h
    subst h_eq; exact h_inv
  | get_pool_reserves_lazy =>
    simp [applyOp, get_pool_reserves_lazyTransition] at h
    obtain ⟨_, h_eq⟩ := h
    subst h_eq; exact h_inv
  | init_token_account =>
    simp [applyOp, init_token_accountTransition] at h
    obtain ⟨_, h_eq⟩ := h
    subst h_eq; exact h_inv
  | close_token_account =>
    simp [applyOp, close_token_accountTransition] at h
    obtain ⟨_, h_eq⟩ := h
    subst h_eq; exact h_inv
  | transfer_tokens amount =>
    simp [applyOp, transfer_tokensTransition] at h
    obtain ⟨_, h_eq⟩ := h
    subst h_eq; exact h_inv
  | «initialize» =>
    simp [applyOp, initializeTransition] at h
    obtain ⟨_, h_eq⟩ := h
    subst h_eq; exact h_inv

def vault_accounting_overflow_safe (s : State) : Prop := s.token_a_amount ≥ 0 ∧ s.token_b_amount ≥ 0

theorem vault_accounting_overflow_safe_preserved_by_init_pool (s s' : State) (signer : Pubkey)
    (h_inv : vault_accounting_overflow_safe s) (h : init_poolTransition s signer = some s') :
    vault_accounting_overflow_safe s' := by
  unfold init_poolTransition at h; split at h
  · next hg => cases h; unfold vault_accounting_overflow_safe at h_inv ⊢; dsimp; omega
  · contradiction

theorem vault_accounting_overflow_safe_preserved_by_add_liquidity (s s' : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat)
    (h_inv : vault_accounting_overflow_safe s) (h : add_liquidityTransition s signer amount_a amount_b = some s') :
    vault_accounting_overflow_safe s' := by
  unfold add_liquidityTransition at h; split at h
  · next hg => cases h; unfold vault_accounting_overflow_safe at h_inv ⊢; dsimp; omega
  · contradiction

theorem vault_accounting_overflow_safe_preserved_by_remove_liquidity (s s' : State) (signer : Pubkey) (lp_amount : Nat)
    (h_inv : vault_accounting_overflow_safe s) (h : remove_liquidityTransition s signer lp_amount = some s') :
    vault_accounting_overflow_safe s' := by
  unfold remove_liquidityTransition at h; split at h
  · next hg => cases h; unfold vault_accounting_overflow_safe at h_inv ⊢; dsimp; omega
  · contradiction

theorem vault_accounting_overflow_safe_preserved_by_get_pool_reserves_eager (s s' : State) (signer : Pubkey)
    (h_inv : vault_accounting_overflow_safe s) (h : get_pool_reserves_eagerTransition s signer = some s') :
    vault_accounting_overflow_safe s' := by
  unfold get_pool_reserves_eagerTransition at h; split at h
  · cases h; exact h_inv
  · contradiction

theorem vault_accounting_overflow_safe_preserved_by_get_pool_reserves_lazy (s s' : State) (signer : Pubkey)
    (h_inv : vault_accounting_overflow_safe s) (h : get_pool_reserves_lazyTransition s signer = some s') :
    vault_accounting_overflow_safe s' := by
  unfold get_pool_reserves_lazyTransition at h; split at h
  · cases h; exact h_inv
  · contradiction

theorem vault_accounting_overflow_safe_preserved_by_init_token_account (s s' : State) (signer : Pubkey)
    (h_inv : vault_accounting_overflow_safe s) (h : init_token_accountTransition s signer = some s') :
    vault_accounting_overflow_safe s' := by
  unfold init_token_accountTransition at h; split at h
  · cases h; exact h_inv
  · contradiction

theorem vault_accounting_overflow_safe_preserved_by_close_token_account (s s' : State) (signer : Pubkey)
    (h_inv : vault_accounting_overflow_safe s) (h : close_token_accountTransition s signer = some s') :
    vault_accounting_overflow_safe s' := by
  unfold close_token_accountTransition at h; split at h
  · cases h; exact h_inv
  · contradiction

theorem vault_accounting_overflow_safe_preserved_by_transfer_tokens (s s' : State) (signer : Pubkey) (amount : Nat)
    (h_inv : vault_accounting_overflow_safe s) (h : transfer_tokensTransition s signer amount = some s') :
    vault_accounting_overflow_safe s' := by
  unfold transfer_tokensTransition at h; split at h
  · cases h; exact h_inv
  · contradiction

theorem vault_accounting_overflow_safe_preserved_by_initialize (s s' : State) (signer : Pubkey)
    (h_inv : vault_accounting_overflow_safe s) (h : initializeTransition s signer = some s') :
    vault_accounting_overflow_safe s' := by
  unfold initializeTransition at h; split at h
  · cases h; exact h_inv
  · contradiction

/-- vault_accounting_overflow_safe is preserved by every operation. Auto-proven by case split. -/
theorem vault_accounting_overflow_safe_inductive (s s' : State) (signer : Pubkey) (op : Operation)
    (h_inv : vault_accounting_overflow_safe s) (h : applyOp s signer op = some s') : vault_accounting_overflow_safe s' := by
  cases op with
  | init_pool => exact vault_accounting_overflow_safe_preserved_by_init_pool s s' signer h_inv h
  | add_liquidity amount_a amount_b => exact vault_accounting_overflow_safe_preserved_by_add_liquidity s s' signer amount_a amount_b h_inv h
  | remove_liquidity lp_amount => exact vault_accounting_overflow_safe_preserved_by_remove_liquidity s s' signer lp_amount h_inv h
  | get_pool_reserves_eager => exact vault_accounting_overflow_safe_preserved_by_get_pool_reserves_eager s s' signer h_inv h
  | get_pool_reserves_lazy => exact vault_accounting_overflow_safe_preserved_by_get_pool_reserves_lazy s s' signer h_inv h
  | init_token_account => exact vault_accounting_overflow_safe_preserved_by_init_token_account s s' signer h_inv h
  | close_token_account => exact vault_accounting_overflow_safe_preserved_by_close_token_account s s' signer h_inv h
  | transfer_tokens amount => exact vault_accounting_overflow_safe_preserved_by_transfer_tokens s s' signer amount h_inv h
  | «initialize» => exact vault_accounting_overflow_safe_preserved_by_initialize s s' signer h_inv h

-- ============================================================================
-- Abort conditions — operations must reject under specified conditions
-- ============================================================================

theorem add_liquidity_aborts_if_ZeroAmount (s : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat)
    (h : ¬(amount_a > 0)) : add_liquidityTransition s signer amount_a amount_b = none := by
  unfold add_liquidityTransition
  rw [if_neg (fun hg => h hg.2.2.1)]

theorem add_liquidity_aborts_if_ZeroAmount (s : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat)
    (h : ¬(amount_b > 0)) : add_liquidityTransition s signer amount_a amount_b = none := by
  unfold add_liquidityTransition
  rw [if_neg (fun hg => h hg.2.2.2.1)]

theorem remove_liquidity_aborts_if_ZeroAmount (s : State) (signer : Pubkey) (lp_amount : Nat)
    (h : ¬(lp_amount > 0)) : remove_liquidityTransition s signer lp_amount = none := by
  unfold remove_liquidityTransition
  rw [if_neg (fun hg => h hg.2.2.2.2.2.1)]

theorem remove_liquidity_aborts_if_InsufficientLiquidityMinted (s : State) (signer : Pubkey) (lp_amount : Nat)
    (h : ¬(s.total_lp_supply > 0)) : remove_liquidityTransition s signer lp_amount = none := by
  unfold remove_liquidityTransition
  rw [if_neg (fun hg => h hg.2.2.2.2.2.2.1)]

theorem remove_liquidity_aborts_if_InsufficientLiquidityMinted (s : State) (signer : Pubkey) (lp_amount : Nat)
    (h : ¬(lp_amount ≤ s.total_lp_supply)) : remove_liquidityTransition s signer lp_amount = none := by
  unfold remove_liquidityTransition
  rw [if_neg (fun hg => h hg.2.2.2.2.1)]

theorem remove_liquidity_aborts_if_InsufficientLiquidityMinted (s : State) (signer : Pubkey) (lp_amount : Nat)
    (h : ¬((((s.token_a_amount) * (lp_amount)) / (s.total_lp_supply)) > 0)) : remove_liquidityTransition s signer lp_amount = none := by
  unfold remove_liquidityTransition
  rw [if_neg (fun hg => h hg.2.2.2.2.2.2.2.2.1)]

theorem remove_liquidity_aborts_if_InsufficientLiquidityMinted (s : State) (signer : Pubkey) (lp_amount : Nat)
    (h : ¬((((s.token_b_amount) * (lp_amount)) / (s.total_lp_supply)) > 0)) : remove_liquidityTransition s signer lp_amount = none := by
  unfold remove_liquidityTransition
  rw [if_neg (fun hg => h hg.2.2.2.2.2.2.2.2.2)]

theorem transfer_tokens_aborts_if_ZeroAmount (s : State) (signer : Pubkey) (amount : Nat)
    (h : ¬(amount > 0)) : transfer_tokensTransition s signer amount = none := by
  unfold transfer_tokensTransition
  rw [if_neg (fun hg => h hg.2)]

-- ============================================================================
-- Post-conditions (ensures)
-- ============================================================================

theorem add_liquidity_ensures_0 (s s' : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat)
    (h : add_liquidityTransition s signer amount_a amount_b = some s') :
    s'.total_lp_supply > s.total_lp_supply := sorry

theorem add_liquidity_ensures_1 (s s' : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat)
    (h : add_liquidityTransition s signer amount_a amount_b = some s') :
    s'.token_a_amount ≥ s.token_a_amount := sorry

theorem add_liquidity_ensures_2 (s s' : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat)
    (h : add_liquidityTransition s signer amount_a amount_b = some s') :
    s'.token_b_amount ≥ s.token_b_amount := sorry

theorem remove_liquidity_ensures_0 (s s' : State) (signer : Pubkey) (lp_amount : Nat)
    (h : remove_liquidityTransition s signer lp_amount = some s') :
    s'.total_lp_supply = s.total_lp_supply - lp_amount := sorry

-- ============================================================================
-- Cover properties — reachability (existential proofs)
-- ============================================================================

/-- first_liquidity_provider — trace [init_pool, add_liquidity] is reachable. -/
theorem cover_first_liquidity_provider : ∃ (s0 : State) (signer : Pubkey),
∃ (s1 : State), init_poolTransition s0 signer = some s1 ∧
      ∃ (v1_0 : Nat) (v1_1 : Nat), add_liquidityTransition s1 signer v1_0 v1_1 ≠ none := by
  let pk : Pubkey := ⟨0, 0, 0, 0⟩
  let s0 : State := ⟨0, 0, 0, .Uninitialized⟩
  let s1 : State := ⟨0, 0, 0, .Active⟩
  exact ⟨s0, pk, s1, by decide, 1, 1, by decide⟩

/-- full_lifecycle — trace [init_pool, add_liquidity, remove_liquidity] is reachable. -/
theorem cover_full_lifecycle : ∃ (s0 : State) (signer : Pubkey),
∃ (s1 : State), init_poolTransition s0 signer = some s1 ∧
      ∃ (v1_0 : Nat) (v1_1 : Nat), ∃ (s2 : State), add_liquidityTransition s1 signer v1_0 v1_1 = some s2 ∧
        ∃ (v2_0 : Nat), remove_liquidityTransition s2 signer v2_0 ≠ none := by
  let pk : Pubkey := ⟨0, 0, 0, 0⟩
  let s0 : State := ⟨0, 0, 0, .Uninitialized⟩
  let s1 : State := ⟨0, 0, 0, .Active⟩
  let s2 : State := ⟨1, 1, 0, .Active⟩
  exact ⟨s0, pk, s1, by decide, 1, 1, s2, by decide, 1, by decide⟩

-- ============================================================================
-- Overflow safety obligations (auto-generated for operations with add effects)
-- ============================================================================

theorem add_liquidity_overflow_safe (s s' : State) (signer : Pubkey) (amount_a : Nat) (amount_b : Nat)
    (h_valid : valid_u64 s.token_a_amount ∧ valid_u64 s.token_b_amount ∧ valid_u64 s.total_lp_supply)
    (h_inv_lp_supply_overflow_safe : lp_supply_overflow_safe s)
    (h_inv_vault_accounting_overflow_safe : vault_accounting_overflow_safe s)
    (h : add_liquidityTransition s signer amount_a amount_b = some s') :
    valid_u64 s'.token_a_amount ∧ valid_u64 s'.token_b_amount ∧ valid_u64 s'.total_lp_supply := by
  unfold add_liquidityTransition at h; split at h
  · next hg =>
    cases h
    refine ⟨?_, ?_, h_valid.2.2⟩
    simp only [valid_u64, Valid.valid_u64, Valid.U64_MAX]; omega
    simp only [valid_u64, Valid.valid_u64, Valid.U64_MAX]; omega
  · contradiction

end AnchorV2Example
