# CC execution record — Arc05/S01

Date: 2026-12-12  
Assignment: `cc-prompt.md`, initial issue 2026-12-12  
Source candidate: `/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`, branch `codex/book-cli-plugins`, baseline `f55da0e86068ce1aa27581fe1199b68258e64f3f`  
Frozen language input: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, `release/0.6.x` at `08a20a1aa6da782d01c17244377a4d8a60f3e698`; `bin/lykn` version `0.6.0`, SHA-256 `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`; Deno `2.9.6`.

This is CC's attested execution record, not CDC acceptance. The requested CC configuration was `gpt-6-luna/high`, no fallback. This context cannot attest the backend model/configuration; no backend report was exposed to record.

## Intake and chronology

| Required material | Extent loaded |
|---|---|
| Issued `cc-prompt.md`, sibling `slice-plan.md`, S01 `ledger.md` | Full text. The prompt and resolved recipe governed this pass. |
| Planning `AGENTS.md`, `project08-cli-plugins/AGENTS.md`; Project08 plan and ledger | Full applicable guidance and records. Project plan sections: Book arc requirements, Arc roadmap, latest Arc05 authority/current preflight addendum. |
| Arc05 parent plan | All sections. |
| Collaboration framework and planning methods | `collaboration-framework/SKILL.md` and PM guides README, 01 scales, 02 canonical, 03 top-down; `engineering-methods` guide 01 applicable subsections and guide 07 prompt-authoring; work-verification 01/02/03/05 and testing 03. |
| Lykn authoring guidance | `L/skills/lykn/SKILL.md` full; `L/docs/guides/09-anti-patterns.md` full; philosophy preamble and three principles; CLI guide intro/ID00 create and ID04f–j; documentation guide 11 full; type-discipline IDs 01/02 and core-idioms IDs 05/07. |
| Book and Arc16 context | Book `AGENTS.md`, writer-guide `AGENTS.md` and authoring guide full; current book CLI chapter, chapter30 opening/README/closing, Makefile, `book.toml`, chapter30 SUMMARY block; Arc16 selected current status/capability/dependencies/verification/out-of-scope sections; backlog README full. |
| Generated-plugin sources | Full generated consumer README, bundled generator README, generated module/CLI/tests/project/package metadata and greeting asset; provider and consumer example READMEs. |
| Required live data | Book, planning, and language worktree branch/head/status; frozen CLI and Deno versions; generated provider's authored file inventory, workspace/package metadata, and four starter tests. |

Chronology matters: the written Lykn skill was read before editing. I read generated-plugin README/template materials before completing the full `09-anti-patterns.md` read, contrary to the requested read order. The full anti-pattern guide was read before chapter source edits. The contract readback below was recorded after the draft, not before dependent edits. I do not claim pre-edit readback compliance or invent a receipt. No contradiction was found that required source or scope changes. The assigned recipe remained bounded to accepted release 0.6.x. No helper was authored, so conditional helper-reading triggers did not apply.

## Contract readback

The task is a general-book authoring increment in the single assigned chapter, with the language source frozen and read-only. Keep the useful existing CLI workflows, explain the plugin host accurately, and teach a fresh generated provider and independent consumer through public project commands. Provider owns source/package/build/lock; consumer owns registration, command name and the entire runtime-grant vector. Metadata-only root help/list must remain distinct from provider-tail help/execution. Show typed pure library source and named exports, CLI and tests, descriptor/assets, ordinary build/test/dist and normal public activation. Preserve exact argument boundaries, five context fields, inherited I/O/numeric exit, build trust boundary, no implicit grants or stale fallback, failure behavior, core-name protection and process-supervision limits. Use exact narrow grants and no runtime broadening. Package sharing is optional and local development requires no registry; package preparation uses real generated lock/cache state. Credit and link the verified Cargo, Rebar3 and GitHub CLI inspirations without claiming Lykn inherits their different lookup/hooks. Keep the Deno 2.9.6 comma-path limitation precise and do not add a workaround. No product-specific motivating music tool, implementation change, builder/script edit, publication, propagation, merge or push is authorized.

The chapter was appended to the existing CLI page, with `plugin` added to its command table. It includes the simple literal `test-plugin` recipe, complete consumer registration, greeting/inspect commands and documented failure controls. It does not create a new page, so SUMMARY/navigation source did not need modification. It adds general examples only.

## Actual workflow and command evidence

