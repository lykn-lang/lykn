# CC correction 01 · Native lint and grouped scope diagnostics

Start from `676834c3e9df1f8462fcb352166929d0a7434420` on the same
dedicated source branch. Read this correction, the original prompt, plan
and ledger, and the ordinary scope-access cases in
`crates/lykn-lang/src/analysis/mod.rs`. Keep the accepted runtime semantics.

- Canonical `make check` stops at the new nested conditional in the native
  `multi-set!` validation with Clippy `collapsible_if` at
  `crates/lykn-lang/src/classifier/forms.rs`. Use the normal Rust let-chain.
- An actual native grouped-versus-expanded probe matched stdout exactly,
  including preserved writes on throw and the two evaluations of an ordinary
  complex cell target. Grouped stderr introduced false unused-binding warnings
  for `note`, `take-cell`, and `increase`. Inspect the real fixture at
  `/private/tmp/lykn-p03-grouped-forms.OUtn68bP/checks/native-s01/`.
  Add explicit grouped cases to the scope visitor alongside ordinary
  `Set` and `Swap`, traversing target, updater and RHS/extra args according
  to the existing operand roles. Add a focused regression for used
  bindings referenced only by groups. The existing `fail` warning occurs
  in both fixture variants and is outside this correction.

Reproduce with real native analyzer and CLI, rustfmt, Clippy and the affected
tests. Keep the correction bounded to native diagnostics and lint. Preserve
the original candidate and commit only applicable paths using contiguous
trailers. Research tooling is authored in Lykn. Use shell/CLI only for direct
invocation and simple filesystem lifecycle. No Python execution or alternate
scripting-language research tooling is authorized.
