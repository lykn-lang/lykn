# CC proposed-done — tail-position try

CC `/root/cdc_tail_try/tail_try_sol_cc`, requested Sol6.1/high, 2026-12-14.
This is author attestation for independent CDC acceptance, not slice closure.
Current assignment: iteration02 plus preserved original prompt. Source corrections
remain0/5; all repairs below occurred inside the initial candidate/self-check.

## Source and implementation

Assigned source worktree: Codex `worktrees/tail-try-contract/lang`, branch
`codex/tail-try-contract`, baseline e4d431b7612c785ee624df5e69434d41926de7db.
Local source commits, no integration/push/publication:

- `4b73ed90226be81a0aaef40c9c08703f7090247f`: native/public tail-try,
  bounded checked exits, embedded payload, Lykn regressions and guides/skill.
- `801524449018ee37297a84f78412ff5a372a5185`: isolate deferred prefix/body
  capabilities by occurrence; strengthen typed/discard/body-local raw replay and
  independent filtered-test parent setup.

Both explicit-path --only commits have contiguous Codex and Billo AI trailers.
Current observed source status clean. Only16 issue-owned source paths changed;
second commit touches3 of those16. No planning source or other contributors' edits.

At those commits, native `emitter/forms.rs` `emit_direct_tail`/try adapter and
`emit_direct_if_let` target Return only. `has_tail_try`, `tail_normal` and
`tail_sequence_normal` keep selection/reachability bounded; ordinary cond/if-let/
when-let paths retain old emission. `emit_tail_try_function_body` and
`capture_checked_exits` keep declarations/hoisting/TDZ in their original parent,
observe executable regions with current-function returns, preserve anonymous
value naming, and save BOTH pending and value per source finalizer. Only normal
cleanup restores the pair; native abrupt control supplies actual precedence.
`emit_fn_expr`, single and multi func preserve genuine function/class boundaries.
`semantic_roles::function_body_use` admits try at semantic function result tails.

Public `classifier.js::mayHaveTailTry` inspects syntax/macro availability without
executing macros; Fn, shorthand, single and multi Func create private deferred
body specs on sanctioned kernel roots. `expander-core.js` consumes the specs in
existing function/block sequence seams, expands body occurrences once in lexical
order and chooses settled tail-try handling or ordinary checked macro fallback
from that plan. `expandTryResult` preserves catch-pattern/default/discard walking;
`captureExit` implements the same saved-pair observers. Deferred input specs are
reusable, while fresh outputs carry none. `cloneDeferredOccurrenceSyntax` copies
known compiler capabilities on deferred prefixes/bodies so finalization cannot
mutate cached macro input; existing private-atom finalization still runs.
Public expand→JSON→compile executes the resulting ordinary kernel independently.

Canonical classifier/expander/new private module match tracked embedded copies.
Actual package builds, cold-cache native macro execution, browser expander runtime,
browser bundle build and crate package-list membership are tested. No new public
root API, AST phase migration, dependency, general expression try, cache redesign
or generator feature was introduced.

## Per-TT disposition

| Row | Proposed disposition | Evidence / remaining owner |
| --- | --- | --- |
| TT-01 | Previously resolved by Operator | Preserved slice semantic decision; no new CC policy claim |
| TT-02 | proposed-done | Runtime/control matrix below, native/public/JSON executions and existing corpus; CDC independently reproduces settled-finalizer/type/post/scope targets |
| TT-03 | proposed-done pending CDC review | Source/docs/skill/embedded delivery, focused4/4, final committed full gate04 pass, committed citations, actual browser/package evidence; CDC owns independent acceptance and guide/book/P03 routing |

## Runtime matrix and oracles

Tracked homes: `test/fixtures/tail-try-contract/runtime.lykn`, `macros.lykn` and
`test/forms/tail-try_test.lykn`. Runtime fixture assertions execute independently
in native output, actual public lykn output, and JSON-cloned public expanded
kernel output. Output equality supplements those assertions, not replaces them.
Ignored focused/extra fixtures and generated files remain under task `target/`.

