# Project11 / Arc01 / Slice02: exhaustiveness closing report

**CC:** Luna 6/high. **Coordinator:** Sol 6.1/high. **Independent replay:** Luna 6/high. **Status:** evidence is reproduced and corrected; planning ledger/retrospective and final acceptance remain with CDC/Operator. This report records no implementation change and grants no authority for a compiler fix.

## Scope and source identity

Bounded audit of exhaustiveness and usefulness across actual native, public JS, staged package, actual browser, and cold embedded/macro routes. Source: `/private/tmp/lykn-project11-exhaustiveness`, branch `codex/project11-exhaustiveness-audit`, commit `904b13a5a8564793f2c248461407a534db5e0a64`. Source tree is unchanged. The broader Project11 census of membership/nominality, imports/package ABI, prelude/API, and Slice03 synthesis remains explicitly deferred.

The frozen inputs are **two populations**:

- 23 route fixtures, `artifacts/cc/fixture-sha256.txt`, SHA-256 `5cdfb9537a4abf8b0bd12ef50e0eda183d8b3d5ba97be23bfe04a9cb9dc87dc8`.
- 4 cold macro fixtures, `artifacts/cc/cold-fixture-sha256.txt`, SHA-256 `612e72107f4f760b5d3d481ed0a0aa764c979b6fc059504159f20175decc1077`.

The 23 normal fixtures compare complete/missing closed-ADT cases at top level, function return, function statement, bind initializer, and call argument; include nested complete/missing, guard-only, guard fallback, unguarded duplicate, Boolean literals/wildcard, open number/string literals/wildcards, and structural-only/structural-wildcard controls. The position files share the local `Shape` type, constructors and missing `Empty` constructor; statement position logs while value contexts return strings. They are not identical bodies. The same exact fixture bytes were supplied to each applicable route, verified against the unchanged 23-entry manifest. Four separate cold controls are `macro-top-missing`, `macro-return-missing`, `macro-return-complete`, and `macro-value`.

## Source route and contract readback

Native `lykn check` is semantic: `main.rs:620–660` calls `compile::check_strict`, `compile.rs:104–116` routes to `prepare_source`, and `prepare_source` ends at `analysis::analyze` (`118–145`). Native compile also calls `prepare_source`. `analysis/mod.rs:200–205` checks each top-level form; `245–250` dispatches exhaustiveness only when that form itself is a `Match`. This explains the observed expression-position gap.

`match_check.rs:44–50` filters guarded patterns out of the exhaustiveness matrix, but `77–90` includes all prior rows in usefulness. `maranget.rs:62–67` and `188–203` route structural patterns through wildcard-like usefulness/default behavior. `maranget.rs:77–112` constructs constructor-level uncovered witnesses.

The direct JS API is `compile(expand(read(source)))` at `packages/lang/mod.js:23–24`. Browser compiler API is likewise JS at `packages/browser/compiler.js:14–16`. Neither wrapper invokes the native analyzer. Actual macro compilation materializes the embedded JS compiler, expands the source, then returns to native `prepare_source` and analysis. EX-05 therefore establishes ordering and route behavior, not a Deno exhaustiveness checker.

Guide ID04 frames exhaustiveness around type constructors; the Book states a broader exhaustive-match promise. The Boolean mismatch below requires a human contract/documentation decision. Structural-only fallthrough is recorded as a boundary without assuming that all open structural matches must be rejected.

## Results and denominators

| Route | Inputs / results | Executed behavior |
| --- | --- | --- |
| Native `lykn check` | 23: 17 accepted, 6 rejected | Rejects `top-missing` (`Empty`), `nested-missing` (`(Box _)`), `guard-only` (`(Filled _)`), and Boolean/number/string literal-only cases (generic `_`). |
| Native `lykn compile` | 23: same 17 accepted, 6 rejected | All 17 accepted generated outputs were run: 12 succeed; 5 throw `match: no matching pattern` (four expression-contained incomplete ADT cases and `structural-only`). The other 12 are complete, guard, duplicate, or wildcard controls. |
| Direct source public `lykn(source)` | 23/23 calls emit JS | 23 runtime executions: 15 succeed, 8 throw `match: no matching pattern` (top-missing, four expression-contained misses, nested-missing, guard-only, structural-only). |
| Actual staged public `lykn(source)` | 23/23 calls emit JS | 23 executions: 15 succeed, 8 fallback throws; outputs and behavior agree with direct public route. Staged import graph resolves to actual staged lang modules. |
| Staged browser compiler API under Deno | 23/23 calls emit JS | 23 executions: 15 succeed, 8 fallback throws. This is a compiler API module run under Deno, not an actual browser observation. |
| Production browser bundle in ChatGPT in-app browser | 23 observed: 15 succeed, 8 expected throws | Root's single actual in-app browser session observed all 23 and matched the declared outcomes. Authoritative receipt: [`artifacts/root/browser-receipt.md`](artifacts/root/browser-receipt.md). |
| Cold embedded/macro | Separate 4 controls | Top-level missing macro rejects natively; nested return-position missing macro compiles and throws; complete macro and value macro compile/run successfully. |

