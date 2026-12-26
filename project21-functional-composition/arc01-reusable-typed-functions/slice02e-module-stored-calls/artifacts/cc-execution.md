# S02e CC execution

Luna 6 High CC, directed by Sol 6.1 High CDC. Source home
`lang/.worktrees/p21-a01-callbacks`, branch `codex/p21-a01-callbacks`, initially
clean at `48c6660eb73dc6b3134e1c3124115dc7ea485945`. Planning home is
`lang/.worktrees/planning` on `planning`. No Git mutations or release writes.

## Intake and contract

Read initial prompt, task AGENTS.md, slice plan and ledger, and correction
prompts 01–03. Native dispatcher and stored-use visitor distinguish the live
module environment from the end-fact function-body pass. The latter cannot
validate earlier module uses. JS initializer inference can prove a selected
result while omitting a skipped call. MC-01/02 require exact call input and
arity checks at source sites, including skipped arms. MC-03 requires lexical
shadows, aliases, ordered incoming facts and selected effects once. MC-04
requires independent and lead gates. No new syntax, generic policy, release,
Git or emitter changes are authorized.

Read the native dispatcher, stored-use visitor, initializer, conditional and
flow helpers and adjacent stored-slot tests, JS inference, tree and module
initializer paths, and the source lesson. Read the baseline 25 sources and
100 route rows, contrast 40 sources and 160 rows, ordered 15 sources and 60
rows, admission 12 sources and both logs, and shapes 14 sources and 56 rows.
Baseline score was 20 executions, 56 intended rejections, 24 misses and ten
native-check misses counted once per source. The initial candidate passed
those original populations but changed unrelated generic/owner admission
and host diagnostic order. It is superseded by correction 1. The initial
hand-written JS argument proof then failed ten shape observations, prompting
correction 2. All earlier evidence is retained under `target/p21-cc/s02e`.

The new native use-only context excludes generic catalog fallback and keeps
source-ordered diagnostics. The JS exact-use walk resolves local/fixed slots
and invokes the existing inference path in isolated state. Both preserve
selected flow separately. Original source files and established test homes
remain the only product edits, with the generated compiler mirror refreshed.

## Attempts and verification

Native red `native-red.log` exited 101 on the bare conditional. The first
JS attempt `js-red.log` exited 1 because the isolated Deno cache lacked
packages. After copying the existing npm and remote cache into task scratch,
`js-first.log` and `js-second.log` used stale staged imports and failed.
Refreshing the embedded compiler, building the task CLI and staging fixed
that provenance issue. First candidate scores in `score-first.log` were
20/80 baseline and 80/80 contrast with zero check misses. The ordered score
in `score-order-first.log` had 58 met and two known JS group-good limitations.
These results do not establish preservation of unrelated admission.

Correction 1 restored source ordering and scoped the checks. The initial
native correction attempt `native-correction1.log` exited 101 because the
embedded mirror had not yet been refreshed. The refresh and focused native
retry passed. Correction 2 replaced handwritten argument proof with normal
exact invocation under isolated state. Further current-candidate results
and dispositions follow below.

## Frozen candidate

Product freeze returned to CDC. All task Cargo, CLI build, staging and replay
commands launched by CC have exited. No background sessions remain. The
environment denied `ps` inspection, so this confirmation covers CC's own
completed tool sessions. No product edits follow the freeze.

Dirty paths and SHA-256 identities

| Path | SHA-256 |
| --- | --- |
| crates/lykn-lang/src/analysis/parametric_construction.rs | 91e78b835dd89637f64df37e3c58cefc3d2050679478b2ae9ad5a585fc2a1900 |
| packages/lang/expander-core.js | f93e8fd861df3fd2136d8b99abc0e209d3db8541b9f894bcb7d1a83d3caa8198 |
| crates/lykn-lang/embedded/packages/lang/expander-core.js | f93e8fd861df3fd2136d8b99abc0e209d3db8541b9f894bcb7d1a83d3caa8198 |
| test/forms/parametric-callables.test.js | d028f056179e2ae6b53fa40b1e4f2f7b1bfc06b34cfb9c76486e1fbccd387832 |