Disposable workflow root: `/private/tmp/p08-arc05-s01/` (not part of either repository).

Using the absolute frozen 0.6.0 `bin/lykn`, I generated `test-plugin`, inspected the generated files and actual package/workspace configuration, built it, ran its four generated tests, and staged it with `lykn dist`. Build and dist succeeded. Test result: **4 passed, 0 failed**. The generated provider lock was produced by the real test flow and inspected; it pins the actual `@lykn/testing` graph. The staged package configuration, public exports, plugin descriptor, compiled CLI and copied `templates/greeting.txt` were inspected. No lock or compiled output was hand-authored.

I ran the generated source CLI with only the template-directory read grant; it printed `test-plugin: Hello, Ada!`. Then I used the chapter's independent consumer registration and public `lykn` commands. `lykn plugin list` and `lykn --help` displayed the registration. `lykn test-plugin test-command Ada` printed exactly `test-plugin: Hello, Ada!`. Inspect with `""`, `"two words"`, and `"λ"` preserved the empty, spaced, and Unicode arguments and displayed the five context fields. A nested-cwd invocation retained the consumer root in `projectRoot` and reported the nested directory in `invocationCwd`. Provider-tail `lykn test-plugin --help` executed the provider.

Negative and isolation controls:

- A separate fresh provider with no build output was registered. Root `lykn plugin list` and `lykn --help` succeeded and left its `target/` absent.
- Unknown child command on the same public route returned exit **2**.
- Removing the scoped asset-read grant caused that same public greeting command to fail with a permission denial on `greeting.txt` (exit **1**); valid registration was restored afterward.
- Re-running create against an existing `test-plugin` destination refused with exit **1**. `cmp` of the saved original `mod.lykn` returned **0**, so the existing authored source was unchanged.

No broader grants, dirty bypass, private test registration, or alternate builder were used. These are CC observations; CDC must independently replay the literal chapter workflow before acceptance.

## Documentation checks and held gates

| Check | Result |
|---|---|
| Affected chapter: frozen `bin/lykn test --docs src/part6/chapter30/4-lykn-cli.md --fence lisp` from book root | Exit **0**; 1 file, 1 selected block, 1 passed, 0 failed. |
| Whole book: frozen `bin/lykn test --docs src --fence lisp` from book root | Exit **0**. Complete population: **178 files, 429 blocks, 19 skipped; 429 passed, 0 failed**. Log: `/private/tmp/p08-arc05-s01/whole-book-docs.log`. No first failure or pre-selection failure was reported. This is the current whole-book denominator, not historical Arc16's 428. |
| `git diff --check` in book worktree | Exit **0**. |
| Normal `mdbook build -d book` and `make test-build` | **Not run; held.** Existing builder invokes Python and no exact Operator disposition has arrived. Existing builder hash: `d89b7656dde17049ba4fc512281b17d8a7188389fb428d3062db20fff9ace520`; regression script hash: `7877fe5df31b3147639c050eef1094eb55b5435b274e843ac66a44d087a40be2`. Neither script was run, changed, copied, or bypassed. No HTML-only build or substitute builder was used. |

Because rendering is held, HTML/EPUB output, rendered subsection anchors, cross-page links and previous/next navigation are not verified. Markdown documentation success does not substitute for those checks. Frozen source and the book task branch remain separate; no language source was edited or rebuilt by CC.

## Primary inspiration references checked

- Cargo custom subcommands: <https://doc.rust-lang.org/cargo/reference/external-tools.html#custom-subcommands>
- Rebar3 project plugins and hooks: <https://rebar3.org/docs/configuration/plugins/>; plugin tutorial: <https://rebar3.org/docs/tutorials/building_plugins/>
- GitHub CLI extensions: <https://cli.github.com/manual/gh_extension>; starter: <https://cli.github.com/manual/gh_extension_create>
- Immutable accepted-08 CLI guide and examples are linked in the chapter at commit `08a20a1aa6da782d01c17244377a4d8a60f3e698`.

## Scope and status by opening ledger row

