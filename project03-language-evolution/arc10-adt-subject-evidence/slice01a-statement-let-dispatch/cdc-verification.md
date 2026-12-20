# Slice 01a independent CDC verification

2026-12-19. Assigned CDC `/root/evidence_cdc`, separate from compiler and
Book CC contexts. **Accepted locally.** QL-01–05 cover the focused repair
and paired lesson. S02 evidence propagation and release integration remain open.

## Reviewed state and scope

- Approved open set: planning `656d8e02`, Slice 01a.
- Compiler: `4c39dd12b4c6644abed9cb35ad0199713c5024ce`, tree
  `a7414d82467aa06e1420747d8a6b9df169512131`, parent `746202ca`.
  Two paths: `crates/lykn-lang/src/analysis/lexical_owners.rs` and
  `crates/lykn-cli/tests/native_semantic_preparation.rs`.
- Book: `948f24361ce2e51fd5b2c6a7f75d28f80966dd73`, one path:
  `src/part2/chapter10/6-match-expression.md`.
- Independent source and Book clones, Cargo target and Deno/XDG cache are
  under `/private/tmp/lykn-p03-a10.ibqxv6jL/repair/cdc`. Native builds used
  locked/offline Cargo. The actual Deno 2.9.6 executable was used throughout.
  No mocks, substitute language scripts, generated-JS edits, identity changes,
  dependencies, publication or shared candidate writes were used.
- The initial compiler commit `512d0367` was amended only to make mandatory
  trailers contiguous. Full-tree equality with final `4c39dd12` was verified;
  parent stayed `746202ca`. Both final commits' two trailers parse correctly.

## Independent functional and regression evidence

`replay-repair.lykn` preserves the 23-input semantic oracle and complete real
CLI/Deno observations in `target/{before,after}-matrix.json`. The baseline
was built independently from `746202ca`; it fails 38 assertions. The final
implementation tree passes with **zero** failures across native check, both
native emissions and strict Public execution. Every route's actual result or
error phase is checked, not just its exit code.

The matrix covers complete literal arms, reverse arm order, no outside owner
use, wildcard fallback, payload binding, sequential namespace/value aliases,
nested value and namespace shadows with outer re-entry, a destructuring
default after a namespace alias, destructuring, named and aliased annotations,
initializer/alias side-effect order, one payload getter read, guard effects,
partial defensive failure and unchanged direct/expression-let/block controls.
Same-spelled Left/Right cases remain different owners. A fresh wrong-owner
subject now gets the existing different-owner diagnostic at 3:47 rather than
the old duplicate-legacy-constructor error.

Two additional controls return an unbranded tagged object from a real `:any`
factory. Checked direct `:Choice` and alias `:C` scoped bindings now throw the
correct TypeError; stripped outputs still print `passed`. Strict Public agrees
with the checked behavior. These are runtime annotation checks, not new static
owner evidence for later matches. Initial attempts using object literals
correctly hit the existing static literal diagnostic; those setup results were
preserved separately and were corrected before the final comparison.

The final named partial subject still compiles and throws
`match: no matching pattern` in both native modes and Public. S02 has not been
implemented accidentally. The direct, expression-let and block complete
controls have byte-identical before/after JavaScript in both modes (six `cmp`
checks, all exit 0).

The durable real CLI integration test
`statement_let_dispatch_and_scope_are_preserved_in_both_modes` passed in the
independent build. Its four table entries exercise payload, namespace-only
use, silent wrong-arm literal results and wildcard, in both modes. All 26
`analysis::lexical_owners` unit tests also passed independently. S01's retained
red cases and the arbiter's final regression-on-release run establish sensitivity.

## Diff assessment

The missing classified `SurfaceForm::Let` arm was the cause. The repair clones
the incoming scope, captures each named annotation, observes its initializer
and retained pattern expressions, then introduces the binding/owner alias.
The body uses the completed local environment; the outer environment survives.

The final patch retains nested expressions on their previous raw ScopedLet
route. A small shared helper now observes binding values and pattern defaults
and introduces aliases for ordinary bindings, raw lets and the new classified
arm. Its adapters preserve `BindInitializer { pair }`, each raw pattern prefix
and `Child(body_index + 2)` locators. I requested this refinement and reviewed
the final diff; no blocking source finding remains. There is no new emitter,
checker, owner representation or value-flow rule.

## Full gate and population reconciliation

