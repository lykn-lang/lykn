# CC evidence — S01 provider testing contract

## Phase 1 intake, 2026-12-17

CC gpt-6-luna/high as assigned. Read initial cc-prompt.md from disk at planning 44716b85f4c024206681f49326f84488ff5fdedc. Source /private/tmp/lykn-p12-a03-source, codex/p12-a03-source, 4bd75e45b7dea4abb7a06ebde0183b8b158ac8c7; Book /private/tmp/lykn-p12-a03-book, codex/p12-a03-book, 51ae10d9b8454d318ef01663be4bca8c68844326. Native branch --show-current, rev-parse HEAD and status --porcelain=v1 matched both pins and empty status; diff --cached --stat empty in both. No product edits, builds, tests, renders, helpers or Git index/ref changes in this phase.

### Text coverage

Read full both product AGENTS.md, initial prompt, slice-plan and ledger, Arc04 arc-plan and ledger, Project12 ledger. Project plan Active Arc04 authority and Outcome and authority through Verification, integration and exit criteria; assessment-and-design Intake assessment DX08, Provider failure excerpt/clean controls and Design direction provider pin/teaching; backlog/full-stack-2026-12-16 README DX08 and handoff Boundaries and evidence. Historical unrelated timelines remain reference-only. Active authority explicitly supersedes historical planning-only limitations for this arc.

At source 4bd75e45 read skills/lykn/SKILL.md, docs/philosophy.md and docs/guides/09-anti-patterns.md in full, recovering elided anti-patterns lines 85–340. Read bundled plugin-create README and templates project.json, package-deno.json, package-mod.lykn.tmpl, package-cli.lykn.tmpl, mod_test.lykn.tmpl, README.md, gitignore in full, plus examples/plugins/create-consumer README/project.json and src/test-compile.lykn and test-resolve.lykn in full. Read docs/guides/15-lykn-cli ID-00 and 16-testing ID-01/02/11–15. Read plugins/scaffold.rs 1–240, plugin_create.rs Fixture/helpers 1–212 and complete core_created_dist_relocates_and_runs_through_public_package_link 1224–1490; command_host/native/test.rs 120–190 and 430–545, test_compiler.rs production 1–180; macro-imports-deno.js findProjectImports, _getMacroCacheDir, resolveRegistryMacroSource and resolveImportMacrosSpecifier definitions, pass0.rs 171–335 and 447–625 with adjacent definitions. Read Makefile fresh-artifacts/check/test/test-publishing/citation targets and both publishing test functions and npm availability checks.

At Book 51ae10d9 read chapter29/7-running-tests.md and book.toml in full, Makefile 1–78, chapter30/4-lykn-cli.md 231–683. Installed skill roots under personal/codex-home/skills: full collaboration-framework, project-management, engineering-methods, work-verification, testing, code-review, agent-coordination, methodology-stewardship, rust-guidelines and javascript-deno-guidelines SKILL.md entrypoints. Routed collaboration-framework/knowledge posture 01–03; project-management guides README and 01–05; engineering-methods 01 roles/shared invariants, Two-Contributor, Autonomous and transitions, full 07 prompt/intake; work-verification 01/02/03/05; testing 01/03; code-review 01; agent-coordination 02; methodology-stewardship 01. Rust-guidelines guides/14-cli-tools/06-testing CLI-34–38. Recovered truncated output by bounded rereads of required passages. Rust generic error/API chapters are conditional on a substantive Rust change, which is outside this assignment.

### Required-data observations

Native grep of template project.json lines 6–7 gives testing=jsr:@lykn/testing@0.5.2 and testing/=jsr:@lykn/testing@0.5.2/. Template mod_test.lykn.tmpl and readiness01/p12-provider/test/mod_test.lykn each have four test definitions at lines 4, 7, 10, 13. The actual names substitute p12-provider for __PLUGIN_NAME__ and end in greeting, default-name greeting, Unicode greeting and empty-name greeting. Read readiness01/p12-provider/project.json, deno.lock, package deno.json and the actual test source. Lock version 5 resolves jsr:@std/assert@* to 1.0.19 and jsr:@std/internal@^1.0.12 to 1.0.14; the assert node depends on internal. workspace.dependencies declares jsr:@lykn/testing@0.5.2. No resolved testing node appears in the runtime jsr object.

