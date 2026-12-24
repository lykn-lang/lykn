# S02b native pattern shadow execution

## Readback

The assigned source is `lang/.worktrees/p21-a01-callbacks` on
`codex/p21-a01-callbacks` at `6f6a68bb`. The [assignment](../cc-prompt.md),
[plan](../slice-plan.md), [ledger](../ledger.md) and
[controls](../../artifacts/s02-local-binding-controls.md) bound this repair.

In `crates/lykn-lang/src/analysis/parametric_construction.rs`,
`check_initializer` at 1915 infers the value before the atom-only early return
at 1972. Consequently destructuring leaves outer evidence in place.
`binding.rs:1019` supplies `binding_names_in_pattern` with the existing
`BindingKind::Bind` grammar and actual binding sites. For non-atom patterns,
remove stale evidence for those sites without assigning component facts.
Keep the atom path and its effect handling intact. `infer_let` saves and
restores facts and provenance at 2030 onward. Check nested scope restoration,
unrelated keys and discards, and initializer access to the incoming scope.

Test first with valid array and object alias shadows, then cover nested and
rest sites, unaffected names and restoration. Preserve the observed other
route differences. Local callable identity and ordinary result inference remain
open for later assignments.

## Native repair checkpoint

The first focused `cargo test -p lykn-lang --lib
test_callback_pattern_bindings_shadow_finite_captures -- --nocapture` failed
with exit 101. The array shadow was incorrectly accepted. After invalidating
actual pattern sites, the expanded focused run exposed the nested-do outer
restoration failure, also exit 101. Both failures remain part of this record.

The bounded do repair restores only pattern-shadowed names. It retains current
invalidation paths and declines to restore mutable evidence across opaque calls.
The focused tests cover array, distinct object key and alias, nested and rest
sites, grouped bindings, discarded names, unrelated names and nested outer
restoration with and without an opaque call. The same-name initializer is an
analysis-order control only. Its runtime TDZ behavior is documented in the
[controls](../../artifacts/s02-local-binding-controls.md).

`cargo test -p lykn-lang --lib test_callback_pattern_bindings -- --nocapture`
passed 2/2, zero ignored. The added mutated-selected-payload negative passed
1/1. `cargo test -p lykn-lang --lib analysis::parametric_construction::tests`
passed 69/69, zero ignored. Pattern sites clear trusted formal evidence and
selected-arm evidence is not restored across opaque calls. `git diff --check`
passed. The only source path changed is
`crates/lykn-lang/src/analysis/parametric_construction.rs`, SHA256
`a08fe1c0b57b3524ec78cee9aae4dea997d88d2e39954c3ea1c69889da34b90c`.
The matching CLI checked/stripped replay and full gates await the lead's build.
No browser, other source or teaching changes were made. S02b remains open.

## Correction 1 — lexical trust

The `a08fe1c0…` candidate remains superseded despite its green gates. The
mutable Parcel controls exposed lost trust after scoped shadows. The ordered
return pass also missed grouped bindings. The focused mutable-trust and
grouped-return tests each failed with exit 101 before correction. Adding the
ordered-let control exposed a further exit 101 before its repair.

The shared do scope now restores all actual binding sites, including scalar
siblings in groups. Ordered exits use the same scope. Let and temporary
ordered passes restore lexical trust with the existing flow records while
retaining real invalidations. Stored-use and match scope saves also preserve
trust across their child scopes. The mutable tests cover do, object let,
distinct names, explicit return, opaque mutation and discard. Group tests cover
both directions of outer scalar restoration. Existing selected-payload
negative controls remain green.

`cargo test -p lykn-lang --lib analysis::parametric_construction::tests`
passed 73/73, zero ignored. `git diff --check` passed. The frozen source SHA256
is `92d061f64ea258a068e1237382a45f6164f6a51bf50b34b8d4509d4cc811a3fa`.
Matching CLI and full gates are delegated to the lead. S02b remains open.

## Correction 2 — canonical invalidation

The `92d061f6…` candidate remains superseded despite full green gates. The
focused frozen-formal test failed with exit 101 because the scalar-only
restoration policy discarded a frozen application. The repair applies
`clear_invalidated_facts` to the saved outer flow, retains invalidated paths
from both flows and overlays only the hidden names' resulting state. It uses
the existing invalidation policy for frozen shells and mutable children.

The first mutable-child test used an unsupported callable and failed for an
unrelated diagnostic. It was replaced with the lead's wrapper control. The
next assertion failed because the actual diagnostic was selected-match evidence
loss. The corrected assertion checks that exact diagnostic. Frozen default,
explicit return and unshadowed positives pass, as do scalar and untouched
wrapper controls. Existing mutable, opaque, discard and selected negatives pass.

`cargo test -p lykn-lang --lib analysis::parametric_construction::tests`
passed 75/75, zero ignored. `git diff --check` passed. Frozen source SHA256
`c893cb007336d4396ea924362f9977757235e1804ff8f09a9cd55ecaf9f628df`.
The lead owns matching CLI and full gates. S02b remains open.