| Row | CC proposed status | Evidence / remaining disposition |
|---|---|---|
| S01-01 | Attested | Existing core workflows preserved; plugin command table and credited host/inspiration explanation added. Primary pages checked. CDC reviews current help, prose and links. |
| S01-02 | Attested | Chapter describes discovery, provider kind, naming, help/execution, argv/context and process contract; generated consumer/list/help/inspect/nested-cwd/unknown-child observations above. CDC compares against accepted-08 guide. |
| S01-03 | Attested | Literal generated child built/tested/dist; four tests passed; source, package exports, descriptor and asset inspected; direct source CLI produced expected greeting. CDC reviews authoring clarity and replays. |
| S01-04 | Attested | Separate consumer public registration executed and emitted exact greeting; stage payload inspected. CDC must execute from committed chapter text. |
| S01-05 | Attested | Sharing/prepare/link lifecycle prose tied to guide and actual generated state; unknown-child, missing-grant and existing-destination controls passed; comma-path limit retained. CDC independently assesses detail and limitations. |
| S01-06 | Attested | Affected fence and whole-book documentation gate passed with full counts above. CDC verifies the recorded command/population and routes any newly found issue. |
| S01-07 | Blocked | Python disposition pending. Normal HTML/EPUB and regression gate plus rendered review remain unrun. |
| S01-08 | Attested for CC scope, commit pending | At handoff only `src/part6/chapter30/4-lykn-cli.md` is modified on the dedicated task branch. No frozen source/builder changes or forbidden product name. Root owns scoped commit transport and trailers; do not mark committed until receipt. |
| S01-09 | Open | This artifact provides CC's proposed row disposition and inventory. CDC must independently review, record canonical close/ledger and retrospective, and route any findings. No acceptance or slice close is claimed. |

## Artifact inventory, proposed transport, and stop

Repository candidate file: `src/part6/chapter30/4-lykn-cli.md` (**only book source file**, +228 lines). CC record: this `artifacts/execution.md`. Need-driven disposable log: `/private/tmp/p08-arc05-s01/whole-book-docs.log`. Generated provider/consumer and evidence fixtures remain under `/private/tmp/p08-arc05-s01/`; generated build output was removed from the book worktree after the documentation gate. No repository-local helper or script was created.

Proposed local commit message: `Document plugin authoring and activation`. Root should use an explicit `git commit --only` for `src/part6/chapter30/4-lykn-cli.md` and the required contiguous co-author trailers. No commit has been made by CC and no independent acceptance is claimed.

CC returns the exclusive book source/build-output lease to CDC/root now. Candidate is ready for scoped commit transport and independent correction/review. Python-dependent rendering remains held for the recorded Operator disposition; all other CC-authorized work is complete.

## Correction01 pre-edit intake and contract readback — 2026-12-12

This is a new, current-pass receipt. I completed this readback before editing the
chapter or running correction gates. The earlier initial-assignment timing gaps
above remain unchanged: templates/readmes preceded guide09 and the original
readback followed the draft. This receipt does not retroactively repair those
facts. A first grouped read returned truncated output; I recovered the required
content with complete standalone reads/contiguous ranges before recording this
receipt. The writer-guide path shorthand was unresolved until CDC supplied the
exact path `/Users/oubiwann/lab/cnbb/lykn-writers-guide/authoring-guide.md`;
I loaded that file's specified sections and its AGENTS before this receipt.

