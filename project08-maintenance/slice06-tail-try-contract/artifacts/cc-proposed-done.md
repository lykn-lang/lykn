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
