# CC execution and intake record

## Context01 retirement — CDC record, 2026-12-14

CDC `/root/cdc_tail_try` records the actual incomplete return of initial CC
`/root/cdc_tail_try/tail_try_cc`, requested OpenAI gpt-6-luna/high. It finalized
three times without a concrete architecture/tool/permission blocker, despite
two explicit continuations requiring sustained execution. It did not complete
required-reading recovery or write its intake/readback, and made no product
source edits or commits. This is an execution failure, not proposed-done,
semantic rejection or an implementation refinement. Correction count stays0/5.

Doer-reported observations from the retained contributor messages:

- Task `cargo build --bin lykn` succeeded; task debug compiler used.
- Exact implicit witness eventually ran and printed undefined; explicit-return
  control eventually printed42.
- Earlier fixture used undefined host `print`, producing ReferenceError/exit1.
- An explicit-return fixture attempt had an unterminated list/exit1 before
  correction. These fixture/tooling failures remain distinct from source bugs.
- Public baseline, full required intake, product implementation, matrix and
  gates were not completed. No raw on-disk stdout/stderr receipt was produced;
  these runtime results remain contributor-attested tool-transcript history,
  not independent reproduced proof.

Exact termination wording relevant to the incomplete work (no reason for
stopping or observed platform limit was supplied in any return):

1. “I did not complete the required intake, write the intake receipt, or
   implement and validate the change. No files were changed. TT-02/TT-03 remain
   open; this is not proposed-done evidence.”
2. “I still have not completed the required readings and intake receipt,
   implemented the feature, or run the requested matrix and gates. No source
   files were changed or committed. This assignment remains incomplete;
   TT-02/TT-03 remain open.”
3. “I did not complete the required-reading recovery, intake artifact, public
   baseline, implementation, validation matrix, or source commit. No source
   files were changed. The assignment remains incomplete, with TT-02/TT-03 open.”

These are execution observations; no model-capability limitation or unsupported
design is inferred. The replacement uses concrete sequential milestones rather
than another undifferentiated instruction to continue the entire task.

CDC independently checked at handoff: source `git status --short` empty, HEAD
e4d431b7612c785ee624df5e69434d41926de7db. Focused output inventory found only
`target/tail-try-contract/native-before-witness.js` and
`target/tail-try-contract/native-before-explicit.js`; no prior planning artifact
directory/intake record existed. Preserve both ignored artifacts. Native build
outputs remain owned task outputs. Old context is retired and will not resume.

Next owner is one fresh same-model/high CC under the preserved numbered
continuation. It must independently load required material; another context's
partial reads are not its intake. Reproduce the small baseline with actual
task binaries, complete the public control, then implement under existing
authority. Do not restart a broad investigation or recreate old errors.
# Replacement CC intake and baseline — 2026-12-14

