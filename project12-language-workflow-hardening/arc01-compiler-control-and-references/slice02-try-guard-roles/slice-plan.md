# S02 — Try guard roles

Status: closed10/10 with verified remote delivery; version1.4;
2026-12-16. Project12 Arc01, Two-Contributor
Autonomous Mode. Current delivery includes the Operator's authorized per-slice
remote release/0.6.x, Book-main publication and planning synchronization below.
Source and Book task homes/branches are unchanged; the current refinement inputs
were rebased S02 source `38bae33c9af77285daa7ce08339d593e90594a65` and Book
`38061f2eae7391f39743f17a2e896d40acf919b3`. Both are clean. CDC owns planning
and independent review; selected CC `gpt-6-luna` high receives exclusive source/
Book mutation/index ownership at dispatch. CDC is `gpt-6.1-sol` high; no
substitution. The full Arc01-only authority/endpoint is in the arc preflight.

## Outcome, design and scope

Final delivered pair: source97e959a45bef05baa45c78f06f752f09a44f8e8f /
Book38061f2eae7391f39743f17a2e896d40acf919b3, both remote workflows successful,
final planning receipt504a9f93 pushed/read back. Earlier baseline/hold text
below records the execution history; no current approval or delivery hold remains.

D-2612-TGRD: non-tail guards in try/catch execute as statements, and finally
cleanup statements keep statement roles. Original guard true returns true,
false throws/catches and returns false, with exact once-only effects. Consumed
no-else if remains rejected, including a binding initializer nested inside the
same try. Preserve accepted function-tail/catch values, finalizer semantics,
anonymous bodies and S01 abrupt exits. Do not admit arbitrary expression try.

CDC inspected the accepted S01 source and unchanged native classifier walker
`walk_no_else_if_expression`, `walk_do_args`, `walk_function_body`,
`semantic_roles::{sequence_use,function_body_use,BodyPolicy,ExprUse}`; native
emitter `emit_direct_try_children`, `emit_kernel_children`, `emit_expr_inner_mode`
and `emit_kernel_root`; public `expandTryStatement`, `expandTryResult`,
`expandResultClause` and classifier deferred-body hooks. The native walker
currently gives every try child its inherited consumed role. Separately, the
legacy native emitter gives catch children generic Value roles. S01 Book
execution independently reproduced that latter statement-try boundary; it is
not inherently a consumed catch tail. Public expansion already has grammar-
owned sequence handling; verify actual behavior before claiming a JS fix.

Recommended repair: one grammar-owned classifier try sequence adapter, reusing
`sequence_use`; protected body/catch prefixes are Statement, only their final
result inherits the consumed function-tail role, finally remains Statement.
Catch binder is structural and is not a body expression. For an overall
statement try every executable body/catch/finally child is Statement. Native
legacy emission can reuse existing `emit_direct_try_children` for Statement
tries without turning on the direct-return-region flag; preserve each caller's
flag and keep the result-tail adapter unchanged. Cover `kernel:try` where that
escape enters the same supported grammar. Recommended mechanism, binding roles.
CC may improve private implementation mechanics within that contract and must
explain the reason. No new public API, dependency, generic walker or control-
flow rewrite. Malformed clauses retain honest source errors/no panic.

Applied domain guidance: Rust borrowed AST slices/private invariants AP-02/06,
explicit multi-arm role matching AP-05 CONSIDER; JS Error ID-01/04 preserve actual
Error identity; Deno testing ID-01/03/04 real awaited executions, no automatic
grants; testing Proportionate Proof and observation populations require positive
and *nested consumed negative* controls through actual compiler routes. Ledger
independence separates CC attestation from CDC acceptance. No concurrency or
runtime-resource API changes are involved. Source philosophy overrides generic
skill configuration/runtime defaults.

Book mapped pages: chapter9 exceptions, chapter6 conditional, chapter33
classifier. S01 also explicitly receives revisiting its four unnecessarily
explicit catch alternatives in chapter7 functions, chapter8 strip, chapter9
exceptions and chapter33 phases once admission is correct: six unique Book
files total. CDC read all six at the accepted Book revision (S01 pages plus
the complete conditional/classifier lessons); retain their useful teaching and
do not turn this into a general conditional-language rewrite. Show positive
non-tail guards and an honest consumed-if rejection. No Chapter39 work.