`git diff` SHA-256 ce5d5492ed1aad4864148d4122303c24bc4dac91f80924db1c28209fc42a7371.
Task `target/release/lykn` SHA-256
677ea1ead53dab6dea19b9830b94ec52c054f4e5dfbd00bd2bf16936d71826eb,
version 0.6.0. The staged `target/lykn/build/lang/expander-core.js`
matches the raw and embedded SHA-256 above. Rust 1.97.0, Cargo 1.97.0,
Deno 2.9.6. `git diff --check` exited 0.

## Final focused proof

All commands ran in the named task worktree with
`XDG_CACHE_HOME=$PWD/target/p21-cc/s02e/cache` and, for Deno,
`DENO_DIR=$PWD/target/p21-cc/s02e/deno`. Logs and generated outputs are under
`target/p21-cc/s02e`. The commands below exited 0 unless noted.

* `make refresh-embedded-compiler` refreshed the generated mirror.
* `rustfmt --edition 2024 crates/lykn-lang/src/analysis/parametric_construction.rs`
  formatted the changed file.
* `cargo test -p lykn-lang parametric_construction -- --nocapture` passed
  84 tests, 0 failed, 1,429 filtered in the library. See
  `native-focused-final.log`. Other selected test binaries ran zero tests.
* `cargo build --release -p lykn-cli` and `target/release/lykn build`
  succeeded. See `build-final.log` and `stage-final.log`.
* `deno test --cached-only --config project.json -A` with
  `test/forms/parametric-callables.test.js`,
  `test/forms/argument-origin-effects.test.js`,
  `test/expander/binding-walker-parity.test.js`,
  `test/forms/contextual-callback-throw.test.js` and
  `test/forms/higher-order-calls.test.js` passed 67 tests, 0 failed.
  See `js-focused-final.log`.
* Checked and stripped compilation and execution of
  `examples/surface/stored-functions.lykn` both printed
  `[42,42,"42 g"]`. The JS lesson test executed both Public/browser entry
  points with the same final array. See `lesson-checked.log` and
  `lesson-stripped.log`.
* `observe-final.lykn` compiled with the task CLI and ran through Deno
  against fresh staged imports. It recorded one native check per source and
  checked/stripped/Public/browser emissions and runtime results. Reports
  are in `final/{baseline,contrast,ordered,admission,shapes}/observations.json`.
  Surface Lykn scorers `score.lykn`, `score-order.lykn` and
  `score-preservation.lykn` ran via generated task-local JS. Logs
  `score-final.log`, `score-order-final.log`, and
  `score-preservation-final.log` exited 0.

| Population | Routes | Unique native checks | Result |
| --- | ---: | ---: | --- |
| Baseline | 100 | 25 | 20 executions, 80 intended rejections, 0 misses |
| Contrasts | 160 | 40 | 80 executions, 80 intended rejections, 0 misses |
| Ordered | 60 | 15 | 34 executions, 24 intended rejections, 2 known JS group-good limitations |
| Admission | 48 | 12 | All preservation oracles met, including quote compilation and its existing runtime ReferenceError |
| Shapes | 56 | 14 | All paired oracles met, including math missing proof and contextual generic conflict |

The original 320 routes total 134 successful executions, 184 intended
rejections and 2 known JS group-good limitations. All 80 native checks
meet the corresponding source-level expectations. Group-good JS remains
the preexisting missing grouped scalar proof. Direct quote compilation is
preserved and its runtime ReferenceError remains outside this slice.
The lead independently owns the broader comparison and acceptance.

## Corrections and scope

Substantive correction count 2. The initial broad enrollment passed the
original score but regressed unrelated generic and owner admission and
diagnostic order. Correction 1 limited the new paths to exact uses and
restored source order. Its hand-written JS argument proof failed the
paired shapes, so correction 2 reused normal exact invocation with isolated
state. Local exact bindings are checked before their signature is used.
The intermediate `js-correction2.log` failed on skipped mutation clearing
live facts. Selection-aware opaque-effect detection repaired this.
`native-correction2-tests.log` exited 101 on a stale embedded mirror.
The subsequent refresh and `native-correction2-tests-retry.log` passed.
The retained first and intermediate logs are not final-candidate evidence.