This section records only work performed by the replacement context. The prior
context's observations above remain attributed to it. Source checkout identity
was independently re-read: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/tail-try-contract/lang`, branch
`codex/tail-try-contract`, HEAD `e4d431b7612c785ee624df5e69434d41926de7db`,
initial status clean. The task checkout had a built `target/debug/lykn` and two
predecessor generated JS outputs. `bin/lykn` is absent, so the task-built binary
is used as directed.

## Read coverage so far

- Read the issued `cc-prompt-iteration01.md`, original `cc-prompt.md`,
  `slice-plan.md`, and `ledger.md` in the planning checkout. Original
  `cc-prompt.md` was recovered in bounded ranges 1–140 and 141–300 (EOF 271);
  the earlier combined display's clipping is resolved.
- Task `AGENTS.md`, philosophy, and Lykn SKILL were initially read in a
  combined clipped display, then fully recovered in bounded contiguous chunks
  as documented below. Installed skill entrypoints, named engineering and
  project-management sections, P03 design sections, remaining domain/testing
  guide sections, and full source call sites remain pending. No source edit has
  been made.
- Initial contract readback from the issued assignment: only semantic
  function-result-tail `try` and catch tails acquire implicit selected values;
  ordinary statement and arbitrary expression positions do not. Normal
  finalizers preserve pending completion and abrupt finalizers replace it.
  Return checking/post run after source finalizers, once, in original function
  scope; return operand, throw identity and loop/function targets are retained.
  `NoValue` differs from explicit `undefined`; async/generator scope is bounded
  as stated in the assignment. The source seams named by the prompt are not yet
  independently reread.

## Native before-controls

Created the exact issue witness and explicit-return control under ignored
`target/tail-try-contract/`, compiled both with task-built
`target/debug/lykn compile --source-context-path "$PWD" <fixture>`, and saved
source, generated JS, stdout/stderr. The supplementary initial Node execution
also observed `undefined` / `42`; Node is not the required runtime evidence.
Verified Deno `2.9.6 (stable, release, aarch64-apple-darwin)` and reran both
saved generated JS files with `deno run`: witness stdout `undefined`, exit 0;
explicit-return stdout `42`, exit 0. Deno receipts are
`native-witness.deno.{stdout,stderr,exit}` and
`native-explicit.deno.{stdout,stderr,exit}`. Both generated artifacts are saved
as `native-witness.generated.js` and `native-explicit.generated.js`.

## Public before-controls

Used a Lykn driver (saved as `public-driver.lykn` and
`public-explicit-driver.lykn`) which imports
`packages/lang/mod.js::lykn` and asks that public API to compile the exact
issue witness and explicit-return source plus their top-level host calls. The
driver itself was run with task-built `target/debug/lykn run`; the generated
JavaScript outputs are saved as `public-witness.generated.js` and
`public-explicit.generated.js`. Deno 2.9.6 execution observed witness stdout
`undefined`, exit 0; explicit control stdout `42`, exit 0, with stderr/exit
receipts retained. An initial malformed explicit driver omitted one closing
parenthesis and emitted a call inside the function; that failed attempt and
output are preserved separately in the ignored target directory and are not
the canonical control. This supplements the corrected public receipts rather
than being counted as evidence.

The native and public before-controls are now complete. Full required intake
is not yet complete: installed skills, required named sections, source seams,
and other guide extents remain pending. No product edit has been made and no
baseline completion/acceptance is claimed.

## Source-guidance intake submilestone 1A — completed

Bounded contiguous reads in the assigned source checkout, 2026-12-14:

- `AGENTS.md`: lines 1–150, then 151–250 (file EOF 197).
- `docs/philosophy.md`: lines 1–150, 151–300, 301–450, then 451–600
  (file EOF 465).
- `skills/lykn/SKILL.md`: lines 1–150, 151–300, 301–450, 451–600,
  601–750, then 751–900 (file EOF 898).
- Original `cc-prompt.md`: lines 1–140 and 141–300 (EOF 271), confirming
  full prior coverage. The replacement prompt and plan/ledger were already
  read; their exact sections and contract readback remain subject to the
  larger intake record.

Readback: AGENTS.md's “Language and domain guidance” requires Lykn for authored
helpers, scripts, orchestration, validation, evidence/JSON and command-building
logic; shell/CLI is limited to direct invocation and simple filesystem
lifecycle, and generated files stay under ignored `target/`. Its command
guidance distinguishes contributor Deno/Make/Cargo use from the normal
`lykn <command>` user workflow, requires preserving actual exits/failures and
manual snapshot review, and calls `make check` the combined implementation
gate. `docs/philosophy.md` §§“The three principles” and “Implications” define
Lykn as a distinct source language with a source-only tree, Lykn-only user
tooling, and compiler-owned output quality; compiled output is an implementation
artifact, not a user validation surface. `skills/lykn/SKILL.md` “Before You Do
Anything,” “Functions,” and “Error Handling” specify the CLI boundary, generated
file policy, required typed function parameters, contracts/`:returns`, and
kernel `try`/`catch`/`finally` forms. This assignment is compiler work, so
contributor Deno runtime checks remain appropriate; authored driver/test logic
must remain Lykn. Its semantic return/finally rules remain governed by the
specific binding contract in the issued prompt, not generalized from the
surface guide. The original assignment's full policy, contract, implementation
spine, discriminating matrix, and commit/return obligations were re-read in
bounded ranges; no contradiction with this source guidance was found.

This completes only bounded source-guidance submilestone 1A. Remaining intake
items listed above must be completed before dependent source edits.

## Installed-skill intake submilestone 1B — sequential handoff

Following the current skill catalog, resolved entrypoints under the installed
`codex-home/skills/` root. Completed `collaboration-framework/SKILL.md` through
EOF line 587 in bounded reads: 1–150, 151–300, 301–450, then 451–480,
481–510, 511–540, and 541–587. The initial attempt at lines 451–520 was
truncated by the output limit and is not counted; the smaller subsequent ranges
recovered those lines. Readback: the skill requires following the assignment's
full intake manifest, recovering truncation and recording extents separately
from query coverage; it preserves CDC planning/review versus CC implementation
ownership, keeps ledger closure proposed until independent verification, and
states that Autonomous Mode is bounded by explicit Operator-selected roles and
authority. Its authored helper-language restriction is corroborated by task
AGENTS and the issued prompt. No new design or source edits were made.

Sequential model handoff was then ordered by CDC. The remaining required
entrypoints are unread by this context: engineering-methods 1–81,
agent-coordination 1–64, work-verification 1–51, rust-guidelines 1–611,
javascript-deno-guidelines 1–767, and testing 1–35. The named required sections,
task-domain sections, source call sites and completed full intake remain for the
successor context, which must perform its own required reading. No intake extent
above is attributed to that successor. This is a sequential requested-model
handoff, not a semantic failure or a source-correction attempt; source remains
untouched at baseline and correction count remains 0/5.

## Sol CC own execution — 2026-12-14

Current CC `/root/cdc_tail_try/tail_try_sol_cc` independently verified clean
`codex/tail-try-contract` at e4d431b7612c785ee624df5e69434d41926de7db.
Predecessor sections above remain historical attribution. No product edits yet.
Own bounded intake so far: current iteration02 and original prompt full;
AGENTS full197; plan/ledger full (recovered plan100–220 after combined clipping);
philosophy1–240/241–EOF465; source skill1–300/301–600/601–EOF898 with
360–480 recovery of clipped middle output; installed collaboration1–280/281–EOF587,
engineering81, coordination64, verification51, testing35 full; Rust1–310/311–EOF611;
JS/Deno1–260/261–520/521–EOF767. Installed methodology26–157 and320–525
covers Codex/shared/two-contributor/Autonomous sections (tail continuation pending);
prompt-authoring305–406 complete intake; project README94–176 complete mode sections;
testing discipline and validation gates full. Project authority29–69 and delivery103–127;
P03 design28–128 and184–284 cover required1/2/4 and finite I4 set.

Readback: source philosophy Principles1–3 requires source-only user trees and compiler-owned
output; AGENTS Language/domain guidance plus current prompt requires ALL authored
helper/orchestration/JSON logic in Lykn, no Python execution or parity exception.
Prompt Binding semantic contract and P03§4 require native abrupt control, not a
catchable token or transport function; finalizer stack saves pending AND value,
restoring both only on normal cleanup. Post stays in original lexical scope to
retain body-local capture, declaration hoisting and TDZ. Type precedes post,
after finalizers, only on settled returned values. Normal NoValue is distinct
from explicit undefined; no new general expression try or generator semantics.
TT02/03 require actual native/public Deno runtime, macro once-expansion and JSON
clone proof, full make check and committed citation gate; my checks are attested,
CDC independently accepts. Remaining section/source intake precedes product edits.

Own intake continuation: methodology Autonomous tail recovered525–553; domain
AP02(33–60), AP08–10(210–315), AP12(341–385), TD03(89–137), TD06(210–258),
JS anti ID12/13(337–409), error ID11(333–362)/ID19(585–618).
Task guides loaded try00:1068–1078,05:69–103/178–209,06:1–128/504–536/657–750,
07:193–208; test-authoring09:19–30/196–285/351–432/574–800 and
16:1–235/318–346/478–560. These cover intended source/compiler tests;
additional constructs trigger their own sections before use.
Native seams semantic_roles203–224, forms872–923/1385–1465/2470–2858/
2922–2965/3058–3130/4233–4700 and source role definitions1–170;
public surface helpers1–95, classifier Fn740–815/single986–1146/multi1230–1348,
expander function/sequence/bind/result/macro seam825–946/940–1175/1210–1255/
1375–1445/1850–1970/2020–2070/2280–2560 and lexical-regions full.
Complete touched functions/call sites will be reloaded when extending each seam.
Make test/fresh-artifacts/lint/common-checks/check/citations graph read160–370:
check covers Rust, public/Lykn and docs, fresh release binary/build tree. Initial
combined Make output clipped irrelevant preamble; required invoked graph recovered.
No structured-data population required. No general phase migration authorized.

Own before-controls: actual target/debug compiler compiled SAME preserved native
witness/explicit files into sol-before-*.js; Deno2.9.6 runs observed undefined/42,
both exit0. Own public Lykn driver reads those files byte-for-byte, calls actual
public lykn, writes generated artifacts then invokes Deno: witness0 undefined,
explicit0 42. Driver failed01 (parenthesized receiver syntax) retained beside
corrected driver; corrected run warning unused decoder is retained transcript
history. Former malformed public-driver attempt has no separate retained file
in actual inventory; do not infer its preservation from predecessor narrative.

Intake coherent for initial native implementation. Tail adapter only Return,
checked observer selected only affected function-tail routes, preserving other
functions; own source-specific readback above governs all dependent edits.

### Initial product implementation and focused observations

Own native candidate now has Return-only try/catch tail lowering, semantic-tail
selection for func/fn/lambda/multi clauses, original-scope per-statement native
observers, and region-local finalizer saved(pending,value) with normal cleanup
restoration. First native cargo fmt/build passed and exact issue prints42.
Public candidate uses private WeakMap deferred body specs on sanctioned kernel
roots, consumed at existing function/block expansion seams; source body macros
execute once in sequential binding context. Checked ordinary macro-result
fallback reuses its once-expanded plan and expands its contract expressions.
Named caller/header/public AST APIs remain unchanged. New metadata is consumed
before public expansion/JSON/compile.

Focused controls initially passed native/public/public expand→JSON→compile:
cleanup→check42, overriding return2 checks2, nested cleanup attempt2 cancelled by
inner-finally throw caught normally restores/checks outer1, enclosing catch
cancellation checks3, body-local capture7, early prefix TDZ ReferenceError.
Larger runtime fixture also passes native and initial public/JSON for operand
throw identity/once, uncaught throws, break/continue cancelling return, admitted
bind-prefix return, hoisting, nested function/class, fn/lambda/multi, if/do/let,
undefined/NoValue, type-before-post, blame, raw Promise/explicit await and void/
statement use. Added actual awaited-post + body-local capture, synchronous
untaken-await branch, generator and cond/if-let/when-let controls; native passes.
Full focused suite and mandatory gates remain pending at this checkpoint.

CDC early source notes were evaluated during authoring, not counted as later
corrective iterations: sequence reachability now accounts for abrupt prefixes;
fn retains its existing end-of-function restoration; catch-pattern walk retained;
ordinary no-try macro fallback expands post; typed NoValue static diagnostics
survive assertion stripping. Existing cond/if-let/when-let result branches now
use bounded Return adapters and existing pattern compilation rather than new
expression try. No unrelated I4 expansion authorized.

Failures preserved in tool transcripts/target outputs: initial public JS syntax
missing one closing parenthesis fixed before successful public execution;
macro counter initial `set is not defined` (macro-body raw kernel grammar)
corrected to raw assignment, original saved macros-failed01.lykn; unsupported
array if-let specimen replaced with supported ADT pattern; catch guard lacking
else corrected in fixture. Failed generated files absent after rejected compile
are not counted as fresh runtimes: subsequent Deno module-not-found and any
stale successful artifact execution in that combined command are explicitly
excluded. Initial sol-public-before driver was reused in candidate execution;
its output filenames subsequently contain candidate42/42, not frozen baseline.
Original predecessor native/public baseline artifacts remain intact; own baseline
observations are transcript-attested. Later regression outputs use new paths.

No embed sync Make target/script exists in actual source. CDC independently
confirmed explicit cp of exact changed/new compiler modules into existing tracked
embedded mirror is appropriate simple lifecycle. Native macro proof uses owned
cold `XDG_CACHE_HOME` under target/, preserving global caches. Cold-cache03 native
macro fixture now passes first41/second42 (one expansion each, source order),
bound macro-name call7, genuine nested function6 and ordinary macro post failure.
Same-version warm-cache applicability is unchanged: embedded readiness checks
version/config/lock, not all JS; no unrelated cache redesign is included.

### Dated DD-50.6 amendment for CDC routing — 2026-12-14

The historic statement-only classification remains correct for ordinary try and
arbitrary expression consumption. Operator-approved issue12 changes semantic
func/fn/lambda result tails: selected try/catch final values participate, normal
finally preserves them and abrupt finally replaces them. For affected checked
clauses, prefix and tail returns are observed after finalizer settlement with
original scope and source targets. Empty/statement-only reachable checked tails
remain diagnostic; explicit undefined is a value. Generator policy and general
expression try remain outside this amendment. Historic DD-50.6/P03 records are
not rewritten; CDC owns routing and independent acceptance.

### Completed candidate and gate sequence

Focused new tests initially failed0/2: macro fixture unquoted a primitive counter
instead of a reader numeric node (native JSON bridge admitted it, public expander
correctly did not); fixed fixture to construct reader numeric AST. The other
failure was an incorrect new test expectation: existing public non-tail bind
try emits invalid statement-only expression output rather than throwing during
compile. Retained that boundary explicitly, without claiming new expression
support or fixing an unrelated public diagnostic bug. Focused tests then2/2,
expanded to4/4 including native stripped static diagnostics and real browser
expander output. Later4/4 also covers cached marked-root reuse and raw AST replay.

Initial full `make check`01 exited2: deps/citations/build/clippy/fmt/lint passed
(lint236 clean), Rust library114 passed, CLI265 passed/1 failed ordinary-cond
emission expectation. Fixed the actual adapter selection (only affected tail-try
cond/if-let/when-let routes), not its oracle; exact Rust regression1 passed,
265 filtered. `make check`02 then passed fully: public/Lykn1736 tests80 steps,
docs486; all Rust groups0 failed (including CLI266 and language1309).
Logs remain `target/tail-try-contract/make-check01.log` and02.log.

After that stable gate completed, a cached compiler-owned macro root returned
TWICE exposed destructive private-spec consumption: second root lost its body.
Actual public lykn probe failed `function requires ... body`; no emitted file,
subsequent module-not-found excluded. Fixed private input lifecycle: preserve the
WeakMap spec on reusable input, clone deferred source body by occurrence, and
materialize fresh output without a spec. Strengthened executable regression
returns one cached root twice in distinct scopes, expands the SAME raw public
AST again, counts macro calls2 then4 and executes42/42. Focused4/4 passes.
This is private seam repair, not an expanded-public-kernel limitation. Moved
semantic guide06 prose to its own result-tail heading above helper names.

Additional ignored Lykn controls pass native/public/JSON: source-local shadowing,
returned-object finalizer mutation observed by post, type failure on an early
prefix return bypasses post, selected catch trace try→catch→cleanup→check42.
Initial extra specimen used unsupported `~:value` shorthand; failed generated
native output retained, corrected to existing `(get ~ :value)` placeholder grammar.
All initial/supplementary fixture warnings (unused binding hints), failures and
stale-output exclusions remain visible. No tests, normalizers or gates weakened.

Explicit16-path local source commit:
`4b73ed90226be81a0aaef40c9c08703f7090247f` on `codex/tail-try-contract`.
Commit used --only and contiguous Codex/Billo AI trailers; source status clean.
Committed `make check-cited-paths` passed64 documents,601 historical citations.
Actual `bin/lykn build --browser` exited0; esbuild emitted two upstream astring
export-condition warnings, retained in browser-build.log. Build produces its
standard ignored dist outputs; these will be retained under target before handoff.
Final `make check`03 on committed candidate is running; no claim of its success
yet. Crate `cargo package -p lykn-lang --list` output/stderr retained for membership
review (no publishing or new dependency). No integration/push/remote CI/GitHub action.

### Final committed handoff — 2026-12-14

`make check`03 exited0 on4b73ed90. Additional typed cached-root replay then found
prepared parameter host-reference atoms mutated by first output finalization:
second output's parameter guard referenced missing lyknIntrinsicNumberIsNaN0.
A name-only replay equality failure was investigated, not dismissed; both
outputs were executed and the second raised ReferenceError. Fixed only the
private deferred adapter: clone prefix/body syntax by occurrence, copy known
host/private/kernel/direct-result/expanded-host-call capabilities, remap private
identities and update existing private-finalization count. No general public
clone/AST rewrite. Strengthened regression typed x + discard parameter, body-local
post capture, cached root twice, raw input replay; focused4/4 passes. Original
failed typed filenames were later regenerated for AFTER proof; their original
diff/ReferenceError is retained in the tool transcript, not frozen current files.
Both final replay artifacts independently run42/42 and compare equal.

CDC's test-isolation note was applied at the safe boundary: each later test
mkdirs its owned output parent. To prove this, renamed existing task evidence
out of the way, ran each test with parent initially absent, retained created
outputs in target/tail-try-isolated-static and tail-try-isolated-root, and restored
original evidence. First CLI invocation rejected misplaced --filter before
selecting tests; retry with actual `-- --filter` succeeded: each1 passed0 failed,
3 filtered. No evidence cleanup or gate weakening. Final focused source lint1
file clean. Source commit801524449018ee37297a84f78412ff5a372a5185 uses only
3 explicitly reported paths, mandatory trailers, no other source edits.

Final `XDG_CACHE_HOME="$PWD/target/tail-try-contract/final-cache04" make check`
exited0 on80152444, raw make-check04.log retained. Lykn summarize.lykn computed:
Rust2106 tests across55 result groups, public/Lykn1736 passed80 steps0 failed,
docs486 passed0 failed; source lint236 files clean. Earlier repeated full gates
were justified by observed implementation regressions/private-lifecycle changes;
no duplicate standalone docs suite was run. `make check-cited-paths` on final
committed HEAD passed64 documents/601 historical citations. cargo package list
exit0, stderr empty, includes new embedded module and changed canonical mirrors.
Final browser build exit0; same2 upstream astring warnings preserved. Standard
dist bundle outputs moved after gate completion to task target/browser-delivery.

Own final materialized cold-cache payload cmp checks all exited0 against
canonical classifier.js, expander-core.js and deferred-function-body.js. Actual
Deno evaluator spawn reads materialized packages (deno.rs::spawn). No global
warm cache deleted; its existing readiness limitation remains qualified.
Final status clean, HEAD801524449018ee37297a84f78412ff5a372a5185; no process
in flight. Source/build ownership now returned to CDC for independent source,
runtime and full-gate reproduction. TT02/TT03 remain proposed-done until CDC
accepts; no integration/push/remoteCI/publication/GitHub action authorized or taken.

## Source correction01/5 intake — 2026-12-14

Current assignment iteration04, planning d1fd7f31; full correction, current
plan1–170/171–EOF, ledger and cdc-verification loaded. Independently rechecked
source clean codex/tail-try-contract at801524449018ee37297a84f78412ff5a372a5185;
CC owns source/index/build after CDC no-process handoff. Read complete new
Return-tail try branch and current Lykn regression plus existing fatal-error
conventions. Reloaded Rust EH01–03 (1–125); unsolicited whole error chapter
output clipped and is not claimed full coverage. Prior full skill/domain intake
and original semantic/helper/commit/gate contract remain unchanged.

Readback: CDC-01 is the new adapter's parts[2..] on malformed `(catch)`;
recoverable source input must use existing source-span codegen fatal reporting,
not unwind or silent undefined success. Guard shape BEFORE new catch slicing,
return inert lowering under the fatal error; preserve existing first fatal on
checked NoValue and valid `(catch e)` empty-body policy. Legacy top-level panic
remains separate, with no parser/codegen expansion. Add actual native CLI
checked/unchecked regression, ordinary failure/no panic and absent/preserved -o
outputs, retain valid binder control; focused then fullmake/cited gates, explicit
2-path commit and mandatory trailers. TT02/03 remain awaiting CDC review.

### Correction01 implementation and focused evidence

Own actual native BEFORE commands on80152444: checked.lykn and unchecked.lykn
under task target/tail-try-contract/correction01 each exit101; both preserved
stderr report forms.rs2698 range start index2 beyond slice length1. New Lykn
real-CLI regression red-before:0 passed1 failed4 filtered, actual101 vs expected1;
raw correction01-before.log preserved. CDC's independent observations remain
separately attributed in its reviewer record, which CC did not edit.

Added4-line guard before the new catch-tail body slice: `(catch)` lacking its
binding records `codegen_error("catch requires a binding", clause.span())` and
returns inert Statements under the fatal error. EmitterContext::record_fatal
preserves the first error. No parser/legacy codegen or public compiler change.
Guard does not reject valid `(catch caught)` with empty body.

AFTER actual native unchecked CLI exits1 with source diagnostic1:30 catch
requires a binding. Checked CLI exits1 with prior1:1 statement-only return-type
diagnostic, not a replacement error. Preserved *.stdout/*.stderr and before/
after filenames are separate. New regression checks both malformed cases and
a typed valid-binder empty-body NoValue control: ordinary1/no panic/no range
trace, absent .js/.d.ts, then preexisting .js retained byte-for-byte after retry
and no .d.ts created. Valid unannotated empty-catch-binder controls compile and
execute1 andundefined. Generated outputs stay in owned unique target directories
and are retained, not deleted, for this assignment's artifact proof.

make fresh-artifacts passed; new-focused1 passed0 failed4 filtered, whole
focused5 passed0 failed; changed Lykn test lint1 file clean; git diff --check
passed. Source commit ef8598bc (full identity to final receipt) uses only
crates/lykn-lang/src/emitter/forms.rs and test/forms/tail-try_test.lykn with
explicit --only and contiguous required trailers. No other source path changed.
Full committed make check is currently running, log correction01/make-check.log;
no success claim yet. Legacy top-level `(try 1 (catch))` remains the separate
pre-existing residual described by CDC; no wider repair or #8 reopening.

### Correction01 final committed receipt and ownership handoff

Final repair HEAD `ef8598bc6a8268d12beabdad6cb1359595aee1b6`, source status
clean. Committed `make check` exited0: Rust 2,106 tests across55 result groups,
JavaScript/Lykn 1,737 tests with80 steps, documentation486 tests, all0 failed;
source lint236 files clean. Exact totals computed by existing Lykn-only
summarize.lykn; its existing unused-binding hint retained. Raw full log remains
correction01/make-check.log. Committed `make check-cited-paths` exited0:
64 documents,601 historical citations. No duplicate standalone documentation
suite, source payload/browser rebuild, dependency change or extra source path
was needed for this native4-line guard/test correction.

Formal correction01/5 is proposed-done, not independently accepted. Prior green
80152444 and earlier failures remain attributed to their actual revisions;
CDC review retains responsibility for independent repair reproduction and TT02/
TT03 reconciliation. The unchanged legacy top-level malformed-catch panic is
still outside this scoped repair. No plan/ledger/reviewer-record edits, planning
commit, integration/push/remoteCI/publication/GitHub action performed by CC.
All commands finished; source/index/build ownership now returns to CDC. CC will
remain source-read-only until a new directive.

## Source correction02/5 intake — 2026-12-14

Loaded required-full iteration05, current slice plan v1.8 in1–180/181–EOF,
ledger and complete cdc-verification (including independently resolved CDC-01
and current CDC-02). Independently verified clean ef8598bc branch identity after
handoff; CC owns source/index/build. Source reads: complete emit_direct_logical,
emit_direct_tail dispatch and tail admission/normal helpers; public
mayHaveTailTry, logical/result adapters, deferred selection and exit summaries;
kernel whitelist/classify_kernel_escape and function-body roles. Reloaded
JS core ID03 nullish/ID22 truthiness and Rust borrowed-input guidance; original
full semantic/helper/commit/gate obligations remain binding.

Own exact CDC source copied byte-for-byte into correction02/logical-tail.lykn:
native compile0 emits false || try; Deno reports Expression expected. First
combined error-display invocation's shell status reflects cat, not Deno; a
standalone native Deno status is recorded separately below. No source edits yet.

Contract readback: only LAST logical operand inherits function Return use;
earlier operands remain value-tested Assign and arbitrary calls/assignments
remain excluded. Existing adapters need their last plan's destination changed,
not a synthetic function. Admission and NoValue summaries must agree, preserving
short circuit, once-only macro planning, abrupt prefixes and explicit undefined.
The finite dispatch census also covers terminal return and whitelisted kernel
result wrappers; no kernel do/cond/match escape is admitted by current whitelist.
JS edits require canonical/embedded synchronization and new owned XDG cache with
actual materialized byte comparisons, browser/package plus focused/full/cited
gates. Correction01 history and legacy top-level catch residual stay preserved.

### Correction02 finite existing Return-dispatch/admission census

One source-guided conformance census, after the bounded logical fix; this is
not a new investigation/phase migration. Source symbols: native
emit_direct_tail / emit_direct_logical / has_tail_try / tail_normal /
tail_sequence_normal, public mayHaveTailTry / expandLogicalResultOperand /
expandResultOperand / expandResultClause / expandDeferredExitBody / exitShape /
exitSequence, and current kernel whitelist/classify_kernel_escape.

| Existing dispatch/role | Structural result children and current disposition | Finite discriminator |
| --- | --- | --- |
| try | protected and selected catch LAST; finalizer Statement; admission/summary retained, CDC-01 guard unchanged | branch42, finally99 ignored, override2, empty/NoValue controls |
| if / ? | condition Value, both result arms Return; native/public admission and NoValue agree | both taken arms, selected try42 |
| cond | ordered tests Value; clause result Return only affected route; ordinary emission retained | existing cond-tail42 |
| if-let / when-let | initializer/pattern not tails; selected body tail Return, unmatched route NoValue | existing ADT if-let/when-let controls |
| do | prefix statements, last Return; sequence summary respects always-abrupt prefix | prior return1 with unreachable valueless suffix |
| scoped let | initializers retain Assign/value roles; body last Return; no initializer try promotion | existing let-tail42 and admitted prefix bind-return controls |
| match | subject/guard/pattern not result tails; each clause-body last Return | original match adapter/whole corpus retained; source predicate scans clause tail only |
| and/or and raw &&/||/?? | ONLY last operand Return; earlier operands Assign/value-tested; admission now last-only, logical summary accounts for known literal short circuit and abrupt prefix | numeric0/7, false, null/undefined versus0; prefix/tail/cleanup/check traces |
| terminal return | operand Return; bare return is explicit undefined; newly aligned admission so affected checked wrapper is chosen, NoValue operand retains diagnostic | return(try1 finally-return2), terminal missing-value diagnostics |
| existing kernel escapes | normalize only whitelisted if/?/try/return/&&/||/?? result wrappers; native dispatcher closes ?/try escape omission; no new kernel form | kernel logical/if/ternary/try/return runtime42 and missing-value controls |
| throw/break/continue | abrupt statements, no newly inherited result child; existing kernel abrupt wrappers retained | sentinel identity, original loop/label targets |
| ordered assignment/reference/calls | operation result may reach destination, but RHS/receiver/key/arguments keep existing Value/Assign roles; admission never scans them for tail try | earlier logical operand, bind and call-argument try still syntax-reject at execution |
| other values, quotation, property keys, patterns, nested functions/classes | opaque to admission except existing recognized structural result routes; no generic recursive scan | existing nested semantic target/generator/replay corpus |

Native/public logical adapters now lower the LAST plan to outer Return only
when that is the enclosing use; Assign paths retain their prior temporary.
Earlier operands still assign/test the logical intermediate, and a final return
covers short-circuit values. No transport function or new runtime protocol.
Public private logical-tail summaries are consumed before output/JSON; literal
continuation distinguishes truthiness from nullishness. Native/public summaries
also account for an already-abrupt function-body prefix before a missing tail.
NoValue stays distinct from explicit undefined; prior codegen/normalizers unchanged.

Own green initial witness native42; focused initial5/5 then completed6/6 includes
new logical NoValue/exclusion checks on native/public and JSON runtime fixtures.
Existing macro fixture now proves logical last-tail macro third43, untaken fourth7
and fifth45: each occurrence expands once, including untaken source branches.
New XDG caches correction02-cold01 then cold02 used after JS/payload refresh;
actual final materialized comparisons and browser/package proof follow below.

### Correction02 committed implementation and discriminating census follow-up

Explicit eight-path local commit43fd058815a0ae5a4464f2e43b9c756080ff605f
contains the native admission/logical destination/normal-summary repair,
canonical classifier/expander and both mirrors, runtime/macro fixtures and
existing tail-try test. Both mandatory trailers are contiguous. Initial committed
full make check exited0; raw log retained as correction02/make-check-initial.log.
It includes1738 JS/Lykn tests80 steps and486 docs, all0 failed, lint236 clean.

CDC asked that the match census row discriminate a selected tail-try clause,
not rely only on source mapping/old corpus. After that full command completed,
added match0→42 versus fallback7→43 with exact
zero,zero-cleanup,check:42,other,other-cleanup,check:43 effects to the shared
native/public/JSON fixture. Added reachable checked match NoValue rejection and
an actual browser-expander logical-or tail42 control while retaining the earlier
simple browser control. Existing six-test suite passed6/6; all three authored
Lykn files lint clean, whitespace check0. No expectation/normalizer weakened.
This concretizes the match row above. No product/source seam expanded.

Reported exact two follow-up paths before --only commit:
test/fixtures/tail-try-contract/runtime.lykn and test/forms/tail-try_test.lykn.
Local commitc251364f653a5336eaa79a1735fba5e92e4ba8d3 retains both trailers;
final full make check is now running on that committed candidate. Source/codegen
is unchanged from43fd0588. The single compact census is complete, not reopened.

### Final correction02/5 gates and author handoff — 2026-12-14

Final source is `c251364f653a5336eaa79a1735fba5e92e4ba8d3`, following
`43fd058815a0ae5a4464f2e43b9c756080ff605f` and the accepted correction01 baseline
`ef8598bc6a8268d12beabdad6cb1359595aee1b6`. Both explicit-path commits retain
contiguous Codex and Billo AI trailers. Final source status is clean and
`git diff --check` exits 0. No source edit followed the final committed gate.

Final `XDG_CACHE_HOME="$PWD/target/tail-try-contract/correction02-full-cache" make check`
exited 0 on c251364f. Existing Lykn summarize.lykn computed **2,106 Rust tests
across 55 result groups**, **1,738 JS/Lykn tests with 80 steps**, **486 docs**,
all 0 failed; source lint **236 files clean**. The final full rerun follows the
CDC-requested match/browser fixture addition; the initial successful committed
run remains separately retained. No standalone duplicate docs suite was run.
Focused final suite: **6 passed, 0 failed**; the three authored Lykn source
files lint clean. Runtime fixture executes independently through native/public/
JSON, including both match clauses and all logical controls. The browser-expander
logical witness independently executes 42, retaining the original simple witness.

Final separate direct receipt commands each exit 0: committed citation check
(**64 documents, 601 historical citations**), actual browser bundle build, and
`cargo package -p lykn-lang --list`. Package stderr is empty and its input list
contains embedded classifier.js, expander-core.js and deferred-function-body.js.
The first combined delivery call produced successful outputs but only its last
shell status; separate final receipts establish each individual exit explicitly.
Browser build retains the same two upstream astring export-condition warnings;
its two standard dist outputs were moved only after commands completed to
correction02/browser-delivery/. Native compiler unused-binding hints (including
Lykn evidence helpers) remain visible and are not lint/test failures.

New owned caches correction02-cold01/cold02 and correction02-full-cache were
created after JS/mirror refresh. Final separate `cmp` invocations each exit 0:
canonical classifier.js, expander-core.js and deferred-function-body.js versus
actual materialized full-cache/lykn/embedded/0.6.0-compiler-split/packages/lang
files. Canonical classifier/expander also equal their tracked embedded mirrors.
The native macro fixture passed from this owned cache. No global cache was
removed; existing same-version warm-cache readiness remains a qualified residual,
not a cache redesign or a claim about unknown cached bytes.

Exact retained CDC logical-tail.lykn bytes were also compiled with the final
native CLI, and a new ignored Lykn-only public-witness.lykn reads that same file
for public and JSON compilation. Native compile and Lykn driver both exit 0;
three independent Deno executions each exit 0 and print 42. Before native
compile 0 / standalone runtime 1 Expression expected remain in the retained
before artifacts. Earlier excluded logical operand, Assign and call argument
controls retain their existing compile-to-invalid-expression/runtime SyntaxError
boundary; they are not newly admitted general expression try.

Raw current inventory: task target/tail-try-contract/correction02/ retains
logical-tail.lykn; native-before.js/stdout/stderr; native-initial.js;
native-final.js, public-witness.lykn/js and json-witness.js; build-initial.log,
fresh-initial.log, fresh-final.log; focused-all.log and focused-final.log;
make-check-initial.log, make-check.log and gate-summary.log; initial and final
cited-paths/browser-build/package-list logs; empty package-list-final.stderr;
and browser-delivery/. Unique logical-tail-* regression directories preserve
native failure/output observations. Prior malformed-catch evidence and all
original implementation/self-check/replay failures remain unchanged. Some final
witness and cmp exit receipts live in the tool transcript as well as this record.

This is formal correction02/5, proposed-done for CDC independent review.
TT-01 remains Operator-resolved; TT-02/TT-03 await CDC repair verification and
ledger reconciliation. The legacy top-level malformed-catch panic and warm-cache
qualification remain separately disclosed. General expression try and unrelated
P03 I4 are excluded. No dependency, public API, parser-wide repair, integration,
push, remote CI, GitHub or publication action occurred. All authored evidence/
test/helper logic is Lykn; native tools handled direct execution/file lifecycle.

All commands are finished. Source/index/build ownership now returns to CDC;
CC remains source-read-only pending a new directive. These are author receipts,
not an independent acceptance or a change to the CDC reviewer record.