The primary arbiter independently ran the broad gates, separately from the
implementing CC. I read its `artifacts/verification.md` and actual receipts
under `repair/arbiter/target`, including `accepted-check.log`, build/dist logs,
`current/changes.json`, observation tables, diagnostic and runtime matrices,
and the release-red receipt. The final-head `make check` ends with all checks
passing; the earlier baseline also passed. Build and dist include lib/htmx.
I did not duplicate the full gate.

The frozen 430 source / 975 extracted baseline retains 387/43 source and
944/31 documentation acceptance counts. `changes.json` is empty. The arbiter
reconciles all successful document outputs, all 144 observation identities and
exceptions. Diagnostic group order is normalized only after an unchanged
release repeat demonstrated the same nondeterminism; message, location,
suggestion and multiplicity remain checked. The new Book input is separately
identified. This establishes the repair delta, not the future S02 delta.

## Paired Book

The exact frozen chapter passed **2/2** tests through the actual `lykn test
--docs ... --fence lisp` wrapper in the independent built language workspace.
`replay-book.lykn` independently runs the CC's source fixtures: Shipped and
Collected print their exact documented parcel-code outputs, and the partial
control throws. All **nine** native checked/stripped/Public executions pass.
The fixtures were read against the committed lesson.

The one-file Book diff uses explicit consl import, sequential local names,
complete cases and a real exercise changing only the constructor. It clearly
retains the current fresh-subject coverage boundary. It does not teach S02.

I independently built HTML and EPUB using the existing real mdbook, mermaid
and EPUB tools. The first EPUB attempt hit restricted DNS for the pre-existing
Creative Commons badge; a real previously downloaded badge supplied by the
arbiter was placed in the renderer's asset cache. The real retry completed both
backends. The existing mermaid tool version warning is nonblocking. The EPUB
passes `unzip -tq`, and the resulting HTML and EPUB chapter contain the complete
code, both outputs, exercise and unchanged coverage caveat. This is rendered
content/archive inspection, not a new visual-design audit.

## Row walk and handoff

| Row | Disposition | Evidence |
| --- | --- | --- |
| QL-01 | done, reproduced | Independent release-red matrix plus S01 and durable CLI regression sensitivity; correct Public controls |
| QL-02 | done, reproduced | 23-case exact-tree matrix, owner/type/effect/scope controls, 26 unit tests, real integration regression and six byte comparisons |
| QL-03 | done, reconciled | Arbiter's independent final-head full gate, build/dist, complete frozen baseline, diagnostic controls and observer joins, reviewed here |
| QL-04 | done, reproduced | Frozen Book diff, exact chapter 2/2, nine reader executions, independent HTML/EPUB build and archive/content checks |
| QL-05 | done, reproduced | Independent clones/builds/diff review, retained red/green oracles, this record and CDC retrospective |

The focused QLTM stop can close locally once the arbiter lands this close set.
No other arc obligation is discharged. S02 still needs the approved lexical
value-proof contract, actual prospective diagnostic delta, effect boundaries,
paired teaching and independent acceptance. PT-04/07, PA-03/06 and imported
helper owners must keep runtime dispatch separate from generic/static proof.

## Replay and retention

Set Q to the absolute [artifacts directory](artifacts/README.md).
Set R to an independent scratch
root containing `source` at the chosen compiler pin, `fixtures`, and `target`.
Set L to its independently built CLI and D to real Deno 2.9.6. Keep existing
dependency caches under R via DENO_DIR and XDG_CACHE_HOME; do not replace HOME.

```sh
cd "$R/source"
cargo build --locked --offline -p lykn-cli --target-dir "$R/target/cargo"
"$L" build
"$L" compile "$Q/tooling/replay-repair.lykn" -o "$R/target/replay-repair.js"
"$D" run --cached-only --config "$R/source/project.json" \
  --allow-read="$R" --allow-write="$R/fixtures,$R/target" \
  --allow-run="$L,$D" "$R/target/replay-repair.js" "$R" "$L" "$D" after
```

Run the same source oracle against the baseline build with final argument
`before`. Expect a nonzero exit. Keep the before and after results distinct.
Reproduce the nine reader controls with the repaired CLI and the
[retained fixtures](artifacts/reader/fixtures/).

```sh
"$L" compile "$Q/tooling/public-book.lykn" -o "$R/target/public-book.js"
"$L" compile "$Q/tooling/replay-book.lykn" -o "$R/target/replay-book.js"
"$D" run --no-config --allow-write="$R/target" --allow-run="$L,$D" \
  "$R/target/replay-book.js" "$R" "$L" "$D" "$Q/reader"
```

The [local close](closing-report.md) records the verified pair and handoff.
The bulk generated outputs, caches and binaries are disposable.