For the 17 native accepted outputs, 12 successful executions plus 5 fallback throws are the actual runtime denominator. Public, staged-public, staged-browser-API, and actual browser each have 23 executions, 15 successful and 8 throwing. The 23-entry manifest does not include the four cold macro fixtures.

## Severity-rated findings

Severity vocabulary: **High / Medium / Low**. These are proposed evidence ratings, not plan acceptance or implementation authorization.

1. **High — Native exhaustiveness is position-dependent.** Four expression-contained incomplete closed-ADT matches (function return, function statement, bind initializer, call argument) pass both native `check` and `compile`, then their actual generated output throws on `Empty`. The top-level paired incomplete case is rejected. Evidence route: `analysis/mod.rs:200–205, 245–250`; `compile.rs:118–145, 217`. Bubble-up: compiler analysis owner / Project03 for contract review and possible future work. This audit does not prescribe a code change.
2. **Medium — Public/staged/browser compiler APIs do not provide native exhaustiveness diagnostics.** Direct and staged public APIs plus the staged browser compiler API emit code for all 23, including the top-level incomplete case rejected by native check/compile. The 8 missing/failing sources throw at runtime. Source route: `packages/lang/mod.js:23–24`, `packages/browser/compiler.js:14–16`. This is distinct from the native traversal finding: it is a separate API/route boundary with a contract decision outstanding. Bubble-up: compiler/API owners to decide whether static validation belongs on these routes. No implementation direction is authorized.
3. **Medium — Guarded-row usefulness yields a false unreachable warning.** `guard-fallback` warns on the unguarded fallback even though a false guard reaches it at runtime (`fallback`). Coverage correctly excludes guarded rows (`match_check.rs:44–50`); usefulness constructs a full prior matrix including guarded rows (`77–90`). Bubble-up: usefulness analysis owner. Do not combine its cause with structural wildcard handling.
4. **Medium — Structural wildcard usefulness yields a separate false unreachable warning.** `structural-wildcard` warns that a wildcard is unreachable, but `{other: 7}` fails the `{key: value}` structural pattern and runtime reaches the wildcard (`other`). Cause is structural-pattern treatment as wildcard in `maranget.rs:62–67, 188–203`, not guarded-row inclusion. Bubble-up: match usefulness implementation owner.
5. **Medium — Boolean documentation/contract mismatch.** Native `check` and `compile` reject explicit `true` and `false` clauses with generic missing `_`; Boolean wildcard control passes. The Book's broad promise and Guide ID04's type-constructor scope differ. Bubble-up: Book/guide/compiler-contract owners for a human decision between documenting scope and a future feature. No implementation direction is selected.
6. **Low — Nested witness is coarse.** `nested-missing` is rejected, but the diagnostic is `(Box _)`, not the specific missing inner `Cold` constructor. This is lower impact because rejection still occurs. Bubble-up: diagnostic-quality owner if path-specific witnesses are part of the accepted contract.

**Boundary, no defect assigned:** native check/compile accept `structural-only`, whose output throws for an object that lacks the requested key. This is an observed open-domain behavior. It is not treated as a defect absent an explicit requirement to make open structural matches total. Number/string literal sets reject; wildcard controls pass. Guard-only rejection is sound because its guard may fail. The unguarded duplicate warning is correct (runtime selects the first arm).

## Embedded/macro route

The separate cold fixture hashes are recorded above. In the cold isolated XDG home, the actual CLI materialized embedded compiler payload SHA-256 `9234252d1f9731bed80675b364ea5244b3b97c594747e78b9fd07cc9332d6f22`, byte-identical to pinned `crates/lykn-lang/embedded/packages/lang/compiler.js`. `macro-top-missing` compiles to an expansion with top-level incomplete match and native compile exits 1 with `non-exhaustive match: missing 'Empty'`. `macro-return-missing` compiles (unused `Shape` warning) and Deno runtime throws. `macro-return-complete` prints `empty`; `macro-value` prints `42`. Independent replay confirms the four controls. Expansion is followed by native analysis; no separate Deno static exhaustiveness implementation is claimed.