| Contract discriminator | Actual observation |
| --- | --- |
| exact try-tail39 / explicit-return control | Own before: undefined/42 on both native/public, Deno2.9.6; candidate42/42 |
| selected catch, branch effects, normal finally99 | selected42, trace try→catch→cleanup→check42; ordinary finally value ignored |
| cleanup return2 over return1 or source throw | return/check2 only |
| operand throws sentinel | same original object caught; operand effect once; selected42 |
| uncaught body/finalizer throw | sentinel identity preserved, no post normal-exit effect |
| outer1; cleanup attempt2 cancelled by caught inner-finally throw | restore/check/return1 |
| inner return cancelled, enclosing catch normal | selected3/check3, no stale2 |
| cleanup break/continue cancelling return | exact source label/loop reached, next4/2; cancelled string never type checked |
| return type/post success/failure | cleanup first, type before post, once only; existing callee-blame post error |
| body locals, shadowing, early prefix TDZ | original7 captured; shadowed7 not outer100/cleanup99; original ReferenceError retained |
| function hoisting / nested fn-class boundaries | helper-before-declaration8; independent nested results3+6=9 |
| early prefix statement/bind initializer return | settled5/6 checks; early bad string type failure bypasses post |
| NoValue / explicit undefined / all-abrupt prefix/finalizer | static statement-only diagnostics incl stripped native; explicit undefined is a checked value; unreachable suffix after return1 admitted; empty branch overridden by cleanup42 admitted |
| fn/lambda/multi and if/do/let/cond/if-let/when-let tails | native/public selected values agree; no synthetic callable owns return |
| macros / order / ordinary macro fallback | source-order first41/second42, one expansion each; bound macro-name7; genuine macro fn6; ordinary43 fails post expecting42 |
| marked root clone and replay | SAME cached typed+discard root twice in distinct scopes; SAME raw AST expanded/compiled again; calls2 then4, equal output and42/42 runtime; private source prefix capabilities retained |
| async raw Promise / source await | raw source Promise passes :promise before adoption; explicit await passes number42 |
| actual awaited post / untaken await | local42 observed; cleanup before predicate; synchronous untaken branch finalizer before caller observation; no new transport await |
| :void/:any/stripped checks / ordinary statements | void resultundefined; any explicitundefined; static typed NoValue retained under strip; ordinary statement try leaves later42 |
| generators and ordinary checked functions | genfunc yields1 then done; required existing full corpus passes |

Supplementary ignored `extra-controls.lykn` independently covers shadowing,
returned-object mutation in cleanup, early prefix type failure and exact selected
catch effect trace. All authored test/helper/evidence/JSON/command logic is Lykn;
native shell/CLI only directly invoked tools and performed simple lifecycle.

## Checks and retained failures

- `cargo fmt --all`, task debug builds: success; focused actual native/public/
  JSON controls and cold-cache macro controls: success as recorded in execution.
- `make fresh-artifacts`: release binary and all5 package builds passed; repeated
  only after changed native/embedded inputs. Final focused suite4 passed0 failed.
- Isolated filtered tests: parent task output directory was absent before EACH
  test; old evidence renamed safely and restored. `bin/lykn test ... -- --filter
  'static NoValue'` and `'private deferred root'`: each1 passed0 failed3 filtered.
  Initial `--filter` without delimiter was rejected; no test was selected then.
- `make check`01: failed ordinary-cond regression, repaired implementation;
  `make check`02 and03: passed, public/Lykn1736 tests80 steps and docs486,
  all Rust groups0 failed. Native library suite1309 and CLI suite266 included.
- Final committed `make check`04: exit0 on80152444; Rust2106 tests across55
  result groups, public/Lykn1736 tests80 steps, docs486, all0 failed. Source lint
 236 files clean. Totals computed by retained Lykn-only summarize.lykn.
  No duplicate stand-alone docs run.
- Committed `make check-cited-paths`: pass64 documents/601 historical citations
  on both commits. `git diff --check`: pass; source lint236 files clean in full gate.
- `cargo package -p lykn-lang --list`: exit0, empty stderr; includes
  `embedded/packages/lang/deferred-function-body.js` with both changed modules.
- `bin/lykn build --browser`: exit0, final log browser-build-final.log.
  Two upstream astring export-condition warnings retained; no suppression added.
  Actual browser expand/compile output runs42 in focused test. Bundles use the
  repository tool's standard ignored dist output and are retained under target
  at handoff. This is build+compiler-facade runtime proof, not a live GUI witness.

Raw logs are in task `target/tail-try-contract/`: make-check01..04.log,
fresh-artifacts*.log, browser-build*.log, cargo-package-list*.log/.stderr,
regression/ runtime artifacts, isolated outputs in sibling target directories,
plus small controls/drivers. [Execution/intake](cc-execution.md) preserves source
coverage, contract readback, failed fixtures, exclusions and dated DD-50.6 amendment.
No snapshot/normalizer was auto-accepted or added. Generated representative
native/public/finalizer/async/replay structures were manually inspected.