Read source target/p12-a04/s01/readiness01/test01.log, test-frozen01.log and provider-route01.log in full. First test compiled one file and ran four named tests, 4 passed/0 failed; frozen cached-only runtime repeat also 4/0. The separately recorded exact Rust route reports 1 passed, 0 failed, 10 filtered, including real create/build/test/dist, relocated public link and denial/recovery. Slice-plan reports native lock cmp0 and immutable JSR comparison; these are prior author witnesses, not newly executed checks. Native shasum -a 256 on readiness01/xdg-cache/lykn/macros/jsr_@lykn_testing@0.5.2/{deno.json,mod.lykn,macros.js} under source target yielded respectively aac4bd09535bbd3d4c24f280b65659c47e1e43376cb92402c35003bf7a4fe4e3, f9dae3a056a0d9473207487b01f416636e6ac86962264dc2bf00c105c984b91e, 646eb94748966f85df167f6057c73051466b66d434343e9d2dc21ed4b72aa20c, matching slice-plan's immutable-source witness. Read all three consumed files. The source-pinned primary comparison is prior author evidence; the hashes above are my direct observation.

### Contract readback

P02/P05 — Keep the exact 0.5.2 aliases and four programs. The host and testing library have independent versions. Template README is included as bytes by scaffold.rs::prepare_resources, so editing it requires rebuilding and checking the fresh generated README. Explain the real four greeting results, with corresponding complete runnable source in Book chapter29 and the ordinary-provider walkthrough in chapter30. Update only the three designated source prose files and two Book files. Preserve the placeholder namespace and source-only creation, exact facade read/write/env scopes, no automatic install, build or publication, and partial-directory failure behavior.

P03 — test_compiler.rs::TestCompiler::new materializes the compiler packages and uses their own packages/lang/deno.json and deno.lock; compile_file runs Deno eval with frozen compiler lock and passes the consumer config to test-compile/test-resolve. Native test.rs compiles before run_deno_test. pass0.rs and macro-imports-deno.js resolve the testing alias through the macro cache or acquisition path. The consumed mod.lykn declares runtime-import jsr:@std/assert and surface-macros macros.js; test and is-equal expand into Deno.test and assertion calls. Runtime lock therefore records assert/internal and may separately declare testing in workspace. Commit the real consumer lock after resolving. Runtime --cached-only/--frozen does not prove all macro-acquisition or compiler subprocesses offline. The historical @std/path fetch failure preceded test execution and supplies no incompatibility verdict.

P04 — Reuse the complete existing exact Rust integration. Its isolated fixture copies the real host, builds the generated child, asserts names and 4/0, relocates staged dist outside ancestry and removes original source, links the matching public package via explicit consumer-owned runtime args, checks tail/context and greetings, denies omitted read and missing asset, restores asset and unlinks to not-prepared. Link/list do not build; no fabricated registry lock or publication. Keep exact existing local-v2 consent/build-policy distinctions in the Book's ordinary-provider lesson, including legacy manual reference limits.

P06 — make check includes docs through test; run the specified focused integration, test-publishing, own five dist packages and committed-HEAD citation check. Both npm test bodies return early when npm absent, so record them SKIP/UNRUN even if Cargo reports a pass. Strict literal PATH and native which npm node absence precede gates. No local npm/Node execution, Python, handwritten JS or other helper language. No Rust/JS/config/program/pin change. Use Lykn for any authored helper logic.

P07/P08 — Each changed Book file must yield nonzero normal lisp fence selection, with immediate actual doctest snapshot. This proves fence compilation; the separate fresh real provider proves four runtime tests. Do not invent aliases, permissions or implicit evaluation to make a fence execute. Run make test-build and the normal HTML/EPUB renderer only after four separate immediate other-actor absence checks for the new literal output/log paths. Inspect actual rendered prose, code, ZIP CRC, href destinations/anchors and navigation. No default build, cleanup, Calibre or human visual acceptance claim.

P01/P09/P10 — This is intake attestation awaiting CDC review and committed phase-two release. After release own source/Book mutations and serialized gates only, preserve attempts and commit only the five allowed paths with both trailers. CDC owns independent review, remote sync/push/CI/publication and planning close/retrospective. No CC planning Git, fetch/rebase/push, registry release, tag, main integration or later release propagation. Source/Book clean as observed at intake; all fresh candidate gates and independent acceptance remain outstanding.

### CDC pre-edit review and release, 2026-12-17

CDC gpt-6.1-sol/high independently reviewed the complete coverage/readback above
against its actual production/template/Book and readiness reads. The embedded
README requirement, four unchanged tests/pin, runtime versus macro/compiler lock
distinction, complete existing route and exact five prose paths match the
inspected sources. No missing binding input or design choice remains for S01.
Native independent HEAD/status/cached-diff checks immediately before this record
confirm SOURCE4bd75e45b7dea4abb7a06ebde0183b8b158ac8c7 and
BOOK51ae10d9b8454d318ef01663be4bca8c68844326 with empty tracked/untracked/index
status in each. Reading preceded all dependent product work; no retroactive
claim or technical acceptance is supplied by this checkpoint.

