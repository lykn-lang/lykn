# S03 correction 01 · preserve ordinary non-list diagnostics

Continue the [initial S03 assignment](cc-prompt.md) against S02b `4f0a55e1`.
Lead authorised this bounded product correction during S03 intake. Preserve
the existing corpus work and keep this semantic delta distinct in the return;
lead may commit its hunks separately. No Git writes. This is the first issued
S03 correction; preserve all prompts and the five-pass limit.

## Confirmed finding

S03's full Rust run exposed four unchanged diagnostic tests failing in the
accepted S02b classifier. Evidence is `target/a22-s03-cc/rust-second.log`,
including `test_classify_fn_non_list_params_error`,
`test_classify_lambda_non_list_params_error`,
`test_classify_func_multi_clause_non_list_error` and
`test_classify_match_clause_not_list`. Their inputs are ordinary atoms, not
reader-generated lists. Do not update those assertions to accept new wording.

The S02b guards call `as_syntax_list().is_none()` before existing non-list arms.
Consequently `(fn bad body)` / `(lambda bad body)` now report a parameter
*syntax* list instead of the existing parameter-list diagnostic; the ordinary
func/match clause errors are likewise preempted. This violates the issued
preservation boundary. Adjacent guards also change generator/cond wording and
if-let/when-let non-list span selection despite identical wording.

## Bounded repair

Inspect `crates/lykn-lang/src/classifier/forms.rs` at:

- `classify_cond` (~2206), `parse_func_clause` (~3304),
  `parse_genfunc_clause` (~3520), `classify_genfn` (~3636),
  `parse_match_clause` (~3700), `classify_if_let` (~3923),
  `classify_when_let` (~3959), `classify_fn` (~3992),
  `classify_lambda` (~4023).

Restrict the new origin-specific rejection to actual `SExpr::List` containers
whose `origin` is present. Let every true non-list take its prior match arm,
including its prior source span. Keep existing malformed ordinary list/arity
diagnostics and the effective-clause selection rule. The simple implementation
shape is an explicit `List { origin: Some(_), .. }` guard at the existing
role decoder, followed by the existing match; a new scanner or AST redesign
is unnecessary. Check whether any other newly added guard has this same
mechanism, without broadening into unrelated diagnostic rewrites.

Add durable regression coverage for ordinary atoms/keywords/strings and
reader-origin lists in the affected role families. Assert the relevant
diagnostic and actual authored span where the classifier exposes it. Reuse
the existing four tests unchanged; preserve meaningful adjacent malformed-list
controls. Compare actual `2400fa8b` native diagnostics for the ordinary controls,
not just a guessed substring. Replay Public/browser non-list partners against
that exact baseline too; retain their established messages rather than forcing
backend wording to match. Public already uses list-only origin guards at several
of these sites, so do not edit JS without an actual discrepancy.

Run all classifier tests plus affected CLI reader-intent tests and the fresh
S03 full gates after the repair. Keep reader-origin refusals green, including
macro, nested check-only, module and prefix witnesses. Report the exact
production hunks separately from fixture literals and preserve both prior
full Rust runs. Do not claim a new S02b gate retroactively; record this later
discovery in S03 and its bubble-up.

The remaining S03 corpus work is still authorised. Do not weaken diagnostics,
skip tests, add `--allow-dirty` or invent legacy acceptance to make the gate
green. Use task Cargo cache `target/a22-cc` only with incremental off and
dev/test debug0, serial heavy builds, and outside-checkout scratch TMPDIR for
integration fixtures. Evidence remains under `target/a22-s03-cc`.

No Python execution is permitted. All new research/editing/orchestration helpers
are bounded Lykn-only scratch; no Ruby, Fennel, handwritten JavaScript helpers,
Node, new dependencies or shipped conversion tools. Product code/tests follow
repository languages. Lead owns Git and final integration. No S04 work before
S03 independent acceptance/handoff.