## Build, stage, browser and limitations

Actual `lykn build --browser` and `lykn dist` succeeded using the pinned real CLI and existing Deno 2.9.6/cache. First browser build attempt failed because `deno` was not on PATH; retry with existing Deno directory on PATH succeeded. esbuild printed observed `astring` export-condition warnings (`browser` after `import`/`require`) and a registry Download line despite copied cache. Initial default-sandbox loopback server listen failed with Deno `PermissionDenied`; Operator-authorized local escalation started the actual server. Default-sandbox curl preflight also failed; escalated curl confirmed the server. These are substrate setup failures, not compiler findings.

Production IIFE and dev bundle were generated by the actual recipe, relocated byte-identically under ignored target, hashes respectively `241a0adc2cdef59f9ec041a245a92baecc8ac615f27290d403ab6743ed47cc6e` and `842259627340525cfe134c0906b4582ed325fd81834b5c158878ebeab224d5ad`. Staged `lang/mod.js` hash `239665dc7b3a47f6e9afa3da2c6d610cf71dd1f5ad0f72a3518d9f0a1ad62a96`; staged browser compiler hash `cf1ec50f994484054840f36b7c10ad3e391aabc25a1c6fdd032158978e5baaf3`. Root independently rehashed the served production bundle and driver in the authoritative browser receipt. The duplicate `artifacts/cc/browser-receipt-root.md` is retained as copied historical provenance and does not represent a second browser observation.

No full `make check` was run: no source change was requested and this is a bounded evidence audit. No fuzzing, cross-browser matrix, CSP, deployed-package or remote behavior is claimed. No generated output was added to planning except copied text excerpts/hashes; generated JS remains under ignored target.

## Process deviation

**Noncompliance, not waived:** CC executed `python3 - <<'PY'` immediately followed by the closing `PY` line, with no body. It exited 0 with empty stdout/stderr and created no output. This violates the binding no-Python rule. No additional Python execution occurred. The empty command is not evidence and does not make the process compliant. The independent reviewer used no Python. This deviation is preserved in [`artifacts/cc/intake-and-deviations.md`](artifacts/cc/intake-and-deviations.md) and the original attested return.

## Six-row ledger evidence walk

This walk supports CDC's ledger update; it does not itself alter ledger status. Independent reviewer dispositions are in [`artifacts/reviewer/independent-replay.md`](artifacts/reviewer/independent-replay.md).

| Ledger row | Evidence and current disposition | Durable anchors |
| --- | --- | --- |
| EX-01 | Pinned source/tool identity, source call-path map, 23 normal hashes plus separate 4 cold hashes, bounded scope: evidence complete; independently verified. | `artifacts/cc/proposed-close.md`, `artifacts/cc/cold-fixture-sha256.txt`, reviewer independent replay. |
| EX-02 | Native check/compile over 23; paired positions and controls; 17 outputs executed (12 success, 5 fallback throws); complete/missing behavior independently reproduced. | `artifacts/cc/fixtures/`, `artifacts/cc/generated-fallback-excerpts.md`, root `focused-checks.md`, reviewer replay. |
| EX-03 | Direct 23, staged public 23, staged browser API 23, and actual browser 23 with 15/8 runtime outcomes; stage/build/import provenance captured. | `artifacts/cc/drivers/`, `artifacts/root/browser-receipt.md`, reviewer replay, root logs. |
| EX-04 | Guarded-only/fallback, real duplicate, nested, Boolean/open scalar and structural controls distinguish coverage, usefulness and contract boundaries. | Frozen fixtures, native warnings/runtime in reviewer replay, source route references in this report. |
| EX-05 | Cold isolated macro route: actual embedded compiler materialized, four inputs have separate exact hashes, macro expansion followed by native analysis; independent replay agrees. | `artifacts/cc/cold-fixture-sha256.txt`, four macro fixtures, reviewer cold section. |
| EX-06 | Independent reproduction and evidence/finding preservation complete; coordinator planning ledger and retrospective remain CDC-owned. Python process deviation remains disclosed. | This report, original CC report and correction record, reviewer report, root browser receipt. |

## Artifact inventory and ownership