Limitations remain explicit: general expression try is excluded; existing public
non-tail bind try produces invalid statement-only JS (not newly repaired here).
Same-version warm embedded caches use existing version/config/lock readiness;
owned cold caches establish current payload behavior without deleting global
caches or claiming a cache redesign. Compiler unused-binding hints from fixture
compilation and two upstream browser warnings are retained, not hidden failures.

No claim of independent acceptance, integration or release. CDC owns final
source/runtime/full review, row reconciliation and guide/book/P03 handoff. The
dated DD-50.6 amendment is in execution for CDC routing; historic prompts remain.

## Final handoff receipt

Final source HEAD801524449018ee37297a84f78412ff5a372a5185, status clean;
no build/test process remains in flight. Full gate04 and final committed citation
gate both exit0. Cold materialized final-cache04 payload classifier.js,
expander-core.js and deferred-function-body.js each compare byte-for-byte equal
to canonical source (cmp exit0); native evaluator spawn uses that materialized
payload. Browser outputs retained in target/tail-try-contract/browser-delivery/.
Final cargo package-list stderr empty; new embedded module is present.

Typed cached-root replay's original mismatch/ReferenceError is preserved in the
execution/tool history; reuse-typed-first/second filenames were subsequently
regenerated with corrected outputs, so those current files are AFTER proof,
not frozen failure bytes. Both now independently execute42/42 and compare equal.
Rejected filter invocations and subsequent1/1 selected test successes remain
separate observations. All source/build mutation ownership is handed to CDC for
independent verification; CC will not mutate source after this receipt without
a new directive.

## Current correction01/5 — CDC-01, 2026-12-14

This section supersedes the earlier candidate pin for the current return;
earlier80152444 evidence and all initial failure/green receipts above remain
unchanged. Governing assignment is [iteration04](../cc-prompt-iteration04.md).
CDC independently reproduced earlier focused/full green evidence, then found
new Return-tail lowering panics on BOTH checked and unchecked `(try 1 (catch))`.
Its reviewer record is not edited or re-signed by CC.

Repair source commit `ef8598bc6a8268d12beabdad6cb1359595aee1b6` follows80152444,
branch `codex/tail-try-contract`. Exact two-path --only change:

- `crates/lykn-lang/src/emitter/forms.rs`: required catch-binding shape guard
  before new parts[2..], source-span fatal via existing codegen mechanism,
  inert lowering under recorded failure; first-fatal policy retained.
- `test/forms/tail-try_test.lykn`: actual native CLI malformed checked/unchecked
  status, no panic, absent and retained output artifacts; typed valid-binder
  empty-body NoValue and untyped selected1/undefined controls.

No public/compiler-payload/docs/dependency/parser or legacy codegen change.
Mandatory contiguous Codex and Billo AI trailers present. This is formal source
correction01/5, with all prior initial self-check history preserved.

Own red-before: each actual native malformed probe exits101; targeted test
0 passed1 failed4 filtered, expected1 versus actual101. Own green-after direct
probes each exit1: unchecked diagnostic source1:30 `catch requires a binding`,
checked retains its earlier source1:1 statement-only return diagnostic. The
regression proves no .js/.d.ts creation, existing .js retained after retry, no
.d.ts creation after retry, no panic/range trace, and accepted empty catch bodies.
Focused new1/1 (4 filtered), whole tail-try5/5, changed-test source lint clean;
make fresh-artifacts and diff whitespace check passed. Full committed make check
is pending at preparation of this current section; final receipt follows.

Raw current evidence: task `target/tail-try-contract/correction01-before.log`
and `target/tail-try-contract/correction01/` with checked/unchecked source,
separate before/after stdout/stderr, focused-new.log, focused-all.log,
fresh-artifacts.log and make-check.log. Unique `malformed-catch-*` target
subdirectories retain the regression's output artifact observations. All authored
logic remains Lykn; no Python or new helper. The historical top-level empty-catch
panic remains a separately disclosed legacy residual, not part of CDC-01 repair.

TT-01 remains Operator-resolved. TT-02/TT-03 are proposed-done subject to final
repair gates and CDC independent acceptance; prior reproduced80152444 evidence
is not silently applied to the repaired revision. No integration/push/remoteCI/
publication/GitHub change authorized or taken.