Once CDC communicates this committed checkpoint's actual SHA, phase2 is released
under the unchanged initial44716b85 assignment. CC exclusively owns source/Book
edits/indexes/builds/ignored outputs until stable yield; CDC will not run competing
product checks. CC may then append its actual attempts here without planning Git.
The renderer still requires its separate immediate FOUR otheractor checks/release.
The real consumer-lock recommendation is reader guidance, not authorization to
commit disposable fixtures or any sixth product path. All P02–P10 gates remain.

## Iteration 01 intake and held attempt

Read cc-prompt-iteration01.md and both affected candidate paragraphs in context. Source 6b53630be82c33a62bfa01905211da8541cacca7 and Book 3175d64dfa818a4ef81c5a9c4335625ec92cabe7 have empty porcelain status and empty cached diffs. The generated README and Book30 overstate acquisition lock ownership. packages/lang/macro-imports-deno.js:133–200 runs deno info --json and separate metadata/file fetches, with await_fetch at 250–256 invoking deno eval without explicit compiler lock flags. crates/lykn-cli/src/test_compiler.rs:70–75,112–120 supplies materialized compiler config and lock with frozen-lockfile=true for the test evaluator. This establishes the evaluator boundary, not a universal statement about ambient acquisition configuration. Correct only the two affected paragraphs after CDC release. Other three prose paths retain the runtime/compiler distinction.

Original candidate make check completed exit 0 in SOURCE/target/p12-a04/s01/cc01/check01.log, including 490 documentation tests passed. Its results belong to 6b53630b/3175d64 only. No further gates or edits started pending review.

## Iteration 02 intake

Read cc-prompt-iteration02.md. The original make check exit 0 at source 6b53630b retains its actual coverage only. Subject to confirming the subsequent diff is confined to the two prose corrections with no executable fence drift, its unchanged executable/config/test coverage applies without repeating it. A fresh make fresh-artifacts, corrected embedded provider, current focused integration, publishing, five packages, citations, both visible unrun npm receipts, real provider and frozen replay, macro/embedded identities, Book fences and normal formats remain required. No current gate or candidate wording is accepted yet. No edits or additional gates started.

### CDC reviewed01+02 pre-edit release

CDC independently read the actual01/02 readbacks and source definitions: nested
info/fetch argument lists do not supply the evaluator's explicit frozen lock;
test_compiler.rs112–120 does. Native independent current HEAD/status/index
checks again confirm exact6b53630be82c33a62bfa01905211da8541cacca7 and
3175d64dfa818a4ef81c5a9c4335625ec92cabe7, all empty. The sole old running
command completed; actual check01.log ends All checks passed/490docs0failed.
No dependent correction preceded this review. On communication of this committed
record's actual SHA, CC is released to the two prose corrections and current
gates under01 as explicitly amended by02. Exclusive product ownership remains
CC; CDC runs no competing product checks. Both issued follow-ups count2/5;
there is one actual semantic wording repair, no budget reset. P01 remains done
for actual initial and follow-up chronology, not technical acceptance.

Old6b fullcheck coverage may support only independently established unchanged
code/config/tests/fences. Corrected embedded README bytes require a new actual
host and real freshly generated output; old/new native-byte equality is neither
expected nor claimed. All other current proof and Book output handshakes remain.

## Corrected candidate and actual gates

After CDC's committed release 22422e02, corrected only the generated README and Book30 wording. Source 6564824fe0a4b95b9efd1928c74c54e3e1f42cc0 and Book c34ff525eae2c8587eefb2ec2a1fa5678fe0154a retain both required trailers. Source diff from 6b53630b and Book diff from 3175d64 are each confined to the one permitted prose paragraph. No executable fences, code, tests, config or pins changed. Thus the 6b source full check remains applicable to unchanged executable coverage. It was not rerun at 6564824f. Overall baseline-to-candidate changes are exactly the three assigned source prose paths and two Book prose paths.

Native restricted PATH which npm node exited 1 with no output. Exact cc02 source/Book evidence and fixture homes were absent including symlinks before creation. Fresh cc02 XDG began empty. Only npm and remote Deno registry caches were copied from cc01, itself copied from readiness01. Registry cache was warm; materialization and macro cache were fresh. No npm or Node was executed.