The native visitor uses incoming lexical facts and excludes generic catalog
fallback in the new use-only context. It isolates conditional arms and
pattern shadows. The JS walk resolves exact slots before invoking ordinary
inference, retains local shadows, and prevents skipped checks from clearing
live facts. Neither performs a new end-of-module replay. The selected path
retains ordinary result/effect behavior. Existing teaching prose remains
accurate, so no documentation or Book product edits were needed.

## Proposed ledger dispositions

| Row | CC disposition | Evidence and remaining work |
| --- | --- | --- |
| MC-01 | proposed-done | Baseline 25 sources and 100 routes, 25 distinct native checks; retain pre-repair 24 misses and 10 native misses. |
| MC-02 | proposed-done | 20 valid executions and 80 intended input/arity rejections in the baseline; 160 contrast routes also meet their diagnostic/output contracts. |
| MC-03 | proposed-done | Ordered, admission and shape populations plus native and JS focused tests cover aliases, shadows, quotes, incoming facts, effects, ordering and argument proof. Two JS group-good limitations remain separately recorded. |
| MC-04 | open | Focused tests, fresh mirror and lesson passed. CDC independent reproduction and lead full check, size, 1,560-record comparison, committed citation and source pin remain pending. |

Scope as specified and delivered stays within ordered exact-call analysis,
the existing product tests and generated mirror. No new syntax, generic
policy, factory proof, widening, import policy, budget, emitter repair,
release action or Git mutation was undertaken. Bubble-up remains open for
CDC and lead review. These are CC observations and proposed dispositions.

## Reading manifest and data coverage

The intake readback preceded implementation. Some required-section extents
were recovered after product freeze at CDC's request, as noted below. The
initial tool output was truncated in places and the initial report did not
record all extents. These later reads establish receipt of the text now.
They do not establish that every section was loaded before implementation.

| Required text | Identity and loaded extent |
| --- | --- |
| Assignment | This slice's `cc-prompt.md`, `slice-plan.md`, `ledger.md`, task `AGENTS.md`, and issued `cc-prompt-iteration01.md` through `03.md`, full documents. |
| Process | Installed `collaboration-framework/SKILL.md` 1–587 and `work-verification/guides/05-independent-verification.md` 1–147. Framework output gaps were recovered in bounded reads after freeze. |
| Arc and ledger | Planning `arc-plan.md` Assignment and Increments, including S02e, through the end of Increments; arc ledger RF-02, RF-02b, RF-02e and parent S02 ledger ST-02–ST-06. The S02e increment and prior S02b boundaries were reread after freeze. |
| Authoring | Installed `collaboration-framework/knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md` 286–304, 305–388 and 449–480 (return, required reading/intake, corrective iterations). |
| Rust | Installed `rust-guidelines/SKILL.md` 1–579; `guides/11-anti-patterns.md` summary, critical reminders, AP-09 and AP-42; `guides/04-ownership-borrowing.md` OB-06. |
| JavaScript | Installed `javascript-deno-guidelines/SKILL.md` 1–767 and its `guides/03-error-handling.md` ID-01 and ID-03. The ID-03 section was recovered after freeze. |
| Testing | Installed `testing/guides/03-validation-gates.md` 1–132, including the entire guide. The remainder after the initial 1–100 read was recovered after freeze. |
| Native source | Task baseline `crates/lykn-lang/src/analysis/parametric_construction.rs` 54–192, 1549–1938, 2195–2390, `infer_if` 4314–4440, `infer_cond` 4488–4669, flow helpers 760–815, 837–900, 950–1000, direct-call 3877–3940, expression 4040–4314 and opaque-call 5403–5545. Adjacent stored-slot tests from 6200 onward and relevant callback/finite/pattern tests around 8550–8700. Baseline line references precede the edits. |
| AST and binding | Task `ast/surface.rs` 364–610, `binding.rs` 139–180 and 1012–1070, and `packages/lang/binding.js` 44–130, 564–640 and 880–935. Binding API portions were recovered after freeze. |
| JS source | Task `packages/lang/expander-core.js` baseline inference 4122–4165 and 4260–4355, `checkValueTree` 5319–5487 and module initializer 5625–5790. Current `inferExpression` 4123–4396 and relevant helper sections `instantiateCall` 3782–3855, `copyFactEnv` 3948–3988, `mergeBranchFacts`/`hasOpaqueCall`/`invalidateAfterArgument` 4897–5115, `checkStoredUses` 5333–5410, `checkValueTree` 5411–5580 and initializer 5700–5850 were reread in bounded chunks after freeze. These latter line numbers identify frozen, edited bytes. |
| Tests and lesson | Task `test/forms/parametric-callables.test.js` full baseline and changed test home; existing `argument-origin-effects`, `binding-walker-parity`, `contextual-callback-throw` and `higher-order-calls` test files read in full, with the latter four recovered after freeze. `examples/surface/stored-functions.lykn` full, and source `skills/lykn/SKILL.md` Functions 263–322, Types 358–401, CLI 741–862 and No-Node 884–901 recovered after freeze. |
| Prior evidence | Planning arc `artifacts/ls06-composition.md` What the lesson uncovered and archive recheck sections, and S02b `cdc-verification.md` Review and limits 93–124, recovered in bounded reads. These are reference boundaries. No broader historical archive replay was commissioned. |