| Required input | Current-pass loaded extent and state |
|---|---|
| `cc-prompt-iteration01.md`, `slice-plan.md`, S01 `ledger.md`, `cdc-verification.md` | Full files. Read current correction identity, scope, source recipe, four findings, four-done/five-open status, and all row-specific historical evidence. The initial review and subsequent supplementary F04 reopening remain distinct. |
| Book `AGENTS.md`; planning-root `AGENTS.md`; `project08-cli-plugins/AGENTS.md` | Full files. Applied current book fence/contributor conventions, source/planning ownership, Lykn-only new helper policy, no Python, no external actions. |
| Frozen `/0.6.x/skills/lykn/SKILL.md`, then `/0.6.x/docs/guides/09-anti-patterns.md` | Full 868- and 1117-line documents, recovered in contiguous output ranges after an initially truncated read. The source guardrails were completed before reading the current chapter. |
| Frozen `/0.6.x/docs/guides/15-lykn-cli.md` | Full intro and ID00 through line103, plus complete ID04f–j (lines283–614). Checked executable, lykn-project, package, lifecycle, exact prefix/tail, grants and partial-write contracts. |
| Book `src/part6/chapter30/4-lykn-cli.md` | Full current 326-line file, after guide09. No edits had been made at the time of the readback. |
| Arc05 `arc-plan.md` | Current authority, compact preflight, slice breakdown/dependency, and verification/closure sections read (lines1–170). Current result is S02 accepted at988; S01 correction remains distinct; no design freeze or external action. |
| Writers' guide `AGENTS.md`; `authoring-guide.md` | Full AGENTS. Required authoring-guide Substrate, Voice and tone, Structural readability, Code example verification, and Technical accuracy sections read (lines1–279 and 353–480; source locations between were not needed for this prose correction). |
| Autonomous/intake/retention/iteration/close contracts | Autonomous Mode in engineering-methods01 lines326–425; CC intake in07 lines297–430; work-verification05 full; project-management README full; PM03 iteration contract lines202–258; PM04 closing-slice contract full. Applies readback-before-edit, correction evidence retention, preserved prompts, proposed-only CC close and nine-row accounting. |
| S02 close/review/retro prerequisite | S02 `closing-report.md`, `cdc-verification.md`, and `cdc-retrospective.md` read in full. Reconciled S02's accepted native15 and root's normal build/archive as independent prerequisite evidence; no S02 source or native gate will be changed/replayed. The canonical report currently awaits my actual dated review/adoption, per the later explicit CDC handoff; earlier CDC assembly/authorship stays attributed. |
| Prior S01 execution record | Full file. Retained original task evidence, initial process chronology, five-row status, and non-acceptance; correction work adds a separate dated section. |
| Live required data | Book `codex/book-cli-plugins` clean at `98827ddad346d66ee78e2d6f20dcf4e57cd719d4`; no working diff against that baseline. Frozen language `release/0.6.x` clean at `08a20a1aa6da782d01c17244377a4d8a60f3e698`, CLI0.6.0 hash `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`; Deno2.9.6. `src/` has no delta from accepted initial candidate18f to988. CDC's full-input initial review records chapter1 file/1 block/1 pass and whole committed source178 files/429 blocks/19 skipped/429 pass/0 fail; retained as historical baseline, not a fresh correction result. I will derive fresh populations in the assigned gates after editing. Planning worktree is at `e62fd97a315659d5b58b28003fb3a3243a790e5e` with parent-owned Arc/S02 close updates; my permitted writes remain only this S01 execution record and, under the later explicit duty, S01/S02 closing reports. |

### Correction01 contract readback

This formal S01 correction is one of five, against clean accepted book baseline
988, and only `src/part6/chapter30/4-lykn-cli.md` is source-editable. The current
ledger is four done/five open: 01/03/06/08 were independently done on the
initial chapter; 02/04/05/07/09 remain open. The accepted S02 Rust/Make port and
native15 inputs are immutable for this pass; do not execute Python, alter frozen
language08, touch Rust/Make/build/test/theme/workflow files, commit, or build the
book. Root owns scoped book Git transport and the normal network-enabled final
HTML/EPUB rendering after review. The held build and later reader-page review
remain part of 07/closure, not a Markdown-gate substitute.

The guide's three provider kinds must remain sharply distinct. `executable`
names an explicit absolute or consumer-project-relative program and configured
prefix args; Lykn neither searches PATH nor builds it. If that program invokes a
runtime, its flags belong in those configured args and no grant is inferred.
`lykn-project` selects a distinct source root, exact workspace package and
public export, builds that provider workspace with the actual host, and runs
the selected built entry with provider config/lock and consumer runtimeArgs.
`package` selects an exact root JSR pin and public export and runs the compiled
entry only after normal verified cache/lock preparation. These details belong
near the catalogue explanation and require no new executable example.

Apply F01–F04 without rewriting useful existing prose: after provider build/test/
dist, give the reader literal `cd ../consumer` before creating the full
consumer `project.json`; explain all repeated `--runtime-arg=ARG` values
collectively form the full replacement vector (not additive or last-option
wins), preserving that supplying only a read grant omits the previous env grant
and leaves package pin/lock unchanged; state existing destination refusal before
acquisition separately from a later I/O error that reports and retains a partial
new project; do not attach arbitrary-descendant cleanup to the creator behavior.
Keep the earlier foreground-process supervision boundary separate. P01 is
optional: command-table wording already matches actual help, so do not fabricate
a help transcript. Do not mention a music-product use case or imply provider
metadata grants permissions.

The easily missed acceptance constraint is that a prose repair still requires
the fresh literal public reader recipe to work, including the explicit directory
transition; prior intended-workflow evidence is not proof the incomplete text is
usable. I will run the corrected recipe from one fresh disposable root, including
exact four generated tests, staged provider, complete separate consumer
activation, exact greeting/context/cwd, then the changed lisp fence and actual
whole-book docs gate with complete counts/exits plus `git diff --check`. Prior
independent negative controls may be retained only at their original source08
pin and explicitly marked unchanged; do not relabel them fresh. The known source
CLI comma-path limitation remains precise; no permission broadening or workaround.
No helper is needed or authorized.