### Final correction01 receipt — proposed-done for CDC review

The pending gate mentioned above completed on
`ef8598bc6a8268d12beabdad6cb1359595aee1b6`: full `make check` exit0,
Rust **2,106** tests across55 groups, JS/Lykn **1,737** tests/80 steps,
docs **486**, all0 failed; source lint236 files clean. Committed citation gate
exit0,64 documents/601 historical citations. Whole focused5 passed0 failed;
new malformed-catch test1 passed0 failed4 filtered. Existing fixture/compiler
unused-binding hints are retained; no new full-gate failure or warning was
suppressed. No duplicate standalone docs suite was run.

Final source status clean; no command/process remains in flight. Exact two-path
scope and trailers verified. Source/index/build ownership returned to CDC for
independent acceptance. TT-02/TT-03 remain pending CDC; this section does not
upgrade the author's evidence or supersede the reviewer's verdict. No source
mutation by CC after this handoff without a new directive.

## Current correction02/5 — logical result tails, 2026-12-14

This current return supersedes the correction01 source pin for pending acceptance
while preserving every earlier matrix and receipt above. Governing assignment:
[iteration05](../cc-prompt-iteration05.md). CDC independently accepted the prior
repair, then found native logical-LAST try emitted invalid expression syntax.
Formal source-correction count is now **02/5**, not reset by the earlier green
gates. This section is author-attested proposed-done, pending CDC verification.

Final candidate `c251364f653a5336eaa79a1735fba5e92e4ba8d3` follows implementation
`43fd058815a0ae5a4464f2e43b9c756080ff605f` and baseline ef8598bc. Both local
explicit-path commits have contiguous mandatory trailers. Union of exactly
eight source paths:

- `crates/lykn-lang/src/emitter/forms.rs`
- `packages/lang/classifier.js`
- `packages/lang/expander-core.js`
- `crates/lykn-lang/embedded/packages/lang/classifier.js`
- `crates/lykn-lang/embedded/packages/lang/expander-core.js`
- `test/fixtures/tail-try-contract/runtime.lykn`
- `test/fixtures/tail-try-contract/macros.lykn`
- `test/forms/tail-try_test.lykn`