### Required data

Task `target/p21-lead/ls06/score-bare.lykn`, `bare.lykn` and
`target/p21-lead/s02e/score-bare.lykn` were read as code. Baseline and
contrast input bodies and their complete route-result projections were
inspected separately from the prose manifest. The lead's
`target/p21-lead/s02e/score-before.log` records baseline 20 executions,
56 rejections, 24 misses and 10 native-check misses, and contrast-before
80 executions, 36 rejections, 44 misses and 16 native-check misses.
Native checks are counted once per source, giving 25 and 40 distinct
checks respectively. The baseline has 100 route rows and the contrast
160. Contrast source inspection included the named let-hidden,
branch-hidden, quote, incoming, side and ordering witnesses.

The final Surface scorer outputs and observation files are identified
under Final focused proof. Additional lead ordered (15 sources/60 rows),
admission (12/48) and shape (14/56) inputs and logs were inspected in full,
including both admission before/preview logs. Their final results remain
separate from the original baseline/contrast denominator. The 80 unique
native checks in the original combined populations are distinct from
their 320 route rows. After freeze I independently reran the read-only
query against the historical observations with the already-generated
Surface scorer. From the task worktree the command was
`DENO_DIR="$PWD/target/p21-cc/s02e/deno" XDG_CACHE_HOME="$PWD/target/p21-cc/s02e/cache" deno run --cached-only --no-lock --config project.json -A target/p21-cc/s02e/score.js target/p21-lead/s02e/baseline target/p21-lead/s02e/contrast-before`.
It exited 1 as expected for the historical misses and reproduced the
counts above, including all ten and sixteen native-check misses. The
scorer verifies repeated check records are identical and counts them
once per source. Final queries were executed with the task-generated
Surface scorers before freeze. No compilation or staging was performed
for the read-only query.

The conditional source-domain reading applied to native Rust and JS
analysis and is recorded above. No additional source domain or
documentation edit was triggered. Existing lesson prose and output were
checked, so no documentation changes were made.

## Correction 3 — second product freeze

Iteration04 reopened the source/build window at substantive correction
count 3. Iteration05 supplied the guard-wrapper witnesses within that
correction. The first-freeze record above remains historical.