- Original issued `cc-prompt.md`, iteration prompt and plans/ledger remain intact. Original `artifacts/cc/proposed-close.md` is retained unmodified as the initial CC attested return; corrections are in `artifacts/cc/correction-iteration01.md` and this canonical report.
- CC durable source inputs: `artifacts/cc/fixtures/*.lykn` (23 normal and 4 macro inputs), `artifacts/cc/fixture-sha256.txt`, `artifacts/cc/cold-fixture-sha256.txt`; Lykn drivers/page/server: `artifacts/cc/drivers/`.
- CC evidence text: `artifacts/cc/generated-fallback-excerpts.md`, `artifacts/cc/intake-and-deviations.md`, original `artifacts/cc/browser-receipt-root.md` (copied root provenance only).
- Root evidence: `artifacts/root/browser-receipt.md` is authoritative actual browser observation; `focused-checks.md`, `match-check.log`, `native-semantic-preparation.log` retain root checks.
- Reviewer evidence: `artifacts/reviewer/independent-replay.md` plus reviewer Lykn driver sources in `artifacts/reviewer/drivers/`.
- Generated JS, browser bundles, Deno caches, compiled drivers, and run outputs stay ignored in `/private/tmp/lykn-project11-exhaustiveness/target/`; they are not planning deliverables.

## Correction history and approval boundary

The initial attested report incorrectly said the four cold fixtures belonged to the 23-entry manifest, overstated identity of positional fixture bodies, omitted a standalone public-route static coverage finding, and merged two false-usefulness causes. The original remains intact. The correction record names each repair and hashes. This `closing-report.md` supersedes the initial report for accuracy and is the canonical CC close. CDC owns plan/ledger/retrospective edits and any commit. Independent reviewer must check this final diff before local scoped commit; Operator review remains the gate before compiler fixes or Slice03.

## CDC local closing disposition and bubble-up to the arc

2026-12-14, Sol 6.1/high coordinating context. The preserved initial assignment
and records-only iteration01 have returned. The separate reviewer reproduced
the actual compiler evidence. Final independent disposition of this
close/plan/ledger diff is recorded in `cdc-verification.md` before commit.
The six-row ledger closes the focused evidence
increment. Operator review of results and of the disclosed policy deviation
remains pending; this closes neither the identified defects nor full process
compliance. This is a local planning result with unchanged source at
`904b13a5a8564793f2c248461407a534db5e0a64`, not an integrated or released change.
The local closing commit is the commit containing this record; its identity is
reported in the task handoff rather than guessed inside its own contents.

1. **Assigned capability delivered.** Against the amended Arc01 breakdown,
   Slice02 supplies the focused release-pinned exhaustiveness matrix: 23 native
   check and 23 compile calls, all 17 accepted native outputs run; each public,
   staged-public and staged-browser API has 23 compile/runtime cells; root
   independently observed 23 actual-browser outcomes; four cold macro controls
   establish expansion before native analysis. The record makes the static
   guarantee's route and position boundaries reviewable before fixes.
2. **What changed the arc's understanding.** The native traversal boundary,
   public route gap, distinct false-usefulness causes and Boolean documentation
   mismatch are explicit findings. Structural-only fallthrough is retained as
   an open-domain contract boundary. Arc plan v1.2 records these results and
   preserves existing Project03 engineering ownership; no new semantics or
   handoff acceptance is inferred. The original broader census still needs a
   separately commissioned increment before full arc closure.
3. **Silent-drop diff.** All six current ledger rows and all selected compiler
   roles are accounted for. The 23 normal inputs and four separate macro
   sources are durable and unchanged; coordinator `diff -qr` found only the
   four expected macro extras in the durable fixture directory, and all four
   explicit cold-source `cmp` checks passed. Membership, nominality, import
   metadata, declarations/package ABI, broader library/prelude decisions and
   Slice03 were outside this narrowed authorization and remain open. The
   initial Slice01 comparison has not been independently accepted wholesale.
   Full `make check`, a browser-engine/CSP matrix, publication and deployment
   were not run or claimed. Root's 14/14 and 5/5 focused suites are separately
   attributed corroboration.

See [CDC retrospective](cdc-retrospective.md) for the coordination errors,
record repairs and follow-through. The loopback service was stopped after the
final browser receipt; generated evidence remains under ignored `target/`.
Source/tests/guides/Book remain unchanged. No fix, next slice, merge, push or
release is authorized by this local close.

Final planning validation: the unstaged tracked diff check was clean; after all
new files were staged, `git diff --cached --check -- project11-adt-research`
exited 2 solely for terminal blank lines in the two verbatim root test logs.
The independent reviewer confirmed both findings and byte-preserving retention;
see `artifacts/root/focused-checks.md`. No check flag was weakened, and this
nonzero result is not reported as a pass. The compiler source tree remains
clean and pinned; full implementation validation was not claimed.