Existing native/public logical adapters now give only the LAST operand the
outer Return role. Earlier operands retain value-tested Assign behavior.
Admission and reachable NoValue summaries agree, including literal short circuit,
nullish versus falsy values, abrupt prefixes, terminal return and already
whitelisted kernel result wrappers. One compact existing Return-dispatch census
is recorded in [execution](cc-execution.md#correction02-finite-existing-return-dispatchadmission-census),
with finite discriminators; no new transport function or general expression try.
The test-only second commit closes CDC's requested selected match discriminator
and records an actual browser logical-tail execution without a product edit.

The preserved full original matrix still applies through the final whole suite;
this correction adds native/public/JSON checked and untyped logical controls:
0/7 and false short circuit, null/undefined versus 0, ordered effects and settled
checks, missing last-value diagnostics versus explicit undefined, abrupt prefixes,
finalizer replacement, macro occurrences once including an untaken source tail,
terminal return/kernel wrappers and selected match 42/43 with cleanup-before-post
trace. Earlier operand/Assign/call argument try remains excluded at its existing
invalid-expression/runtime SyntaxError boundary. No old expectation, snapshot,
normalizer, async/replay/catch/generator oracle or scope boundary was weakened.

Final author gates on c251364f:

| Check | Actual result |
| --- | --- |
| Full `make check` | exit 0; Rust 2,106 / 55 groups; JS/Lykn 1,738 / 80 steps; docs 486; all 0 failed; lint 236 clean |
| Whole focused tail suite | 6 passed, 0 failed; changed Lykn source lint 3 clean |
| Committed cited paths | exit 0; 64 documents, 601 historical citations |
| Exact saved logical source | native/public/JSON each Deno exit 0, output 42 |
| Actual browser delivery | build exit 0; logical browser-expander execution 42; two retained upstream astring warnings |
| Crate input list | exit 0, stderr empty; embedded classifier/expander/deferred module present |
| New owned cold materialization | classifier/expander/deferred module each canonical-to-materialized cmp exit 0; actual cold native macro fixture green |
| Final source | clean; both commits' required trailers verified; no process in flight |

The successful initial committed full run is retained separately from the final
run after the requested match test addition. Separate final delivery commands
establish individual exit codes after the initial combined display call.
Detailed raw inventory and limitations are in the final correction02 execution
receipt; evidence is under task `target/tail-try-contract/correction02/` plus its
owned cold caches and retained unique regression directories. Browser outputs
are preserved in correction02/browser-delivery/. No duplicate docs suite ran.

TT-01 remains Operator-resolved. TT-02/TT-03 are proposed-done pending independent
CDC acceptance, final row reconciliation and existing programme routing.
Legacy top-level malformed catch and same-version unknown warm-cache readiness
remain separately qualified. Source/index/build ownership is returned to CDC;
CC remains source-read-only. No planning commit, integration, dependency change,
external communication, remote CI or publication is performed or claimed.

## Current integration06 task candidate — 2026-12-14

Current source `bf50843463aa7cf049d546be2ffde284f8ce8c1e` is proposed for CDC's
independent composition review under [iteration06](../cc-prompt-iteration06.md).
TT-01–03 retain their accepted c251364f local provenance. TT-04/05 track the newly
authorized release/CI/publication endpoint; these task-only receipts do not close
those rows. Formal correction history remains **02/5**.

Rebased all five accepted commits onto actual verified release
`14ead3cda3248eda28a55c5006c225785b9f99c3`; original recovery ref preserved.
Only two import conflicts occurred, canonical/embedded expander-core.js. Retained
both compileLetPattern and stageOrdinaryFormals, and both final staging call
sites. Exact old→new five-commit lineage and range-diff disposition are in
[execution](cc-execution.md#integration06-rebase-composition-and-lint-failure-history).
No foreign 308a candidate, release mutation or remote action.

Composition commit `c98039593b0a79150b7ca9344d06abdb67a453de` changes exactly:

- `crates/lykn-lang/src/emitter/forms.rs`
- `packages/lang/expander-core.js`
- `packages/lang/surface-helpers.js`
- `crates/lykn-lang/embedded/packages/lang/expander-core.js`
- `crates/lykn-lang/embedded/packages/lang/surface-helpers.js`
- `test/fixtures/tail-try-contract/runtime.lykn`
- `test/forms/tail-try_test.lykn`

Native assembled tail-try functions now reach the same existing final ordinary
staging hook, preserving mode, parameter-check count, body start and eligibility.
Public deferred occurrence copying preserves the existing private alias/guard
selector coupling using occurrence-local descriptor remapping. Whole/fragment
staging remains at its existing seam. fn/multi-clause, iterator/generator,
declaration-position and async callable boundaries remain as before; no new
transport/phase or general expression try.

New composition oracles distinguish selected typed parent from same-spelled outer
alias, wrong-parent failure before body/finalizer/post effects, getter/default
order, ordinary func/fn parameter-versus-body-var copy, async var/function hoists,
live default closures across await and awaited post after cleanup. Shared runtime
executes native/public/JSON/browser. Marked cached-root replay retains guards,
body-local post, host/discard capabilities, twice-per-input occurrence counts,
same raw-input replay and JSON output. Original complete matrix above remains;
no oracle, snapshot, normalizer, microtask or excluded-position control weakened.

First pure-rebase native/public compiles exit 0 but executions exit 1 on the
selected-parent discriminator; before bytes/errors retained. Initial c980 full
gate exits 2 at three NEW intentional-shadow lint findings. Earlier lint0
progress attribution came from a combined shell's last status and is explicitly
retracted. Follow-up `bf50843463aa7cf049d546be2ffde284f8ce8c1e` changes only the
runtime fixture to the release formal corpus's established body-var macro.
Raw c980 versus macro fixture emits byte-identical ENTIRE native programs and
ENTIRE public programs under the same repaired compiler; declarations/positions
and all assertions are preserved. Standalone final lint exits 0, then whole
focused 7/7. No rule/scanner exclusion or warning suppression. A later full
attempt exits 2 because CC had not precreated the optional evidence root; its
14 setup failures are retained separately. Created the owned directory only,
then the final full gate passed on unchanged bf508434 source.

| Final author gate on bf508434 | Actual result |
| --- | --- |
| Full make check | exit 0; Rust 2,129 / 58 groups; JS/Lykn 1,748 / 89 steps; docs 486; all 0 failed; lint 239 clean |
| Focused composition/regressions | tail 7/7; existing public/browser formal 9 tests / 9 steps; native formal file 10/10 |
| Committed citations | exit 0; 64 documents / 601 historical citations |
| Bundle budget | exit 0; 72,197 gzip bytes < 81,920; fixed historical baseline 27,630 |
| Browser/package delivery | each exit 0; actual bundles retained; package stderr empty and affected modules listed; two upstream browser warnings |
| Standard cold M6 | 14-test harness green; 20 comparison receipts equal; five materialized populations green |
| Actual owned materialized bytes | all five affected modules each canonical-to-materialized and canonical-to-mirror cmp exit 0 |
| Source/ownership | clean; all processes finished; CDC owns source/index/build after handoff |

[Final execution receipt](cc-execution.md#final-integration06-task-candidate-and-ownership-handoff)
has exact raw inventory under task target/tail-try-contract/integration06/,
all failures with applicability, standard m6/ receipts and owned caches. Earlier
implementation/correction history remains unchanged. Unknown same-version global
warm-cache readiness and legacy top-level malformed catch remain qualified.
No source edit followed the final gates. No release/remote/planning commit or
GitHub action by CC. CDC owns independent task review, release fast-forward,
integrated gates and exact-SHA CI/issue/planning publication under the current
Operator authority; CC remains source-read-only.

## Current integration07 refreshed candidate — 2026-12-14

Final source **8f04d5276434de6ac61282ad630032b995be5243** is based on actual
published release308a161ee6da19bbed00327af93c7df581c63aff under
[iteration07](../cc-prompt-iteration07.md). Prior bf508 gate evidence remains
historical. CDC's pre-FF check detected the real advancement and rebased all
seven task commits cleanly; no stale integration/push. Both recovery refs survive.
[Exact updated lineage](cc-execution.md#integration07-refreshed-lineage-and-bounded-test-only-composition)
is seven patch-equivalent commits ending cd353162, then the one-path new commit.
Formal source correction history stays **02/5**.

This refresh is **test-only**: explicit --only commit8f04d527, mandatory contiguous
trailers, sole path `test/fixtures/tail-try-contract/runtime.lykn`, 27 added lines.
No compiler, embedded-mirror, dependency, diagnostic, scanner or oracle change.
One async typed-selector/default closure discriminator places whole object body
var and destructured C-style var header inside terminal try. It proves original
parameter7 versus body19, final shared index2 and both callbacks2 across await,
returned42 and exact cleanup-before-post effects. Existing native/public/JSON/
browser runtime routes and all seven tests remain. New target owns its complete
pattern/NoIn/rejected-position rules; no additional foreign work or broad probe.

| Final author gate on8f04d527 | Actual result |
| --- | --- |
| Full make check | exit0; Rust2,132 / 58 groups; JS/Lykn1,748 / 89 steps; docs486; all0 failed; lint239 clean |
| Standalone focused/formal/lint | tail7/7; native12/12; public/browser9 tests / 9 steps; fixture1 clean, each command exit0 |
| Bundle/citations | each exit0; 72,755 gzip < 81,920; fixed baseline27,630; citations64 / 601 |
| Actual browser/package | each exit0; actual bundles retained; two upstream warnings; package stderr empty, affected modules listed |
| Standard cold M6 | 14-test harness green; all20 comparisons equal; five materialized populations green |
| Actual retained payload | all5 affected modules each materialized cmp0 and tracked-mirror cmp0 |
| Current spelling equivalence | immutable c980 raw vs immutable bf508 macro: entire native cmp0, entire public equality0 under current308a compiler |
| Source/ownership | clean, no process, no source edit after gates; ownership handed to CDC |

The exact spelling proof reuses the original Lykn driver with only NEW owned
input/output paths changed; the live27-line expanded population was not compared
against the older fixture. All previous inputs/failures stay preserved, including
the retracted combined-status lint0 and two integration06 failed full attempts.
No new failed gate this round or correction-count reset.

[Final refreshed receipt](cc-execution.md#final-integration07-refreshed-task-handoff)
records complete raw inventory under task target/tail-try-contract/integration07/,
new focused/final caches, standard m6/ and browser-delivery/. Earlier full matrix
and limitations remain above. TT-01–03 retain their accepted local provenance;
TT-04/05 remain with CDC's independent current-target verification, release
integration/gates and later exact-SHA CI/issue/planning actions. CC source/index/
build ownership is returned and CC stays source-read-only. No CC release ref,
remote, GitHub, planning commit or reviewer-record mutation occurred.