I read both prompts and the current full slice plan and ledger. In the
task worktree I read the complete affected native use-only Match branch,
`project_pattern_bindings`, `nested_source_context`,
`restore_flow_facts`/`restore_lexical_shadow` and ordinary `infer_match`
arm setup, including the later projection body. I read JS
`bindMatchPattern`, `bindUnprovedPattern`, `inferAppliedMatch`,
`checkStoredUses` and its relevant inference and effect helpers. Source
identities at intake were the first freeze recorded above. The baseline
branch and HEAD remained `codex/p21-a01-callbacks` and
`48c6660eb73dc6b3134e1c3124115dc7ea485945`, and the initial dirty
diff matched `ce5d5492`.

### Correction data and changes

I inspected the complete 16 match, eight scope, two payload and eight
guard input bodies. I inspected the complete `score-match.lykn`,
the guard-review patch and generator, and the match, scope, payload
and guard log rows. Truncated log output was recovered in bounded reads.
The historical observations show the JS guard and shadow failures and
the selected numeric payload failure. The untyped arithmetic scope
control does not establish a finite proof even without shadowing.

Native use-only matching now projects already checked atom-subject
facts through the existing projector, clears all lexical metadata for
pattern names and restores independent clause snapshots. A guard's
opaque invalidations can reach later clauses while its pattern names
remain local. Numeric type evidence does not establish finite literal
evidence. The native finite-capture test exercises the skipped
initializer path with string and number shadows, an unrelated name
and a fresh local literal. The first bare-match finite test also passed
but exercised the existing full match path, so it was replaced.

JS use-only matching reuses the existing proved/unproved pattern
binders in separate clause environments. Selected guard inference
tracks exact calls visited in that guard's inference context, then
checks the remaining executable uses in the incoming scope. The
tracking set is restored on exit and is never shared across later
instantiations. This replaced an inadequate operator whitelist after
lead guard review. No new match coverage, generic or arithmetic policy
was introduced. Existing focused test homes cover both selection
directions, guards and wrappers, shadows and numeric payloads.

### Second-freeze proof

All paths below are in the same task worktree. Logs are under
`target/p21-cc/s02e`. The previous logs were retained. Commands used
the task-local XDG and Deno directories recorded above.

* `make refresh-embedded-compiler`, `cargo build --release -p lykn-cli`
  and `target/release/lykn build` exited 0. See
  `build-c3-guard.log` and `stage-c3.log`. Rust formatting and
  native test-only changes followed the CLI build. The final native
  test command compiled the final Rust file. The CLI was built after
  all native behavior changes and the JS guard change.
* `cargo test -p lykn-lang parametric_construction -- --nocapture`
  exited 0, 86 passed, 0 failed in the library, in
  `native-c3-final.log`. The focused match and finite controls also
  passed separately. `native-c3-finite-skipped.log` records the
  replacement skipped-path test.
* The five-file `deno test --cached-only --config project.json -A`
  invocation listed above exited 0 with 69 passed in
  `js-c3-final.log`. The earlier `js-c3-focused.log` failed two
  new test output assertions. The retry corrected the fixture's
  expected execution and top-level result binding. The outer/sibling
  test now checks the actual selected result 4.
* Surface `observe-c3.lykn` compiled with the task CLI and ran via
  Deno against the fresh staged compiler, exiting 0. It checked each
  source once and exercised native checked/stripped and Public/browser.
  The generated `c3-final` observations and `observe-c3.log` remain.
  Surface scorers ran through generated task-local JS.
* `score-c3.log` records baseline 20 executions and 80 rejections
  across 100 routes/25 checks, and contrast 80 executions and 80
  rejections across 160 routes/40 checks, all with zero misses.
  `score-order-c3.log` records 58 met and the same two grouped-scalar
  JS limitations across 60 routes/15 checks. Preservation scored
  48 routes/12 checks and 56 routes/14 checks with zero failures in
  `score-preservation-c3.log`.
* `score-match-c3.log` records 40 executions and 32 relevant
  rejections across 72 routes/18 distinct native checks, with zero
  misses. `score-guards-c3.log` records 8 executions and 24 relevant
  rejections across 32 routes/eight sources, with zero misses.
  `score-scope-v2-c3.log` records four executions and 28 rejections
  across 32 routes/eight distinct checks. The first scope scorer
  incorrectly expected the untyped outer arithmetic control to pass;
  its failed `score-scope-c3.log` is retained. V2 corrects that
  oracle without changing the product.