## Readiness and verification

Author readiness: source-grounded and design-complete for the bounded role
repair, with existing helpers/callers, source states, private shape, exact
positive/negative/effect oracles and paired Book homes resolved. [cc-prompt.md](cc-prompt.md)
is the complete implementation spine, required-reading/intake and return contract.
No new investigation tranche or unresolved semantic choice is delegated.

Eight [ledger](ledger.md) rows govern close. Full `make check`, actual focused
native/public/browser/JSON/cold embedded runtime, retained S01/tail-try/anonymous
and validation negatives; committed citation and applicable existing package/
delivery tests; all changed Book fences with actual nonzero counts, native
examples and negatives, normal HTML/EPUB and rendered/navigation review. Retain
warnings, failures, counts and unrun checks. Known loopback/renderer image network
requirements may use narrow tool permission flow; no safety bypass or skipped
gate. Task-local proven Book tools live `/private/tmp/lykn-p12-a01-tools/bin`:
mdbook/epub0.5.4, Mermaid0.17.1 (its mdbook0.5.0 build warning remains visible).
Deno2.9.6 temporary runtime and standard Deno cache are established in S01.

`artifacts/cc-evidence.md` is the intake/command/evidence home, justified by
independent reproducibility; long outputs may stay in ignored source/Book
`target/p12-a01/s02/`. Close-set records are authored only at actual return/
review. No Python execution is permitted. All authored helper/script/validator/
JSON/evidence-processing/orchestration logic must be Lykn; no npm/Node executable
or Elixir. No generated JS/maps repair, auto-snapshots or gate bypass. Preserve
other worktrees/planning changes; no integration/external action authority.

## Assignment history

| Assignment | Date | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| `cc-prompt.md` | 2026-12-16 | none; accepted S01 is input | Initial try-role and paired Book implementation | returned; preserved |
| `cc-prompt-iteration01.md` | 2026-12-16 | initial candidate, mechanically rebased | Remove duplicate catch-binding grammar; reuse lexical_regions default projection | accepted; current executed assignment |

Refinement passes1/5 completed. The initial candidate added a
recursive catch-pattern walker despite the arc's existing-machinery contract.
CDC's initial recipe did not identify the canonical projection precisely;
iteration01 supplies the source-cited repair without expanding semantics or Book
scope. All initial observations and original commits remain preserved.

Version1.1 Operator integration amendment: after candidate acceptance, new
S02-09/10 require current remote lang main/release/0.6.x/planning and Book-main
checks, recovery/foreign-history preservation before necessary rebase,
fast-forward lang release/0.6.x and Book main, normal pushes/readbacks and actual
CI/Pages/rolling-EPUB outcomes, then reconciled planning push. Duncan explicitly
corrected lang-main target and approved Book publication. Initial prompt unchanged:
CC may finish its original eight candidate rows/local paired commits, then
yield. CDC coordinates the new integration rows after root's read-only
preflight/explicit synchronization handoff. **Formal close and S03 dispatch are
held** until S01 catch-up and delivery baselines reconcile. CDC now owns all
synchronization after root handoff. No remaining target/publication approval
hold; no force push, merge commit, tag or language package release. Changed baselines require
fresh affected/full verification. No refinement budget reset or concurrent Git
mutation is authorized.

Execution note, 2026-12-16: root briefly held planning writes while checking a
reported pull failure. CC had made no planning mutation and retained intake in
owned ignored source target meanwhile; source/Book work continued against the
unchanged issued assignment. Root established a same-second fetch/local-commit
race on macpro.local, distinct from the laptop checkout, and cleared the hold.
CDC revalidated HEAD1f5d7ea8, clean status and exact prompt/plan/ledger equality
to HEAD before resuming. No reset, removal, rebase, merge, push or synchronization
was performed; remote divergence remains separately held for a controlled stop.