## Correction01 execution and proposed row return — 2026-12-12

### Four finding dispositions

| CDC finding | Disposition in current chapter delta |
|---|---|
| F04 — provider kinds | Added a concise executable / `lykn-project` / `package` comparison beside catalogue ownership. It states explicit program path and prefix args, no PATH lookup/provider build, consumer-supplied runtime flags; distinct local source root/exact workspace package/public key/build/provider config+lock/consumer `runtimeArgs`; and exact root JSR pin/public export plus verified prepared cache/tool lock and compiled entry. No new executable snippet or unsupported claim. Checked line-by-line against unchanged frozen guide ID-04f–j. |
| F01 — working directory | Added literal `cd ../consumer` immediately after the provider's build/test/dist commands and before the complete consumer `project.json` instructions. The fresh corrected literal route executed that movement; `pwd` returned `/private/tmp/p08-arc05-s01-c01/plugin-work/consumer`, exit0. |
| F02 — permission vector | Replaced the ambiguous repeated-option sentence. All values passed to one link command jointly form the complete replacement vector; they are not additive and last-option-wins does not apply. Kept the read-only example removing a previous env grant and unchanged pin/lock statements. Contract checked against frozen guide ID-04j; no new link runtime probe was required or performed. |
| F03 — partial project | Split destination-acquisition refusal from a later I/O failure after acquisition: existing path remains unchanged/no project is created; subsequent write failure is reported and leaves the partial new project. Removed the unrelated process-descendant cleanup wording from the creator paragraph. The foreground process/descendant supervision boundary remains in the earlier invocation section. Checked against frozen guide ID-00 generator contract and the separate ID-04g process contract; no new failure injection was performed. |
| P01 — optional wording | Simplified the immutable release-guide link label to `CLI guide`; URL remains the exact08 source. The existing command-table row still matches live root help; no help transcript was fabricated. |

### Fresh public reader workflow

