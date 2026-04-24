import Lake
open Lake DSL

package anchor_v2_exampleProofs

require qedgenSupport from
  "./lean_solana"

@[default_target]
lean_lib Anchor_v2_exampleSpec where
  roots := #[`Spec]