* Checked and stripped lesson compilation and execution exited 0,
  both printing `[42,42,"42 g"]` in the respective
  `lesson-c3-checked.log` and `lesson-c3-stripped.log`. The JS
  lesson test also passed. Quote compilation remains preserved with
  its preexisting runtime ReferenceError separately scored.
* `git diff --check` exited 0. The dirty paths remain the same four
  listed at the first freeze. No Git mutation or release/Book write
  was made.

| Frozen identity | SHA-256 |
| --- | --- |
| Native source |  c73484eeb4fe4cab5dbc4c9262f76773d42ee0b1817fa1ded8d051cf22dc1892 |
| Raw, embedded and staged JS | 01565fa26196c17f61f2792f46986d291cd500780ba7dd16c80ccdc98fde83e1 |
| JS test | e24d39caca8e89f6fe48c0666845c1331b00e382c1bd8dcc603dfdc207b6ebf6 |
| Task CLI | 230bd508dda961dba5a10e09866d1f9b1ef6f3c70a0968c2feaf7d13fa9a8167 |
| Binary Git diff | c5e4716bef39b03d2443aca182f83220ff5c36d1ae1ee043ee812a89f756ed52 |

All CC task commands exited before the second freeze was returned to
CDC. No background sessions were launched. The source and build window
are returned to the lead. Only this report was updated afterward.

| Row | Proposed disposition |
| --- | --- |
| MC-01 | proposed-done, original 25-source baseline and 25 native checks reproduced |
| MC-02 | proposed-done, original 20 executions and 80 rejections plus contrast 80/80 |
| MC-03 | proposed-done, ordered, admission, shapes, match/payload, guard and scope controls passed with the two prior grouped-scalar JS limits retained |
| MC-04 | open, CDC independent reproduction and lead full, size, 1,560-record comparison, committed citation/pin and composition gates remain required |

The correction remains within ordered exact-call analysis and its
existing test homes. The native use-only projection currently derives
subject evidence from a checked lexical atom. Unknown or invalidated
subjects remain unproved. No general match admission or return-inference
policy was changed. The lead's first-freeze full check and size
measurement do not establish the second freeze's gates. Final closure
remains open for independent disposition.

## Correction 4 — third product freeze

Iteration06 explicitly reopened the task at correction count 4.
The source remained on `codex/p21-a01-callbacks` at
`48c6660eb73dc6b3134e1c3124115dc7ea485945` with the second-freeze
diff `c5e4716b`. The lead's rebuilt CLI and failed `make check`
format gate remain historical evidence. The first two freezes and
all their results above are retained.

### Intake and implementation

I read the full iteration06, current slice plan and ledger, complete
native/JS use-only subject paths and normal inference/projection
helpers, and changed tests. I read both `inline*.lykn` generators,
all two prelude-bearing and four minimal input bodies, the archived
`inline.log` and `inline-pairs.log`, and the minimal pair scorer.
The lead's frozen inputs remain unchanged. Historical results show
the valid skipped inline constructor was rejected on all routes.

Native use-only Match now invokes ordinary subject inference on
scratch flow, discarding speculative diagnostics and restoring
flow, function slots, trusted formals and runtime-assertion records.
The normal use walk owns the actual diagnostics. Only a complete
checked subject supplies the existing arm projector. JS uses
ordinary expression/monomorphic subject inference on copied facts,
with guard-local call tracking to avoid repeating proved calls.
A failed speculative proof supplies no payload fact and does not
suppress the subsequent use check. Both preserve unknown and
invalidated subject conservatism. No new match coverage, generic
expansion or arithmetic inference was added.

The existing native and JS test homes now cover number and string
inline subjects under both selections, with and without the unused
prelude. The earlier named-payload, guard, finite and unrelated
admission tests remain. The final source was formatted before the
final CLI build, including test edits.

### Final-source proof

All commands ran in the task worktree with the task-local XDG/Deno
directories recorded above. Logs are under `target/p21-cc/s02e`.