SOURCE/target/p12-a04/s01/cc02 contains fresh-artifacts01.log (make fresh-artifacts 0), provider-route01.log (exact existing Rust route 1/1, 10 filtered), publishing01.log (make test-publishing 0), dist01.log (bin/lykn dist 0, lang/browser/testing/htmx/consl), citations01.log (make check-cited-paths 0, 64 documents), npm-dry-run01.log and npm-real01.log (each Cargo 0 with explicit SKIP: npm not found on PATH). Both npm bodies remain UNRUN. The route's read denial, missing asset and unprepared command diagnostics are expected negative controls. No pack or publication readiness claim. Old cc01/check01.log records make check 0 at 6b53630b, including 1776 passed/98 steps and 490 documentation passed, zero failed. No full check was run at 6564824f.

Actual fresh host created /private/tmp/lykn-p12-a04-s01-cc02/test-plugin. create01.log, provider-build01.log, provider-test01.log and provider-dist01.log all exit 0. Generated README contains corrected evaluator/acquisition distinction and differs from template only by expected name substitution. Actual project.json retains testing jsr:@lykn/testing@0.5.2 and testing/ jsr:@lykn/testing@0.5.2/. Generated test/mod_test.lykn differs from template only by the expected name substitution. The four names test-plugin: greeting, test-plugin: default-name greeting, test-plugin: Unicode greeting and test-plugin: empty-name greeting all passed. Actual harness saved in provider-test01 and emitted Deno.test/assertEquals with jsr:@std/assert. provider-deno.lock snapshots the real consumer lock before replay. It resolves jsr:@std/assert@* to 1.0.19 and jsr:@std/internal@^1.0.12 to 1.0.14; testing appears in workspace.dependencies, not as a resolved jsr node. provider-frozen01.log records lykn test -- --cached-only --frozen 0, 4 passed/0 failed; native cmp of consumer deno.lock to snapshot returned 0.

Fresh macro-cache deno.json, mod.lykn and macros.js SHA256 respectively aac4bd09535bbd3d4c24f280b65659c47e1e43376cb92402c35003bf7a4fe4e3, f9dae3a056a0d9473207487b01f416636e6ac86962264dc2bf00c105c984b91e and 646eb94748966f85df167f6057c73051466b66d434343e9d2dc21ed4b72aa20c. These match the immutable 0.5.2 primary-byte witness in the intake. Fresh bin/lykn and target/release/lykn both SHA256 fbb9e79f0b2dff7cca0fa64ed3971e7cbdb84a51701a5d67ecfca0386e412d03. After actual host execution the fresh embedded 0.6.0-compiler-split/packages/lang compiler.js, deno.json and deno.lock each compare 0 to current source, SHA256 76f96315e92fd9c48dafee5935a66bbb5ac97928b6acd91c29c7a2fecd954f4b, d5babd2afb670544d35588b81be6bcf44b945d680fa981ddbe9bc8f27added70 and 739f42d4212589d44d2d621943be66739b4ccd9747a3823699f2bdeeb29db728. Frozen replay covers runtime only, with separate evaluator and macro acquisition boundaries.

book-fences01.log records actual normal lisp selection of 1 block in chapter29/7-running-tests.md and 7 in chapter30/4-lykn-cli.md, 8 passed/0 failed/0 skipped. Immediate actual doctest snapshot is BOOK/target/p12-a04/s01/cc02/book-doctest01. These are compilation checks; the separate provider run supplies four runtime assertions. BOOK/target/p12-a04/s01/cc02/test-build01.log records make test-build 0, 15 protocol tests. Tool versions mdbook 0.5.4, mdbook-epub 0.5.4, mdbook-mermaid 0.17.1.

Normal Book make build-mdbook PUBLISH_CONTENT=target/p12-a04/s01/cc02/book01 exited 0 after CDC's four immediate separate native absence checks and release. The exact sibling render01.log records the normal build and the mdbook-mermaid 0.5.0/0.5.4 build-version warning. HTML and EPUB both contain the complete new chapter29 shell and four-test Lisp examples and the corrected chapter30 prose. The actual HTML chapter30 crosslink ../chapter29/7-running-tests.html resolves to the rendered chapter29 page with running-tests and a-generated-providers-four-tests anchors. The same href and destination exist in EPUB. HTML previous/next links point to 6-markdown-testing/8-closing and 3-eslint/5-project-structure respectively; the corresponding destination files exist. EPUB nav.xhtml, toc.ncx and content.opf list both actual chapter paths in the expected order, with adjacent spine entries. unzip -t reports no compressed-data errors. EPUB SHA256 c9450add4a86af8468877c1411a1392bd99ca749dbe228f56818737eed168e7d. No browser or e-reader visual inspection or human edition acceptance is claimed.

The initial Book commit attempt failed on the shared Git index lock under sandbox permissions. The same explicit-path commit succeeded with the authorized narrow filesystem escalation; no additional files were staged. Final product HEAD/status/cached-diff checks are clean at the reported corrected pins. No source/Book push or planning Git mutation by CC.