Disposable root: `/private/tmp/p08-arc05-s01-c01/`. The only generated child
was `plugin-work/test-plugin`; the complete consumer was a separate
`plugin-work/consumer`. Commands used the absolute frozen executable
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn`; it reported0.6.0.
No helper, private registration, broad permission or edited generated output was
used. The test produced the actual provider `deno.lock`; inspection showed the
source library/CLI/tests, package public exports and static tooling descriptor;
`lykn dist` produced the expected compiled entry, descriptor and declared
greeting asset under the disposable target.

| Direct action / observation | Result |
|---|---|
| Start in empty consumer; `lykn plugin create test-plugin --path ..` | Exit0; created exactly the sibling provider. |
| In provider: `lykn build` | Exit0; `@your-scope/test-plugin built in target/lykn/build/test-plugin/`. |
| In provider: `lykn test` | Exit0; actual generated suite **4 passed, 0 failed**. |
| In provider: `lykn dist` | Exit0; staged `target/lykn/dist/test-plugin/`. |
| Literal `cd ../consumer` from provider root; `pwd` | Exit0; landed at the consumer root, as added in F01. |
| Complete chapter registration; `lykn plugin list`; `lykn --help` | Each exit0; registration and sorted root-help summary visible. |
| `lykn test-plugin test-command Ada` | Exit0; exact output `test-plugin: Hello, Ada!`. Provider build message preceded execution. |
| `lykn test-plugin inspect "" "two words" "λ"` | Exit0; JSON preserved `args:["inspect","","two words","λ"]`; context contained version1, command, consumer `projectRoot`, consumer `invocationCwd`, and actual frozen `lyknExecutable`. |
| `lykn test-plugin --help` | Exit0; provider-tail help was executed and its usage displayed. |
| From consumer `nested/`, `lykn test-plugin inspect nested` | Exit0; JSON retained consumer `projectRoot` and set `invocationCwd` to the nested directory. |
| Direct generated source CLI with only `--no-prompt` and scoped built-template read | Exit0; exact output `test-plugin: Hello, Ada!`. |

The earlier CDC independently reproduced unknown-child exit2, missing scoped
asset grant denial/exit1, existing-destination refusal with source `cmp`0, and
metadata-only help/list with provider build output absent on commit18f. These
controls have not been rerun: provider source, CLI08, dependency state and their
execution conditions are unchanged; the current correction is chapter prose
only. This is retained independent evidence at its original pin, not a fresh
C01 result. Similarly, F02/F03 wording was checked against unchanged accepted
08 reference source; no new executable capability or fault-injection test was
introduced.

### Assigned documentation and source gates

| Check | Actual C01 result |
|---|---|
| Affected chapter, frozen `lykn test --docs src/part6/chapter30/4-lykn-cli.md --fence lisp`, from book root | Exit0; **1 file, 1 block, 0 skipped; 1 passed, 0 failed**. |
| Whole book, frozen `lykn test --docs src --fence lisp`, from book root | Exit0; full captured log has809 lines. `Generated 178 test file(s) with 429 block(s) (19 skipped)` and `429 passed | 0 failed`; no selection failure, test failure, warning or error. The first run's displayed output was truncated by the tool after the complete pass footer; to recover the full output I repeated this same assigned gate with stdout/stderr captured at `/private/tmp/p08-arc05-s01-c01/whole-book-docs.log`, then inspected its complete count/footer and warning/error search. That capture is the retained full result. |
| Book `git diff --check` after source edit | Exit0. Current diff is one allowed chapter, 25 insertions/15 deletions. |
| Planning `git diff --check` | To be recorded after this record and canonical close files are complete; planning contains concurrent CDC-owned S02/arc close updates. |
| Native Rust Make/Cargo15 and normal mdBook HTML/EPUB/ZIP | Not rerun: S02 remains accepted unchanged at988 with independent native15 and root normal-build/archive evidence. Root owns the normal final render of the committed corrected chapter, and CDC owns rendered-page/navigation review afterward. No default DNS route was replayed and no GUI review is claimed. |

Whole-book documentation gate does not establish that corrected prose has been
rendered or visually reviewed. S01-07, the local commit and S01-09 remain open
until root's scoped commit/normal render and CDC's independent final review and
closure. This is CC attestation, not slice acceptance.

### Proposed S01 row walk at source handoff

| Row | CC proposal | Evidence and current remaining owner |
|---|---|---|
| S01-01 | done | Core workflows remain; primary reference and inspiration prose preserved; provider comparison added. CDC may inspect the complete changed chapter. |
| S01-02 | done | Three provider kinds now explicit and checked to frozen ID-04f–j; actual list/help/argv/context/nested-cwd/exit evidence remains independently reproduced at18f. |
| S01-03 | done | Fresh one-child build/test4/dist, generated lock/descriptor/asset inspection and exact direct source greeting above. |
| S01-04 | done | Corrected literal cwd step executed; separate consumer registration and exact public greeting/inspect/tail-help succeeded. |
| S01-05 | done | Collective link-vector and creator partial-output wording corrected to guide; independent negative controls remain applicable at18f, not fresh. |
| S01-06 | done | Fresh affected fence1/1 and whole-book178 files/429 blocks/19 skipped/429 pass/0 fail, both exit0. |
| S01-07 | open | Root must commit these immutable bytes and run the accepted normal network-enabled mdBook route; CDC must inspect final HTML/EPUB page/anchors/navigation. No new render or GUI claim. |
| S01-08 | open at handoff | Working tree is only the assigned chapter on dedicated `codex/book-cli-plugins` at988. Root owns explicit scoped commit/trailers; no CC commit. |
| S01-09 | open | CDC must independently verify current correction evidence, reconcile its record/ledger, complete retrospective and route findings. |

### Scope and artifact inventory

Scope-as-specified: correction01 of general plugin authoring in the existing
CLI page; four findings plus permitted short link-label polish; fresh public
reader recipe and two assigned documentation gates; S02 prerequisite remains
frozen. Scope-as-delivered: exactly25 insertions/15 deletions in
`src/part6/chapter30/4-lykn-cli.md`; no other book source, no frozen language
source, tool, Make, Rust, scripts, tests, lock, manifest, workflow, theme,
image, writer-guide, plan or ledger edits by CC. No silent drop of a correction
finding. No commit or independent acceptance is claimed.

Durable S01 records: this existing `artifacts/execution.md` and the newly
authorized S01 `closing-report.md`. First-class issued prompts remain at slice
root. Disposable evidence: one provider/consumer and generated target files
under `/private/tmp/p08-arc05-s01-c01/`; full docs gate capture at
`/private/tmp/p08-arc05-s01-c01/whole-book-docs.log`. No repository helper or
source-generated artifact was added. Existing S02 source/build records and its
raw final build/archive logs remain unchanged.

At the C01 CC handoff, exact proposed root transport was
`src/part6/chapter30/4-lykn-cli.md` with message
`Complete provider comparison and literal plugin walkthrough`; book HEAD was
then still `98827ddad346d66ee78e2d6f20dcf4e57cd719d4`. Root later preserved
that C01 candidate as `603c15737f2c7cf3355b5b099a22669ef0f9b2b0` before CDC's
independent failed page-order replay.

## Correction02 pre-edit intake and contract readback — 2026-12-12

This record was appended before C02 source mutation. It preserves C01's failed
whole-page composition and the accurate qualification that my isolated direct
author command used the provider root, not the literal page's post-`cd` cwd. The
new C02 packet, current plan/ledger, C01 independent finding, and all336 lines
of the current committed page were loaded in full; prior complete Lykn skill,
guide09, guide15 ID00/04f–j, applicable AGENTS, and writer-guide instructions
remain available from the immediately preceding readback and were not reread.
The C02 prompt's exact writer-guide path is
`/Users/oubiwann/lab/cnbb/lykn-writers-guide/authoring-guide.md`.

Live state before mutation: dedicated book branch `codex/book-cli-plugins`,
clean at root-reported C01 commit
`603c15737f2c7cf3355b5b099a22669ef0f9b2b0`; exact path under correction remains
`src/part6/chapter30/4-lykn-cli.md`. The source is frozen language08 at
`08a20a1aa6da782d01c17244377a4d8a60f3e698`; absolute `bin/lykn` remains0.6.0
with SHA256 `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`.
The accepted S02 source, native15 and normal HTML/EPUB/ZIP gates remain unchanged.

### C02 readback

C01 repaired F02/F03/F04, but its `cd ../consumer` was placed at the end of the
provider build/test/dist block. The later direct source CLI example uses paths
relative to the provider, so the actual literal page ran it in the consumer and
CDC observed exit1, `No such file or directory`. My previous successful source
CLI output came from an explicit provider cwd and is not whole-page proof.

The only C02 source mutation is to remove that command from the first shell
block and put a short explicit move into “Give the consumer the switch”, after
the direct author-check block and immediately before consumer JSON setup. Keep
the same exact command and all existing C01 prose changes. The easily missed
constraint is the order of the page itself: a manually reset workdir or
reordered commands would mask the defect. I will execute the written sequence
from one fresh disposable root in one continuing shell: generator, build/test4/
dist, direct source run while `pwd` is the provider root, moved `cd`, consumer
setup, list/root-help/greeting/inspect/tail-help. Record each actual exit and
both observed directories. Do not replay the unchanged C01 docs gates or S02
native/render gates; retain their original identities. Run only the requested
`git diff --check` for this one-navigation repair. Root owns Git transport and
normal final render; C02 does not establish CDC acceptance or rendered-reader
review.

## Correction02 execution and proposed return — 2026-12-12

### Exact-page-order proof

Disposable root: `/private/tmp/p08-arc05-s01-c02/`. From the root I executed
the chapter's command sequence in one continuing shell, without resetting or
reordering the current directory: create exactly one child; provider build,
test, dist; direct source author check; the moved `cd ../consumer`; write the
complete consumer `project.json`; list/root help/greeting/inspect/provider-tail
help. The frozen absolute0.6.0 binary was used throughout. This directly
addresses CDC's C01 failure instead of treating the separately rooted C01
direct-source command as equivalent.

| Ordered action and observed current directory | Result |
|---|---|
| Begin at fresh root, `mkdir -p plugin-work/consumer`, `cd plugin-work/consumer`, `pwd` | `/private/tmp/p08-arc05-s01-c02/plugin-work/consumer`. |
| `lykn plugin create test-plugin --path ..` | Exit0; exactly one sibling provider created. |
| `cd ../test-plugin`, `pwd`, `lykn build` | Provider root `/private/tmp/p08-arc05-s01-c02/plugin-work/test-plugin`; build exit0. |
| `lykn test` | Exit0; actual starter suite **4 passed, 0 failed**. |
| `lykn dist` | Exit0; staged the provider. |
| `pwd`, direct source `lykn run --no-prompt --allow-read=target/lykn/build/test-plugin/templates packages/test-plugin/cli.lykn test-command Ada` | `pwd` remained the provider root; exact `test-plugin: Hello, Ada!`; exit0. |
| Moved `cd ../consumer`, `pwd` | Exit0; `/private/tmp/p08-arc05-s01-c02/plugin-work/consumer`. |
| Write the chapter's complete consumer registration; `lykn plugin list` | Exit0; registered command displayed. |
| `lykn --help` | Exit0; root help plus registered summary displayed. |
| `lykn test-plugin test-command Ada` | Exit0; provider built and exact `test-plugin: Hello, Ada!` printed. |
| `lykn test-plugin inspect "" "two words" "λ"` | Exit0; JSON preserved the empty, spaced and Unicode tail; context named consumer root and actual executable. |
| `lykn test-plugin --help` | Exit0; provider-tail usage displayed. |
| Overall same-shell command | Exit0. |

This repairs the concrete C01 source-order failure: the authored CLI example is
now executed from the provider while still there, and only afterward does the
same shell move to the sibling consumer. It is CC-attested C02 proof; CDC must
independently review the exact diff/current candidate.

### Retained gates and current row proposal

No lisp fence or Lykn source changed between C01 and C02. Retain C01's actual
affected-chapter result (1 file/1 block/0 skipped,1 passed/0 failed, exit0),
the 178-file/429-block/19-skipped whole-book result (429 passed/0 failed,
exit0; complete log `/private/tmp/p08-arc05-s01-c01/whole-book-docs.log`), and
CDC's independent commit18f whole-book/fence review at their original pins and
dates. Do not relabel any as a C02 execution. S02 native15, normal mdBook,
archive and format review are likewise unchanged accepted prerequisite
evidence, not a fresh C02 run. As assigned, no docs/native/build replay occurred.
The current C02 `git diff --check` from the book root exited0. The required
planning-worktree `git diff --check`, after this execution record and both
authorized close reports were complete, also exited0; this scan included the
concurrent CDC-owned Arc/S02 close edits and reported no whitespace errors.

| Row | CC proposal at C02 handoff | Evidence and next owner |
|---|---|---|
| S01-01 | done | Core CLI and inspiration teaching retained; provider comparison remains from C01. |
| S01-02 | done | Three-kind comparison plus the accepted unchanged08 argv/help/context behavior; independent C01 review accepted this correction. |
| S01-03 | done | Fresh actual provider, tests4/0, dist and now correctly ordered direct source check from provider root. |
| S01-04 | done | Full ordered recipe completes separate consumer registration and public commands; exact greeting and context inspected. |
| S01-05 | done | C01 F02/F03 fixes and unchanged08 negative controls retained at their original pin. |
| S01-06 | done | C01 changed/whole-book docs gates remain same source inputs; full counts/log recorded above, no C02 rerun. |
| S01-07 | open | Root must render the corrected committed bytes through normal mdBook; CDC must inspect final HTML/EPUB chapter, links and navigation. |
| S01-08 | open at handoff | C02 source delta is only the assigned chapter on dedicated branch; root owns scoped commit/trailers, CDC verifies final state. |
| S01-09 | open | CDC must review C02, reconcile all rows/artifacts and complete the retrospective/close. |

### C02 scope, source state and artifacts

Only source change from C01 baseline
`603c15737f2c7cf3355b5b099a22669ef0f9b2b0` is in
`src/part6/chapter30/4-lykn-cli.md`: removed the early `cd`; added the same
command after the direct author-check fence and immediately before complete
consumer JSON setup, with adjacent cwd clarification. Diff is **10 insertions,
3 deletions**. The source worktree was `codex/book-cli-plugins` with only that
file modified when returned. CC made no commit. Proposed root commit message:
`Keep author checks in provider before consumer activation`.

Durable S01 evidence remains in this `artifacts/execution.md`; the authorized
S01 `closing-report.md` will record all nine current rows and pending gates.
Disposable C02 provider/consumer/build/test/dist state is under
`/private/tmp/p08-arc05-s01-c02/`; C01 whole-book full log remains at
`/private/tmp/p08-arc05-s01-c01/whole-book-docs.log`. No new helper or
repository-generated artifact was created. C01's CDC failure, its exact
exit1 diagnostic, and the C01 working-directory qualification above remain
preserved; C02 supersedes the source-order status only, not that history.

CC returns the C02 book source/build lease to CDC/root. No source change,
additional validation or independent acceptance is claimed after this handoff.