* `rustfmt --edition 2024 crates/lykn-lang/src/analysis/parametric_construction.rs`
  and `cargo fmt --all -- --check` completed successfully.
  `fmt-c4r.log` is the final check. The preceding format failure
  belongs to the lead's second-freeze gate.
* `make refresh-embedded-compiler` exited 0, followed by
  `cargo build --release -p lykn-cli` and `target/release/lykn build`,
  both exit 0. See `refresh-c4r.log`, `build-c4r.log` and
  `stage-c4r.log`. No product edits followed this build.
* `cargo test -p lykn-lang parametric_construction -- --nocapture`
  exited 0 with 87 library tests passed in `native-c4r-final.log`.
  The five-file Deno test invocation above exited 0 with 70 passed
  in `js-c4r-final.log`.
* Surface `observe-c4r.lykn` was compiled with the final task CLI
  and executed against the fresh staged compiler. It produced
  `c4r-final` observations with one native check per source and
  four routes. The command exited 0 in `observe-c4r.log`.
  The Surface scorers all exited 0.

| Population | Final result | Log |
| --- | --- | --- |
| Baseline | 20 executions, 80 rejections, 100 routes/25 checks, zero misses | `score-c4r.log` |
| Contrast | 80 executions, 80 rejections, 160 routes/40 checks, zero misses | `score-c4r.log` |
| Ordered | 58 met, two prior JS grouped-scalar limitations, 60 routes/15 checks | `score-order-c4r.log` |
| Admission and shapes | 48/12 and 56/14 routes/checks, zero failures | `score-preservation-c4r.log` |
| Match and payload | 40 executions, 32 rejections, 72 routes/18 checks | `score-match-c4r.log` |
| Guards | 8 executions, 24 rejections, 32 routes/eight checks | `score-guards-c4r.log` |
| Scope | 4 executions, 28 rejections, 32 routes/eight checks | `score-scope-c4r.log` |
| Inline pairs | 8 executions, 8 rejections, 16 routes/four checks | `score-inline-c4r.log` |
| Inline prelude | 8 executions, 8 routes/two checks | `score-inline-c4r.log` |

Checked and stripped lesson compilation and execution exited 0 and
printed `[42,42,"42 g"]` in the corresponding
`lesson-c4r-checked.log` and `lesson-c4r-stripped.log`. JS lesson
execution is covered by the focused test. The quote runtime
ReferenceError remains separately scored as before.

| Frozen identity | SHA-256 |
| --- | --- |
| Native source | ef715b2a306ef3d04df6062c4e9ba4ad316d2a591c4c45ebd9637a405e726b41 |
| Raw, embedded and staged JS | 8bce5b7fc700b8c02d6fb8b66b82040508a8cfc5aabb67b3f4874bd3eb6e4fb3 |
| JS test | 016de65457f3bbb395fc08a8e344798b0a2ce76ef97b7c977bb80dc1aaff3654 |
| Task CLI | 343a699ae724a54fdd29ead7cc5c732761fbdb785487068f55b2663bc6e4a67a |
| Binary Git diff | a6b0486fe28f5bce54d700ff50f448e6e667820333d3923e8e2ffadec78b4e23 |

`git diff --check` exited 0. The same four dirty paths remain.
All CC source, formatting, Cargo, build, staging and replay commands
had exited before the third freeze was returned. No background
sessions were launched. Only this report was edited afterward.
No Git mutation or release/Book write was made.

| Row | Proposed disposition |
| --- | --- |
| MC-01 | proposed-done, baseline 100 routes and 25 native checks |
| MC-02 | proposed-done, baseline and contrast expected executions/rejections met |
| MC-03 | proposed-done, lexical, guard, finite and inline controls met, with the two grouped-scalar JS limitations retained |
| MC-04 | open, independent CDC disposition and lead full/size/1,560/committed citation and source pin and composition gates remain |

The result remains CC proposed-done for the focused rows. No final
closure or lead gate is claimed. The correction restores existing
subject proof for the bounded exact-use path.
