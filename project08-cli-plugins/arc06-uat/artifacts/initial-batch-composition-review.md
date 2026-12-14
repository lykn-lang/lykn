# Initial four-slice composition review — preliminary HOLD

2026-12-13. Fresh independent reviewer `/root/arc06_composition_review`, requested OpenAI gpt-6.1-sol/high dispatch supplied by root; backend identity beyond dispatch is not inferred. Implementer is the separate Luna/high CC context. This review has made no implementation repair, source/index edit or Git commit. CDC owns canonical plans/ledgers and will commit this reviewer-authored record with attribution.

**SOURCE PHASE: HOLD for F01. BOOK + LATEST LINUX + FINAL AFFECTED REVIEW PENDING.** This is an initial-four-slice composition review, not rolling Arc06 UAT closure or Project08 acceptance. All37 children (10+9+9+9) and all nine arc rows remain canonically open. No CI/push/merge/publication/release authority is exercised.

## Exact input and ownership

Actual clean source: dedicated attached `codex/cli-plugin-onboarding` at dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18, tree81254a23340be1dc9a00edee412b7dbd60c4c57e. Accepted binary independently rehashed before copying, SHA25665e405759d1ffb1fac413882f1fecbb7c32b7b1b1cc5ee5a83135c92c38e0abc; immutable own copy under `/private/tmp/initial-batch-composition.3onQCg/lykn`. Observed Rust1.97.0, Deno2.9.6, Mac arm64. Book initial read-only clean input ee850eab/tree13c84184 is not an S04 candidate verdict. Planning S04 issue65cfb89c and S03 local review32d41d16 are evidence inputs, not inherited composition acceptance.

Root formally transferred source BUILD/output-only lease after CDC source checks; this reviewer used no cargo/make or source build outputs. On confirmed F01 the lease was explicitly returned to root/CDC, with source still clean dc121515/tree81254a23 and no active source session. Subsequent consumer controls use the pinned copy and owned temporary state. Book authoring/build lease was never held by this reviewer.

## F01 — correctness-grade: registry metadata grants bypass the consumer filesystem-root admission check

At `crates/lykn-cli/src/plugins/package.rs:329`, registry add sends only consumer `explicit_runtime_args` through `validate_explicit_runtime_args_for_registry`. Lines336–340 append the selected declaration's `capability_runtime_args` directly to the generated registration. In contrast, local add at `plugins/onboarding.rs:587` sends that exact vector through `validate_explicit_runtime_args` before registration.

The omitted shared check is material: onboarding.rs1042–1065 resolves existing read/write scopes against the consumer root and rejects a scope that canonicalizes to `/`. V2 metadata grammar at config.rs300–340 is lexical, so a valid consumer-relative token such as `root-scope` is admitted even when that consumer path is an existing symlink to `/`. The downstream host's `plugins.rs:561` normalization parses permitted flags; it does not restore this filesystem-root admission check. Therefore this registry producer omits a binding installation predicate that the local producer applies. Explicit declaration consent is necessary but does not waive the root refusal.

Binding basis: S03 schema-contract's existing-target/lexical filesystem-root refusal and “All generated grants still pass current bounded validation”; root and CDC explicitly confirmed that both installation routes are covered. This is an original-contract defect, not a proposed confinement expansion.

Independent owned local controls using pinned65e405 establish predicate behavior: exact read and write grants to `root-scope -> /` each return2 with filesystem-root diagnostic, while read to `healthy-scope -> config` returns0 as a preview. Consumer manifest/tool-lock byte comparisons return0 after all controls. No provider was run with either root scope.

Evidence limit: registry-v2 rejection was not reproduced by forging a verified cache or pretending a staged fixture was public. The existing native staged registry-v2 test at package.rs2463–2568 covers only an ENV capability. The concrete registry finding rests on the inspected producer/validator/downstream source path; the next bounded CC correction can demonstrate failing-before/passing-after read/write root-symlink tests through the existing `FixtureRegistry`/`add_registry_with` harness. No claim is made about actual public-v2 availability, registry root activation, or runtime access breadth. Root accepted this source-grounded finding and routed it to CDC for preserved S03 correction02 under the original budget; S04 edits are held.

## Fresh composition observations at held dc121515

Own normal public operations produced a source-only generated v2 provider; build0, generated test4/4 after authorized dependency-fetch retry, dist0. A separate consumer installed the actual immutable public v1 `jsr:@lykn/plugin-fixture@0.1.0` via ordinary `plugin add`, received its generated import/catalogue/tool lock, and invoked `fixture-tool Ada`0 with `Hello, Ada!`. The same consumer then added the separate generated local provider as `local-greeter`0 and invoked `test-command Ada`0 with its distinctive package prefix. Thus both provider kinds worked in one consumer at the held input without manually authored host registration.

Initial no-network attempts are retained as failures (provider test1; public add2/DNS). Their successful authorized retries are distinct. The first saved public prestate is empty caches/absent target/tool lock, but no cold-success label is assigned to the later retry without a second saved immediately preceding prestate. These checks do not overcome F01 or constitute a final source/platform verdict.

## Remaining composition work and canonical reconciliation

| Rows | Current review disposition |
|---|---|
| S01 ten; S02 nine; S03 nine | Canonically OPEN. Independent local child reviews are inputs. Fresh both-provider workflow observed; F01 requires affected repaired-source review, retaining original exact evidence identities. Full row applicability reconciliation is still in progress. |
| S04 nine / A06-04 | OPEN; exact book candidate, native tests/whole-book lisp doctest population, HTML/EPUB and root's reader observation await handoff. No mutable draft accepted. |
| A06-01/02/03 | OPEN; child LOCAL PASS is not latest-platform/canonical close. F01 affects S03 policy and registry composition. |
| A06-05 | Partial fresh both-provider consumer proof at dc121515; repeat/no-op and final-source qualification pending. |
| A06-06 | HOLD F01; latest unchanged Linux full gate and final affected source review pending. Historical Ubuntu08/Mac receipts do not prove changed-source Linux. |
| A06-07 | PENDING code/help/reference/book agreement at exact final inputs. |
| A06-09 | PENDING final composition and all-child/nine-row reconciliation; this report is not arc closure. |
| A06-08 / P08-11 | Remain Duncan's separate explicit rolling-UAT close/project-acceptance choices. No reviewer substitute. |

Retain the accepted boundaries: exact i64/u64 consumer editing with decimal/exponent/-0/out-of-range refusal; rebuild responsibility without source freshness stamp; no cross-file crash atomicity/general cache-concurrency or Windows parity claim; catalogue/context/tool-lock remain1; public v1 versus local/staged v2 distinct; public JS compiler emission uses the same Rust lifecycle host, not a second JS host or universal compiler parity. Untouched release08, divergent remote99 and bookmain are not integration inputs.

## Receipts

Phase1 bundle is `initial-batch-composition-source01-receipts.tar.gz` in this directory, SHA256 `f938a1e2eb5fadf21268f08c98f125558a0baf86dd4d3f95c060e28c7e73f63b`. It contains raw stdout/stderr, actual argv/cwd/env/exits and cache provenance in COMMANDS.md, generated metadata and pre-control manifest/tool-lock snapshots, binary hash and exact numbered source snapshots. No binary, Deno/package cache or credential is included. All observations above are reviewer-produced except explicitly identified child evidence.

## Dated qualification after preliminary checkpoint96e52b03

2026-12-13: source01 COMMANDS.md's statement that numbered source snapshots were copied “before build lease return” is a timing error. They were captured after explicit lease return, while source remained dc121515/clean and before any new CC source lease. Four fresh native `git show dc121515:PATH | nl -ba | cmp - SNAPSHOT` comparisons each exit0 for package.rs, onboarding.rs, config.rs and plugins.rs. Exact argv/cwd/exits and empty comparison outputs are retained in the separate source02 receipts; source01 archive remains unchanged. This qualifies the timing sentence without changing source provenance, F01 or the HOLD verdict.

F01 severity in the code-audit vocabulary is **High**: a correctness risk under realistic consumer filesystem state. “Correctness-grade” above names its ledger significance. It is an installation-admission inconsistency; runtime breadth remains unclaimed.

The source02 receipt bundle is `initial-batch-composition-source02-receipts.tar.gz`, SHA256 `585328ed2af85612c9bd0f13a55a88d1f86a84f50d80a6e5a324fafeef734802`.

## F02 — Medium: shipped v2 authoring reference omits the strict schema/resource bounds

2026-12-13, immutable dc121515. `docs/guides/15-lykn-cli.md:592–622` provides a sample declaration and high-level capability categories. It does not specify the accepted command/capability counts, name/summary/resource limits, optional-but-present-null refusal, unknown/duplicate declaration rules, complete resource grammar or filesystem-root restriction. The implementation enforces those rules in config.rs75–128/139–207/300–373 and the host predicate noted in F01. A provider author following the shipped reference has no complete source-owned contract for determining whether their installation metadata will be admitted.

This is bounded reference completeness, not a new schema choice. The original S03 prompt requires exact schema/compatibility/strictness guidance and S03-08/A06-07 require code/reference agreement; S04's preserved clarification explicitly leaves the full strict bounds in the source guide/reference. The complete contract currently exists only in planning `schema-contract.md`. An immutable whole-source documentation/example/bundled-reference query found no alternative complete shipped v2 reference; the bundled README's128-byte starter hint is only that renderer boundary. CDC confirmed no shipped reference was missed and routed a dated documentation addendum into current correction02 without iteration reset or schema expansion.

Required disposition: document the already-approved strict v1/v2 fields, presence/default/unknown/duplicate behavior and exact v2-only text/count/path/env/net bounds at the existing source reference home; retain existing selector/consent semantics and distinguish source metadata from descriptor required fields. Keep metadata-only limits out of legacy/manual/runtime/`--as` input claims. This finding affects S03-08/A06-07; it is not a runtime implementation finding or permission to widen the schema.

Raw immutable guide and native query are retained under source03 receipts, to be bundled with subsequent affected review. No source edit was made by this reviewer. Preliminary HOLD remains; source01 and checkpoint96e52b03 remain intact.

## Final integrated local composition — PASS; latest Linux pending

2026-12-13. Sole fresh final reviewer `/root/arc06_final_review`, requested
OpenAI gpt-6.1-sol/high; implementer
`/root/cdc_arc06_finish/cc_final_integration`, requested gpt-6-luna/high.
These are dispatch identities, not independently observed backend identities.
CDC `/root/cdc_arc06_finish` owns canonical planning and commits this attributed
record. This reviewer made no product/book repair, source/index edit or commit.
The earlier HOLD and its receipts remain historical. F01/F02 are resolved by
the accepted S05 change; they are not erased or retrospectively absent.

**Local composition is accepted at source
14141fd4ca44a14d3f57c00710606152a2410b27, tree
c00f75c0e9025ee9652f4380b4ba57574909e09e. Actual latest-source Ubuntu proof
remains required before the 28 S01–03 rows can close.** Book content remains
c29c39c05633f19b710d1a1cb312f217e6299a8d/tree
9510c59625530834c21d5706a606db625a4985a0. No integration, remote CI/push,
publication, rolling-UAT close or project acceptance is claimed here.

### Intake, preservation and source judgment

I loaded the complete final assignment and intake correction01; current arc
assignment, authority, baseline, safety, A06-UAT-01 and closing-boundary sections;
all nine arc criteria; the complete sequencing amendment and earlier composition
record; current S01–03 verdicts, their complete 10/9/9 local row walks and
canonical criterion tables; S05's complete sole PASS and S04's final setup,
gates and nine-row disposition. Required source/book instructions, the Lykn
wayfinder through Document Selection Guide, full philosophy, plugin reference
sections and full book CLI chapter were read. Truncated book output was recovered
with explicit contiguous reads. Installed collaboration-framework3.2 Codex/
Autonomous/intake guidance, prompt intake/readiness, code-review method, testing
discipline/validation gates and relevant Rust ownership/error anti-patterns
informed this review. This is bounded composition review, not a new repository
audit or a repeat reading of the 14,846-line historical patch series.

Data-query coverage is separate: native Git confirmed all 27 patch-equivalent
and 12 new feature commits. I inspected all twelve transported identities,
parents, raw bodies, adjacent trailers and `-x` provenance against the original
ordered list. First transport66499807 has release8a9 as parent and includes the
required new onboarding/test files. All twelve remain ancestors of141; their
complete old/new mapping is in [the execution record](final-integration-execution.md).
Native range-diff and complete final changed-path/diff checks establish the
38 authorized feature paths and the deliberate overlap adaptations. An explicit
feature362→candidate query over the other32 feature files returned no differences.
The complete release→candidate path list shows no change to unrelated release
compiler, source-module tests or workflows. Native final diff-check exited0.

I read the full actual overlap differences and their relevant functions/tests.
The final tree retains release source-module resolution/collision inventory,
deepest nested-member ownership and standalone source-import refusal; test
syntax preflight remains per-expression while `TestCompiler` supplies the
embedded current JS compiler for external projects. The local compiler route
remains distinct. Static candidate and selected-installation admission both
derive the selected member's nested inventory; borrowed package iteration and
explicitly owned return-field clones preserve ownership without cloning the
workspace. Embedded extraction acquires `File::lock` before readiness and holds
it through refresh, retaining the 16-worker test alongside exact metadata-byte
freshness. Plugin-create retains Unix separate-process `cp`, `NO_COLOR` and
`FORCE_COLOR` handling, and the genuine pre-add/output-byte oracles. README,
source-import prose and full strict v2 reference are preserved. No suppression,
weakened assertion, schema expansion or unrelated repair was introduced.

Failed transport211 and old941/eaf remain preserved on their separate refs.
I independently found separated co-author trailers in941; the root-directed
v2 commit141 has adjacent trailers and parentf091. Native eaf→141 diff is empty,
and its exact tree is c00f75c0. The only941→eaf source change was rustfmt's
single-line call layout. The corrected execution record9083eca3 now names the
actual941 hash; its earlier transcription is explicitly qualified. These are
resolved transport/evidence issues, not passing product tests.

### Actual gates and independent affected proof

CC's [first Mac raw](final-integration-make-check.raw) is a partial RED:
release build and Clippy passed, rustfmt failed, and no product test target ran.
It is excluded from passing evidence. I inspected the corrected candidate's
[full Mac raw](final-integration-make-check-retry.raw): normal cleanup/release
build, Clippy, formatting, syntax and source lint197; complete Rust target
results including109/259/1257 unit populations, plugin-create11/add15/package1/
package-dist9/scaffold2/source-module10, bridge and all four embedded tests;
main Lykn/JS1660 passed across73 steps; docs482 passed,15 skips; final
`All checks passed`. This is inspected author execution at141, native0,
ordinary unset cache environment, not my own second full run or a cold claim.

I read all811 lines of CC's [actual-book raw](final-integration-book-doctest.raw).
From the actual book cwd, the new checkout-resident binary ran
`test --docs src --fence lisp`:178 generated files,431 blocks,19 skips,
431 passed/0 failed, native0; the affected chapter's three blocks passed.
Zero-test generated files are exclusions, not additional proof. The before/
after executable hash in the author record and my independent pre/post hashes
are identical:
`0a78dfa9c84fddc3384ce187927940111259db402306a2e241ef399386bcc27a`.
The executable remained in its real checkout ancestry; no copied-binary,
manifest/config/cwd substitution or DWRT zero-test result was used. S04's
unchanged native15/HTML/EPUB/root-reader acceptance retains its original
identity. I did not repeat those gates or reopen S04.

My actual platform was Darwin24.6 arm64, Rust1.97.0, Deno2.9.6. From the
candidate checkout I independently ran the following native commands, each
prefixed with `env DENO_DIR=/private/tmp/arc06-final-review.KTPUOz/deno
XDG_CACHE_HOME=/private/tmp/arc06-final-review.KTPUOz/xdg`. These began as
owned empty roots and were reused; this is not a blanket cold-test claim.

| Actual argv after environment prefix | Native exit and selected population |
|---|---|
| `cargo test --locked --all-features -p lykn-cli --bin lykn plugins::package::tests -- --nocapture` |0;20 passed/0 failed/0 ignored,239 filtered. Includes S05's four root negatives/twelve healthy cases, exact consent, marker positive control, integrity/policy and commit-failure tests. These inner cases are not additional selected tests. |
| `cargo test --locked --all-features -p lykn-cli --test plugins_add -- --nocapture` |0;15 passed/0 failed/0 ignored,0 filtered. Actual public local processes cover editor/refusal bytes, selection, unbuilt/existing behavior, four-category grants/denials and malformed selected/unselected metadata. |
| `cargo test --locked --all-features -p lykn-cli --test source_module_imports -- --nocapture` |0;10 passed/0 failed/0 ignored,0 filtered, including nested ownership, warm failures and staged runnable graph. |
| `cargo test --locked --all-features -p lykn-cli --test plugin_create public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host -- --exact --nocapture` |0;1 passed/0 failed/0 ignored,10 filtered. Current JS/native emission, actual host invocation, source/assets/context/status and pre-add/runtime bytes. |
| `cargo test --locked --all-features -p lykn-cli --bin lykn test_compiler::tests -- --nocapture` |0;1 passed/0 failed/0 ignored,258 filtered; actual special file URLs, user config/map resolution and clean errors. |
| `cargo test --locked --all-features -p lykn-lang --lib expander::embedded::tests -- --nocapture` |0;4 passed/0 failed/0 ignored,1253 filtered; matching/missing/stale metadata, sibling preservation and16-worker cold materialization. |

The package fixture emits an unused `action` binding warning; it is retained
in raw output, not suppressed or confused with a failing Rust lint gate.
Registry v2 component cases use the existing synthetic registry inputs through
production admission/preparation; they do not establish a live public v2 registry
or runtime root-access result.

### Own combined public consumer

All operations used the same unchanged checkout-resident binary above. Owned
root `/private/tmp/arc06-final-review.KTPUOz` contains separate generated
`combined-consumer` and `final-tool` projects. Public calls used its
`public-deno`/`public-xdg`; local calls used `deno`/`xdg` as above. Immediately
before the first public add, saved prestate shows both public cache roots empty
and the newly generated consumer without target/tool lock. No host JSON was
hand-authored. The actual exact-pin add downloaded/verified public v1 metadata
with integrity `sha256-f6e60b4ca95c770a510db716c27d4ef325313a7cff894a46c6490ca8a20da0ea`.

| Actual command/workflow | Observed result |
|---|---|
| `lykn new combined-consumer --path ROOT`; from that consumer `lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 --dependency fixture-dependency --as public-greeter`; `lykn public-greeter Ada` |0/0/0; real public `Hello, Ada!`, generated exact root import, catalogue, file-scoped asset policy and tool lock. Saved empty prestate qualifies this first public add as cold for those roots. |
| From that SAME consumer `lykn plugin create final-tool --path ..`; provider `lykn build`, `lykn test`, `lykn dist` |0/0/0/0; generated tests4/4 and actual staged descriptor2 with profile/asset data. No publication. |
| Consumer `lykn plugin add ../final-tool --as local-greeter --dry-run`, then without `--dry-run`; `lykn local-greeter test-command Ada` |0/0/0; preview manifest/lock cmp0; distinct `final-tool: Hello, Ada!`, generated `buildPolicy: existing`, fixed declared summary. |
| `lykn local-greeter inspect '' 'two words' λ --frozen=false` |0; exact native tail and exactly version/command/projectRoot/invocationCwd/lyknExecutable in context. |
| Repeat local add; repeat public add with same pin/dependency/alias plus `--offline` |0/0; manifest and tool-lock native cmp0 after EACH repeat, preserving both registrations. |
| Local `--as fmt --dry-run`; public same exact pin with `--as local-greeter --offline` |2/2 with named core/occupied registration diagnostics; manifest/tool-lock cmp0. |
| Replace only genuine public cached greeting bytes with the owned generated README; invoke public command and repeat its offline add |2/2, native verification refusal; both manifest/lock cmp0. The local command still returns0 with its distinctive greeting. |
| Restore the exact saved public asset bytes; invoke public command |0, `Hello, Ada!`; this is exact controlled restoration, not refetching or forged cache admission. |
| `lykn plugin add --help`, `lykn plugin list`, root `lykn --help` |0/0/0; selectors, exact grant syntax, safe-editor boundary, both aliases and declared/fallback summaries agree with guide and book. |

Actual provider cli.js/mod.js hashes were captured before add, after add/invoke
and after repeats/negative controls; final same-path native hash-file cmp0.
No add/invocation rebuilt those outputs. Host state snapshots are
[generated project](final-composition-generated-project.json),
[generated tool lock](final-composition-generated-tool-lock.json) and
[provider source metadata](final-composition-provider-metadata.json).
The native filename-headed concatenation of my raw logs is
[final-composition-review.raw](final-composition-review.raw), SHA256
`5cfb2fbed9153d35b7ca1ab2375862a228581ea89aaa010bd2a0703708d45af0`.
It contains no binary/cache/credential or substitute implementation. Native
tool exits and exact argv/environment above supply the command-status receipts.

### Complete28-row applicability; canonical rows still OPEN

Each row below is locally met at141 using the named current proof plus
explicitly retained original independent evidence. Earlier full/public runs
keep their actual6bf/4112/287/dc/362 identities; they are not relabelled as
new runs. The shared remaining gate for all28 is actual final-tree Linux proof
and its disposition, then CDC canonical close/retrospective records.

| Criterion | Current local disposition and evidence applicability |
|---|---|
| A06-S01-01 | Met: own public create/build/test4/dist/local add/invoke in the separate combined consumer; actual generated state and distinctive output. |
| A06-S01-02 | Met: own add15 static/unbuilt/multiple selection controls and source review; unchanged feature admission plus composed nested inventory. |
| A06-S01-03 | Met: own real core/occupied refusals, add15 and current author parser/catalogue populations; original ownership matrix retained. |
| A06-S01-04 | Met within exact i64/u64 boundary: own add15 editor/refusal cases and repeated manifest/lock cmp0; original ordered-editor proof retained. A06-UAT-01 remains visible. |
| A06-S01-05 | Met locally: original independent writer controls apply to unchanged editor; current author259 and own package20 exercise commit/failure truthfulness. Linux filesystem witness remains pending. |
| A06-S01-06 | Met: own add15 public read/env/write/net denial/scoped success, own package20 policy controls and reviewed generated exact asset/context vector. |
| A06-S01-07 | Met locally: own add15 nested/Unicode/native-tail/unbuilt/broken-consumer cases, own bridge1/source-module10 and current scaffold2; original pristine-old-cache witness remains accurately attributed. |
| A06-S01-08 | Met locally: current actual help/guide/book agreement, inspected Mac full gate and package input preservation; latest Linux still required. |
| A06-S01-09 | Independent local verification complete here; original local retrospective retained. CDC final canonical close/retrospective follows platform disposition. |
| A06-S01-10 | Met for bounded compiler witness: own current exact frontend test1 preserves actual source/asset/pre-add bytes, same Rust host and context/status. No second JS host/all-program parity claim. |
| A06-S02-01 | Met: own saved-empty-prestate actual public0.1.0 add/invoke and genuine file integrity/asset/registration/tool lock. |
| A06-S02-02 | Met: unchanged exact dependency-selection source, own package20 and occupied public refusal; original independently observed ordinary-add/no-activation proof retained. |
| A06-S02-03 | Met locally: own package20 lock/manifest boundary failures, paired manifest/lock byte comparisons and truthful committed state; original independent transactions retained. No cross-file atomicity claim. |
| A06-S02-04 | Met: own real offline repeat bytes and actual tamper/refusal/exact recovery; own package20 missing-generation/export/empty-graph cases and original recovery evidence retain distinct identities. |
| A06-S02-05 | Met: own package20 same-no-tail marker negative/positive oracle and strict static descriptor cases; original invalid/non-plugin/ambiguity evidence applies unchanged. |
| A06-S02-06 | Met: own actual public integrity refusal with healthy unrelated command, own package20 scopes/native-tail and add15 consumer-build independence; original public context/status17 controls retained. |
| A06-S02-07 | Met locally by unchanged-source applicability: original independent real public link/unlink/restoration and current author override15 remain properly attributed; no new manual link run claimed. |
| A06-S02-08 | Met locally: current actual public recipe/help, unchanged source examples, own affected checks and inspected exact Mac full gate; Linux pending. |
| A06-S02-09 | Fresh independent public/current-source disposition complete; original retrospective retained. CDC close remains after final platform evidence. |
| A06-S03-01 | Met: approved pre-code schema/proposal/readback history retained; composition introduces no new metadata or consent choice. |
| A06-S03-02 | Met: unchanged strict decoder/reference; own add15 invalid selected/unselected cases and package20 descriptor/version/presence/consent matrix, current author109. |
| A06-S03-03 | Met: own actual build JS/assets, staged descriptor2 and package20 verified-v2 admission; current author package-dist9. No invented build descriptor/public-v2 claim. |
| A06-S03-04 | Met: own ordinary generator/create/build/test4/dist/add/invoke; current generator11 includes self-v2 and128/129 hint boundary. |
| A06-S03-05 | Met: own add15 selection/fallback tests and actual alias/static summary/help; unchanged plan/profile logic retains original independent proof. |
| A06-S03-06 | Met: own public add15 exact consent and four-category controls; own package20 includes repaired registry root refusal/healthy scopes. Original exact env-grant success is retained, not re-executed here. |
| A06-S03-07 | Met: actual public-v1 in the SAME consumer as generated local-v2; staged v2 remains component evidence only. |
| A06-S03-08 | Met locally: complete strict reference/source/actual-help/book reread, own affected tests and exact author Mac/book gates. Latest Linux pending. |
| A06-S03-09 | Fresh independent current-source/generated-provider workflow and all nine dispositions complete; original retrospective retained. Canonical close follows platform evidence. |

### Arc coherence and next boundary

A06-05 is locally established by the actual same-consumer workflow and
byte-preserving repeats. A06-06 is locally established by preservation review,
current full Mac plus own affected/collision/integrity/permission/failure proof;
its latest Linux obligation remains open. A06-07 is locally established by actual
help, source guide, metadata/build/dist semantics and unchanged accepted book.
S04/S05 remain accepted. A06-01/02/03 await the28-row final platform disposition;
this supports fresh batch composition for A06-09 without electing rolling arc
closure. A06-08, project P08-11 and whole-project acceptance remain human-owned.

I also read the full proposed single-job Linux witness YAML and all three
existing workflow trigger surfaces. Draft hash
`3efff917e0f4a39ea302389e675ebfd623a98bb510d0e0c47e5327ed8e29fd8e`
pins product141, compares all tracked product paths except only its new workflow,
uses read-only repository permissions/Rust1.97/Deno2.9.6, frozen assertion
prerequisite, unchanged `make check`, package listing and tracked-clean check.
Only its dedicated witness branch push is selected; existing CI main/release,
compat PR/schedule/dispatch and consumer dispatch triggers add no push job here.
Configuration review passes. I then independently read the complete actual
44-line payload and adjacent-trailer body at local-only witness commit
147955ccc84fd39b6876f6c2298af3f82be574a6/tree
fc07aed9fe71bcddc498f99d781e7ec11177dee7. Native Git confirms its parent is
exact141 and its sole changed path is `.github/workflows/arc06-linux-witness.yml`.
The immutable payload hash equals the reviewed draft hash above; native product
diff excluding ONLY that workflow and diff-check both exit0. This concrete
commit is ready for root's reserved external-action approval question. No
push/CI/publication authority is inferred from this technical approval, and no
remote action occurred in this review.

Source/Git/build/book-output leases were returned to root immediately after
the final clean141/bookc29/hash receipt; no active mutable process remains.
Only this review append and directly needed native evidence were written after
return. Recommend proceeding to the scoped actual Ubuntu witness, then append
its independent disposition here before CDC closes S01–03. Exact numeric
refusal, explicit rebuild responsibility, local/staged-v2 versus public-v1,
bounded compiler/cache witnesses, no Windows/general cache-concurrency/
cross-file crash-atomicity claims, and separate D-2612-DWRT remain unchanged.

## Rebased local composition — PASS; new Linux witness pending

2026-12-13, same sole reviewer `/root/arc06_final_review`, requested
gpt-6.1-sol/high. The Operator explicitly requested rebasing our task branches
onto rewritten release/0.6.x and removing task merges. This dated disposition
supersedes the preceding current-input141/c29/147 proposal; those results and
failures remain accurate historical evidence, not executions at the new tree.
Old147 is cancelled as an external-action proposal. No remote action occurred.

**LOCAL PASS at source3d8d9c9c1328a87090c00808fb78fc0ff086856f/tree
b27d6a0e0fe6be7f996791e3e0cd608fa65b5fc2 and book
2f2c1ac25bedd822791e69fdfad9dc752c987ec9/tree
a156b7c3b422a88021c0bf86e4bd9c7ab6af291a.** Actual latest Linux proof,
canonical S01–03 closure, local source/book integration and human acceptance
remain open. No product or book implementation was authored by this reviewer.

### Rebase preservation and retained evidence

I read complete [revalidation02](final-integration-cc-prompt-iteration02.md),
full new source AGENTS, the complete old8a9→releaseead six-file delta, the full
new native semantic test target and relevant native preparation, analysis and
bridge callers. Prior loaded contracts/skills/book/row walks were retained;
there was no second historical patch-series audit. New AGENTS requires rebase
and ff-only integration while reserving published-history rewrites to explicit
Operator authority. That does not authorize a remote operation here.

Own native range-diff marks all13 old8a9..141 versus
ead939c33ea62130b8904e9223c8b297a69b937b..3d task commits `=`. Own complete
old141→3d path query returns exactly AGENTS, CLI compile.rs/main.rs, new
native_semantic_preparation.rs, language analysis/mod.rs and the CLI guide.
The four upstream-only files are byte-equal to releaseead; full main/guide
differences are only the inspected new Check help and source-semantic prose.
The task merge query above ead returns none and final diff-check exits0.
Inherited merges inside the shared release were not rewritten by this task.
Canonical feature/v2 aliases now select3d; recovery refs preserve362/141/147.

This proves the installer/editor/registry store/policy/generator/cache and
their test inputs are unchanged from141. The earlier independently executed
package20/add15/embedded4 and real public-v1/generated-local-v2 consumer,
repeat-byte, collision, integrity and recovery controls retain their original
141 identity and remain applicable to those unchanged contracts. They were
not blindly rerun or relabelled as new execution. The changed native compiler
boundary is covered by fresh proof below: shared prepare_source now drives
check/compile/d.ts preparation and inline exported type constructors enter
analysis. TestCompiler still uses native compilation for its two Lykn helpers;
the JS test preflight remains the retained per-expression route. No unsupported
new product choice, lost onboarding behavior or unresolved finding was found.

### Fresh author gates and book alignment

I inspected [new full Mac raw](final-integration-rebased-make-check.raw):
normal clean/rebuild, strict Clippy/format, source syntax/lint197, all native
target result populations including109/259/1257 unit suites and the new
native-semantic4, existing create11/add15/package1/package-dist9/scaffold2/
source-module10/bridge and embedded controls; main1660/73steps; docs482/15skips;
all zero failures and final success footer. Native0 is author execution at3d,
not a relabelled141 gate or my own duplicate full run. No cold-cache claim.

Book2f is the exact c29 child with adjacent trailers and ONE changed table
line: `check    Check .lykn syntax` becomes
`check    Check .lykn source semantics`. I inspected the complete diff/body
and diff-check0. No onboarding prose/fence/schema/skip/tool source changed.
The [new actual-book-cwd raw](final-integration-rebased-book-doctest.raw)
reports178 files/431 blocks/19skips/431passed0failed, native0 at2f with the new
checkout-resident source3d executable. My complete header query counts178;
the affected chapter's three results and success footer pass, and the failure
query has no matches. Zero-test wrappers remain exclusions. The corrected
author record46cf1c58 identifies this actual2f cwd precisely.

Author [normal mdBook raw](final-integration-rebased-mdbook-build.raw)
records `make build-mdbook`0 and both HTML/EPUB outputs. I personally inspected
the current HTML chapter line188 and EPUB chapter line19 with native read-only
queries: both contain the exact new Check row. Own `unzip -t` exits0 with no
compressed-data errors; own actual native root help contains the same row.
No second book build/doctest or browser run was performed. The unchanged
native15-tool and prior reader/navigation evidence remain attributed to their
accepted earlier inputs; this one-line alignment does not reopen S04.

New checkout binary SHA256, independently checked before and after my work:
`2040d6171fd2aded926a434c40cc02bd1fc4c3d03892e59baa6005e3d543356d`.
This differs from old0a78 and is the new author before/after-book hash too.
Final source3d/book2f tracked states were clean; no mutable process remains.

### Own fresh16 and current28-row applicability

Same Darwin24.6 arm64/Rust1.97/Deno2.9.6 platform. All commands ran from the
source3d checkout with the same explicit owned DENO_DIR/XDG_CACHE_HOME prefix
recorded in the preceding review; these caches were reused and warm.

| Actual fresh argv after that environment prefix | Native result |
|---|---|
| `cargo test --locked --all-features -p lykn-cli --test native_semantic_preparation -- --nocapture` |0;4 passed/0 failed/0 ignored/0 filtered. Real semantic negative cases preserve no-output and existing-file bytes; inline export JS/d.ts/runtime, raw/macro and dist positives pass. |
| `cargo test --locked --all-features -p lykn-cli --test source_module_imports -- --nocapture` |0;10 passed/0 failed/0 ignored/0 filtered; source run/build/dist and nested ownership remain intact. |
| `cargo test --locked --all-features -p lykn-cli --bin lykn test_compiler::tests -- --nocapture` |0;1 passed/0 failed/0 ignored,258 filtered; current native-compiled helpers and user config/map/error behavior pass. |
| `cargo test --locked --all-features -p lykn-cli --test plugin_create public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host -- --exact --nocapture` |0;1 passed/0 failed/0 ignored,10 filtered; actual current JS/native provider emission and same-host invocation/pre-add/runtime-byte checks pass. |

Direct filename-headed native receipts are
[final-composition-rebased-review.raw](final-composition-rebased-review.raw),
SHA256 `1be4ba1dfec741ded4dc4e7db0c7210e217f1a0141c3d0e463f0796e3e2f64ee`.
The prior raw hash remains5cfb2fbed9153d35b7ca1ab2375862a228581ea89aaa010bd2a0703708d45af0;
no old receipt/archive was rewritten. No new validator/framework/archive exists.

The complete28-row table above carries forward through this explicit
preservation and affected-proof disposition. All28 remain locally met at3d/2f;
their common remaining actual Linux and CDC closing-record gates are unchanged.
In particular S01-07/10 and S03-03/04/08 receive the fresh native/compiler/book
proof here, while unchanged S01/S02/S03 installation/transaction/consent controls
retain the named prior independent evidence. A06-05/06/07 local coherence is
restored at the new inputs, including the previously understated Check row.
No canonical rows were edited or prematurely closed.

### Concrete replacement CI proposal and handoff

I independently read the complete actual44-line replacement workflow at
893839d9c11d55ab8ee24279719af2421d8711e6/tree
adb226f0efaceb5b75eeae0ca192043523bde430, parent EXACT3d. Its body retains
adjacent required trailers. Its sole added path is
`.github/workflows/arc06-linux-witness.yml`; native product diff excluding
ONLY that path exits0. The sole workflow change from cancelled147 is the
product141→3d pin. Immutable YAML SHA256 is
`dafd9e27dfa7896cdebd7829f026f195b7d48b9d0dda98e7470302357cec54bf`.
The previously inspected branch-only/single-job/read-only/no-publication
configuration, Rust1.97/Deno2.9.6, frozen prerequisite, unchanged full gate,
package listing and tracked-clean semantics remain intact.

**Replacement893 is technically ready for root's reserved concrete external
decision; actual Linux has not run.** Source/Git/build/book-output leases were
returned immediately after the final clean/hash receipt, before this append;
root owns any later action. A06-08/09 rolling closure, P08-11 human acceptance,
unrelated Arc04 and D-2612-DWRT remain open. All earlier numeric/editor,
source-freshness, public-v1/local-or-staged-v2, compiler-host, cache/concurrency,
Windows and cross-file atomicity boundaries remain unchanged.

## Ubuntu disposition — PASS at3d; newer release composition pending

Reviewer: sole independent final-composition verifier, GPT-6.1-Sol/high.
Date:2026-12-13 CST (2026-12-14 UTC). This append preserves all preceding
HOLD, local-PASS and pending-Linux observations at their actual dates/inputs.

I independently inspected the official saved run metadata and raw job archive
for [run49186786470, attempt1](https://github.com/lykn-lang/lykn/actions/runs/49186786470),
push event at witness893839d9c11d55ab8ee24279719af2421d8711e6. The observed
run interval was00:42:25–00:46:38Z on2026-12-14 (Dec13 local); the single
witness job and every executed step have success conclusions. This run was
already present when root checked after Duncan's current explicit approval.
Root did not publish or trigger it this turn; its publisher/initiator is not
established here. Current approval is not attributed retrospectively to that
earlier run. No duplicate push, rerun or new product execution was needed.

### Exact inputs and raw-evidence recovery

The archive records checkout893, followed by the successful exact-product
guard `git diff --exit-code 3d8d9c9c1328a87090c00808fb78fc0ff086856f HEAD -- . ':(exclude).github/workflows/arc06-linux-witness.yml'`.
This is the previously reviewed sole44-line workflow addition, parent3d,
with product treeb27d6a0e0fe6be7f996791e3e0cd608fa65b5fc2. The exclusion
is only that workflow; the product under test is exactly the reviewed3d.

The first saved `gh run view --log` output is retained as
[final-integration-ubuntu-49186786470.log](final-integration-ubuntu-49186786470.log),
SHA256 `3b1dd514ce19ed1f1c4ce9760dce29990ed4348086d524ebd92312a0df1301aa`.
It has4,166 lines and omits the latter gate output: line4032 ends midway
through semantic_roles, then line4033 starts package inclusion. I held the
Linux verdict when that gap was found; step success alone was insufficient.

Root recovered the official complete job-log archive, retained unchanged as
[final-integration-ubuntu-49186786470.zip](final-integration-ubuntu-49186786470.zip),
SHA256 `dc1e32e541139324e4305a7031b04feaefa88e41df4b5bcf9c83908e3dd6772a`.
Its `witness/12_Run unchanged canonical gate.txt` contains12,534 lines,
SHA256 `4ecb0f1b275a88f959d55021d0ba5cf77c41b50c801e8dbffffab0c23d28eb90`;
my native comparison against the recovered gate text exits0. The complete
archive closes the first-log omission. The saved
[metadata JSON](final-integration-ubuntu-49186786470-metadata.json) has SHA256
`03a044db370f20e82aa8943e6668b4dddf3f68b13bb994f6b98759b91b483cc2`.
I checked all three durable hashes independently.

### Actual Linux gate and package disposition

Actual OS is Ubuntu26.04.1 LTS, x86_64 GNU/Linux, kernel7.0.0-1020-azure.
Actual tools are rustc1.97.0 (2d8144b78), Deno2.9.6 x86_64-unknown-linux-gnu,
V8 15.0.245.2-rusty and TypeScript6.0.3. The frozen-lockfile assertion-cache
prerequisite ran before the unchanged `make check`, with NO_COLOR1 and
RUST_TEST_NOCAPTURE1. The archive and metadata agree on successful completion.

The actual full bar includes release build, Clippy, rustfmt, syntax and
lint197 files; Rust unit populations109/259/1257; native semantic4 and
semantic_roles59; source-module10; current test-compiler bridge1; generated
provider11 (including the actual JS/native emission/same-Rust-host witness);
add15, local-override15, package1, package-dist9 and scaffold2. All have zero
failed/ignored/filtered tests in their full target populations. The20 package
unit controls and4 embedded-cache controls are individually green inside the
full unit runs, including FS-root rejection/scoped positives and exact-byte
cache freshness/owned concurrent materialization. The remaining Rust target
and doctest result summaries are green. Rust error annotations in the two
compile-fail doctests are expected diagnostics; both tests pass.

The main corpus finishes1660 passed (73 steps),0 failed. Documentation
generation reports22 files/482 blocks/15 skipped and finishes482 passed,0
failed. The last gate line is `All checks passed (build + lint + test)`.
The package-dist publication control explicitly reports a simulated publish
and successful dry run. `cargo package -p lykn-cli --list` succeeds and
includes onboarding.rs, test_compiler.rs, test-compile.lykn, test-resolve.lykn,
the bundled generator source/templates/assets/config and affected test inputs.
The final `git diff --exit-code` succeeds with no tracked differences.
Package listing is inclusion evidence, not a package publication claim.

### Applicability and bounded technical verdict

**PASS for source3d/book2f with exact-product Ubuntu witness893.** The held
Linux condition for the complete28-row S01–03 disposition above is met at
these immutable inputs. The rebased Mac full gate, actual book2f431/0 gate,
render/help coherence and my fresh16 retain their recorded identities. My
earlier51 plus actual same-consumer public-v1/generated-local-v2, repeat/noop,
integrity refusal/recovery and paired manifest/lock byte comparisons remain
applicable through the explicit unchanged-path/13-equal-patch disposition
above; they are not relabelled as new Linux manual executions. S04's9 and
S05's3 accepted rows remain separately attributed. No further product claim
or general compiler-host/concurrency/atomicity/Windows claim is added.

During this review root reported release/0.6.x had advanced to
345cdfcd30edd6e26a16e7713780d64ab6df9433, including new native ADT ownership/
lifecycle changes. That release is divergent from3d. This PASS does not cover
its new composition: no fast-forward integration or current-release canonical
closure is recommended until the rebased candidate and affected gates have
their own disposition. The28 rows are technically met at3d/2f; CDC retains
the latest-release closing gate. A06-08/09 rolling closure, P08-11 human
acceptance, unrelated Arc04 and D-2612-DWRT remain open. This append is the
sole new review record; source/book/Git/build outputs were not mutated.

## Current-release composition — local PASS at0c; new Ubuntu pending

Reviewer: same sole independent verifier, GPT-6.1-Sol/high. Date:2026-12-13 CST.
Current validation03 addendum was read fully; prior contracts/intake/evidence
were retained. This is bounded rebase applicability and affected proof, with
no new feature implementation, broad audit or manual-public workflow repeat.

### Immutable preservation and changed compiler input

New product is0c2ee50055362cc8ea813fac08f8d17dc544f051/tree
014dd5e2a11e358d7136bf4bde5a1fa1cd09259a, based on release
345cdfcd30edd6e26a16e7713780d64ab6df9433. Book remains2f2c1ac25bedd822791e69fdfad9dc752c987ec9/tree
a156b7c3b422a88021c0bf86e4bd9c7ab6af291a. Native range-diff
ead..3d versus345..0c has exactly13 ordered `=` entries; no task merges
exist above345. Old3d→0c changes exactly the four upstream files listed in
validation03. Their blobs at0c equal345 byte-for-byte; no feature patch was
changed and no conflict resolution or new product decision was needed.

I read the complete new477-line analysis/local_types.rs, complete analysis/
d.ts deltas, the added CLI negative test and relevant d.ts caller. Local
owner/case references are private to an analyzed unit, retain their unit
identity after moves/clones, and resolve through that unit's immutable forms.
Registration rejects duplicate normalized owner keys and within-owner case
keys before analysis can produce an emitted unit; flat constructor-namespace
refusal is retained. d.ts now obtains direct and inline-export declarations
through that same analyzed-unit view, preserving constructor/export selection.
The new CLI test requires the later-name diagnostic and no emission. I found
no task-composition defect or discrepancy with these bounded controls.

### Fresh author gates and own21

I inspected the current author execution append and direct
[make-check raw](final-integration-current-release-make-check.raw), including
its full target summaries and final build/lint/test footer. Native exit0
includes build/Clippy/format/syntax/lint197, Rust109/259/1261, all four new
LocalTypes tests, native semantic5, source-imports10, bridge1, provider11,
add15/local-override15/package1/package-dist9/scaffold2, main1660/73 steps,
and docs482/0 with15 skips. The growth1257→1261 and semantic4→5 is actual
new evidence, not reuse of the preceding3d populations.

The fresh actual-book-cwd command at unchanged2f exited0:
[book raw](final-integration-current-release-book-doctest.raw) reports178
generated files/431 blocks/19 skipped, then431 passed/0 failed; the current
CLI chapter's3 blocks pass. It used the new checkout-resident binary with
ordinary DENO_DIR/XDG_CACHE_HOME unset and no copy/config/cwd substitution.
Normal `make build-mdbook` exited0 in the
[render raw](final-integration-current-release-mdbook-build.raw); the
[EPUB integrity raw](final-integration-current-release-epub-integrity.raw)
ends with no compressed-data errors. My own read-only point-of-use checks
confirm the exact semantic Check row in HTML line188 and EPUB chapter line19,
matching my actual new binary help. No second build/doctest/UI/native15 run.

After explicit author lease return I ran the following on immutable0c, with
the same explicit owned, reused/warm cache environment as before:
`env DENO_DIR=/private/tmp/arc06-final-review.KTPUOz/deno XDG_CACHE_HOME=/private/tmp/arc06-final-review.KTPUOz/xdg`.

| Actual argv after the environment prefix | Native result |
|---|---|
| `cargo test --locked --all-features -p lykn-cli --test native_semantic_preparation -- --nocapture` |0;5 passed/0 failed/0 ignored/0 filtered. Includes duplicate owner no-emission plus existing semantic/inline-export/d.ts/raw/macro/dist controls. |
| `cargo test --locked --all-features -p lykn-cli --test source_module_imports -- --nocapture` |0;10 passed/0 failed/0 ignored/0 filtered. |
| `cargo test --locked --all-features -p lykn-cli --bin lykn test_compiler::tests -- --nocapture` |0;1 passed/0 failed/0 ignored,258 filtered. |
| `cargo test --locked --all-features -p lykn-cli --test plugin_create public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host -- --exact --nocapture` |0;1 passed/0 failed/0 ignored,10 filtered. |
| `cargo test --locked --all-features -p lykn-lang --lib analysis::local_types::tests -- --nocapture` |0;4 passed/0 failed/0 ignored,1257 filtered. Unit identity/move/clone/failed-analysis isolation, separate owner/case keys, normalized collisions and retained flat-registry refusal all pass. |

The filename-headed direct native receipts and actual help are retained as
[final-composition-current-release-review.raw](final-composition-current-release-review.raw),
102 lines, SHA256 `e14c14d9334dd0251a28c88262ff1f409c93115809da57f16a27050914ef0a93`.
New checkout binary SHA256 was independently checked before and after own
proof: `54e04a2a291b39de99dcee2c03e52b0676e6c247e34d4bd34a9d581fa4ccc911`.
It matches the author's before/after-book hash. Source0c and book2f tracked
trees were clean, all native sessions completed, and the source/build/book
output leases were returned to root before witness preparation.

### Current applicability and concrete external proposal

**Local technical PASS at0c/book2f.** All28 S01–03 rows retain their explicit
table disposition through all13 unchanged task patches and the four-file
upstream review/fresh21/full Mac/book proof above. The prior51 and actual
same-clean-consumer public-v1/generated-local-v2, repeat/noop, integrity and
manifest/lock byte controls retain their original attribution and unchanged
installation/registry/generator/runtime-input applicability. They were not
blindly repeated or called fresh Linux/manual proof. A06-05/06/07 local
code/help/guide/book coherence is preserved; separately accepted S04/S05 and
earlier compiler-host/public-version/editor/cache/atomicity limits remain.

I independently read the complete committed44-line replacement workflow and
actual body at19c3ddeb8b18a33907892a65cb56a04a2fd41e74/tree
fc866eccb5c84a518ad835cf147285a0ad08088a, parent EXACT0c. It adds only
`.github/workflows/arc06-linux-witness.yml`; my native product diff excluding
ONLY that path exits0. Both required coauthor trailers are adjacent. Immutable
YAML SHA256 is `47b6912dd12fdf5204d8508a7a9e20c1380a1088f4ad219b98fa06961f1eb0a2`.
Compared with893, the only payload changes are the branch filter to
`codex/cli-plugin-onboarding-linux-witness-v3` and the exact product pin to0c.
The read-only/single45-minute-job, Rust1.97/Deno2.9.6, frozen prerequisite,
unchanged makecheck/package-list/tracked-clean semantics remain intact.

**Witness19c is technically ready for root's concrete external approval
decision. New0c Ubuntu evidence remains pending.** The historical successful
893 run validates3d only. Approval for893/product3d is not reinterpreted as
approval for19c/product0c. No new witness push/run, fast-forward integration
or latest-candidate canonical closure is accepted here. A06-08/09 rolling
closure, P08-11 human acceptance and D-2612-DWRT stay open. Review outputs
are frozen for CDC's named-path commit; no source/book edits or repairs occurred.

## Latest-base freshness repair — local PASS atc5; exact Ubuntu pending

Reviewer: same sole independent verifier, GPT-6.1-Sol/high. Date:2026-12-13 CST.
I read validation04 and bounded repair05 fully, retaining earlier contracts and
evidence. This append supersedes prior local candidate/payload readiness for
the current integration; it preserves their actual historical dispositions.

### Latest release preservation and actual failure

Release9e67f9800a15e6747977ea5ba83a0ae389d8a4cf adds exactly dist.rs,
new dist_live_outputs.rs and CLI-guide warm-cache boundary prose. I read the
complete actual upstream delta/new207-line four-test target and the interacting
plugin candidate, live-output, nested-member and staging functions. Native
range-diff345..0c versus9e..156 has all13 ordered `=` entries and no task
merges. Actual0c→156 is exactly that three-file delta; the new test blob equals
upstream. Shared member-owned source/output enumeration preserves plugin
collision/asset checks and nested ownership, while normal runtime/tooling and
macro staging excludes deleted-source outputs. Explicit build-cache output may
remain; authored JS supplies staged bytes when it replaces compiled source.

156's full gate nevertheless failed. I inspected the preserved
[original failed raw](final-integration-latest-base-make-check.raw): native
Make2/inner Rust101, generated hygiene17 passed/1 failed, with the normal
JS-backed replay reporting stale build outputs. Root's separately recorded
native prestate found macro-imports-deno.js source mtime1797220658 versus
cached1797211266 with equal bytes (cmp0). I independently read the old
byte-only copy predicate, unchanged main.rs freshness guard and full failing
test body. The predicate skipped equal-byte newer source, so normal build
could leave a state the retained mtime guard rejects. Dependent book gates did
not run at156. This is product defect D-2612-FRJS, not a book/setup failure.

### Exact repair, control strength and fresh gates

Repaired productc5a460bc14e46037be8d88e5a5c6f69fa578d2d7/tree
9010476252ecd3d259c4012953c6e540749ee30d is a direct child of156. I inspected
its entire actual diff/body: only dist.rs and dist_live_outputs.rs changed,
56 insertions/3 deletions, with adjacent required trailers. Copy now occurs
when bytes differ OR source is newer, with conservative copy on unavailable
metadata. The main freshness guard, current-output filter, member ownership,
plugin metadata/admission and existing opposite takeover control are unchanged.

The new real-CLI warm-build regression first establishes equal bytes and
private fixture output<source mtimes (both in2000), then requires a real build
to preserve bytes and refresh output>=source. The unchanged opposite control
requires differing authored bytes to replace a newer cached compiled output.
Together they discriminate both required conditions. CC records the exact new
selector's old-code RED as one selected failure/native101 at the final mtime
assertion after valid preconditions. **That new one-test RED is CC native-tool-
receipt attestation only; no standalone raw exists and I did not independently
rerun old code.** The preserved actual156 failure, root prestate and inspected
predicate/guard interaction are the primary causal evidence.

I inspected the completed author execution append and seven direct freshness
raws. Normal fresh-artifacts0 rebuilt the real release binary/root packages;
dist5 and exact formerly failing hygiene1 then passed. The one unchanged
[full makecheck](final-integration-freshness-make-check.raw) exits0, including
Rust109/259/1261, dist5, hygiene18/18, native semantic5, source-imports10,
current bridge/provider controls, main1660 passed/73 steps and docs482 passed
with15 skipped; build/Clippy/format/syntax/lint197 and final full-bar footer
pass. There was no guard waiver, cache purge, manual timestamp workaround or
test weakening.

The fresh [actual book-cwd gate](final-integration-freshness-book-doctest.raw)
at unchanged2f reports178 generated files/431 blocks/19 skipped/431 passed,
0 failed, including CLI chapter3/3; native exit0 used the source-resident
binary with ordinary caches unset. Normal
[mdBook render](final-integration-freshness-mdbook-build.raw) and
[EPUB integrity](final-integration-freshness-epub-integrity.raw) exit0.
My own point-of-use reads confirm semantic Check row HTML188/EPUB chapter19.
No second full gate/book/render/UI/native15 execution was performed by me.

### Own39 and retained applicability

After explicit author lease return I ran these native commands on immutablec5,
using the same explicit owned/reused warm DENO_DIR/XDG_CACHE_HOME prefix as
the preceding21. All four commands exit0, with0 failed/ignored/filtered:

| Actual argv after that environment prefix | Selected passing population |
|---|---|
| `cargo test --locked --all-features -p lykn-cli --test dist_live_outputs -- --nocapture` |5: all current-output/removal/takeover/freshness controls. |
| `cargo test --locked --all-features -p lykn-cli --test plugins_package_dist -- --nocapture` |9: plugin metadata/assets/live outputs/staging/public-key controls; publication is a simulated dry run. |
| `cargo test --locked --all-features -p lykn-cli --test plugins_add -- --nocapture` |15: real add/profiles/consent/editor/no-build/runtime and generated provider workflow. |
| `cargo test --locked --all-features -p lykn-cli --test source_module_imports -- --nocapture` |10: source graph/nested ownership/build/run/dist and refusal controls. |

Direct filename-headed receipts are retained in
[final-composition-freshness-review.raw](final-composition-freshness-review.raw),
98 lines, SHA256 `0d8fb82a9a9a232621a764b3b4f4a3c835eed7af3d1b5e6fd0e688e47c8466aa`.
Own before/after binary SHA256 is unchanged:
`111c31f97f0b63303a51f2613d6ec77ff94fd2860c237bfb0453c7694202d9f8`,
matching author's before/after-book hash. Sourcec5/book2f tracked states were
clean, no native process remained, and all build/book-output leases were
returned before root prepared the final witness.

**Local technical PASS atc5/book2f; D-2612-FRJS repair accepted locally.**
All28 S01–03 rows retain their explicit table disposition through unchanged13
task patches, the reviewed upstream three-file delta, exact two-path repair
and fresh affected39/full Mac/book evidence. Earlier21/51 and actual public-v1/
generated-local-v2 same-consumer, repeat/noop, integrity/refusal/recovery and
manifest/lock byte proof retain their original attribution. Unchanged compiler,
registry/install/runtime inputs justify retention; changed staging is covered
by fresh39. No prior proof is called a current Linux/manual rerun. A06-05/06/07
local code/help/guide/book coherence, accepted S04/S05 and earlier limits remain.

### Concrete exact-product Linux witness

I independently read actual full44-line YAML and body at
607c8d857a62218cd67b9490b71e45fad48f9905/tree
8f9187412010047c93801c2e905846c8cfd25088, parent EXACTc5. It adds only
`.github/workflows/arc06-linux-witness.yml`; my native product diff excluding
ONLY that path exits0. Required trailers are adjacent. Immutable YAML SHA256
is `86d0fb67a0326030566fd089a5eb3961ecba88250d99f0079740e3dd4097dba7`.
Compared with19c, only the exact product pin changes0c→c5; the remote v3
branch filter, read-only token, single45-minute job, fixed Rust1.97/Deno2.9.6,
frozen prerequisite, unchanged makecheck/package-list/tracked-clean remain.
Root's local final-witness branch can be ordinarily pushed to the same remote
v3 branch; local branch naming does not change the reviewed remote filter.

**607 is technically push-ready under root's current one-job/latest-base
continuation authority; actualc5 Ubuntu remains pending.** Old893's success
validates3d only; intermediate19c/156 drafts do not validatec5. No new scope,
tools, permissions, job or automatic pin-only approval gate is introduced.
Latest Linux/canonical technical closure and fast-forward integration stay
held until exactc5 witness disposition. A06-08/09 rolling closure, P08-11 human
acceptance and D-2612-DWRT remain open. All review writes are frozen for CDC;
I made no source/book edits or repairs.

### Pre-push release-window hold

Before any607 push/run, root observed release advance again to
72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830 (new native lexical-field ownership;
no dist change reported). C5's local PASS and607's reviewed configuration
remain bounded historical proof, not acceptance of that new composition.
Root paused dependent work and requested a stable release window. No new
compiler audit, gate, CI push/run or integration is performed here. Any later
transport of the14 patches requires its own exact-current-input disposition;
all latest-composition closure and human endpoints remain held. Review/raw
write leases are returned to CDC/root at this frozen checkpoint.

## Moving-release composition — local PASS at7d; exact Ubuntu pending

Reviewer: same sole independent verifier, GPT-6.1-Sol/high. Date:2026-12-14 CST.
The user's explicit moving-stream continuation removes the preceding stable-
window prerequisite. I read validation06 fully and retained prior contracts;
tracking-ref movement alone does not restart this frozen candidate's proof.
Root separately owns final target reconciliation and preservation of other work.

### Actual cumulative input and preservation

Product7dcd8a74d322041a51e4a4eab07d8a7b7360f912/tree
8773904f85f5e4819c37709f0660b70dd1c31f6e is based on released immutable
ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7. Book is unchanged2f/treea156.
C5/base9e67 is the last prior accepted local input; transported72/v5 was
never validated. Actual C5→7d is35 files/3027 insertions/76 deletions.

I caught an initial base discrepancy: mutable tracking-ref movement meant the
rebase used ba2, not initially observed7c. Native7c..7d showed two additional
released commits533309ca/ba2c6d8d before the task range. Root confirmed and
corrected intake to the complete9e67→ba2 delta without changing frozen7d.
My native9e67..C5 versusba2..7d range-diff has exactly14 ordered `=` entries,
including the FRJS repair, and no task merges. No patch/conflict resolution
changed. Native checks also show the analysis/classifier/emitter/resolver blobs
at7d exactly equalba2, while dist, test-compiler helpers, plugin components,
bundled generator and embedded Rust cache implementation remain unchanged fromC5.

I read the actual cumulative compiler deltas: complete new field-owner/builtin
mapping implementation and tests, all1,234 additional function-owner/raw-barrier
diff lines, d.ts/classifier/resolver interactions, native anonymous-fn emission,
public JS compiler/expander changes and three new semantic fixtures/parity
controls. Source and embedded JS compiler/expander blobs match byte-for-byte.
Field/function owner facts remain tied to analyzed-unit locators and lexical
barriers; module d.ts consumes captured names while standalone/raw fallback
and builtin mappings remain bounded. Sole statement/control fn bodies receive
an arrow block while expression returns and explicit blocks preserve their
roles. No task-composition defect was found. The17 upstream surface examples
are retained inputs; I do not claim interactive/network example execution.

### Current full outputs and their receipt limit

I inspected the current execution append and actual
[moving-release make raw](final-integration-moving-release-make-check.raw).
It contains complete successful target summaries and the dependent final
`All checks passed (build + lint + test)` footer: Rust109/259/1275, new
lexical14, semantic_roles62, parity3, native semantic5, dist5, hygiene18,
plugin_create11, add15, package1, package-dist9, source-imports10, plus the
ordinary targets. Main corpus is1661 passed/76 steps/0 failed; docs generate
482 blocks/15 skipped and finish482 passed/0 failed. I used actual target
blocks, including provider11/package1/package-dist9, rather than erroneous
associations in an intermediate author draft.

The [actual-book-cwd raw](final-integration-moving-release-book-doctest.raw)
reports178 files/431 blocks/19 skipped/431 passed/0 failed, chapter3/3.
It used the fresh checkout-resident source binary against unchanged2f, with
ordinary caches unset and no copied binary/config/cwd substitute. The normal
[render raw](final-integration-moving-release-mdbook-build.raw) shows HTML
and EPUB completion; [archive integrity](final-integration-moving-release-epub-integrity.raw)
has actual native exit0 and no compressed-data errors. My own reads confirm
the semantic Check row in HTML188/EPUB chapter19.

**Receipt qualification:** the author's original make/book/render polling
exposed stdout only, so their numeric process exits are not captured in that
transcript. The execution record identifies original sessions/commands and
states this limit. I do not invent exit0 or equate a footer with a captured
exit scalar. Complete successful outputs, Make's dependent final footer,
fresh selected native0 proof below and artifact/hash checks support practical
local technical PASS; omitted exit metadata is not treated as a product failure
or a reason to repeat broad gates. No second make/book/render run occurred.

### Own selected30 at the frozen product

After explicit author lease return all12 commands below completed with actual
native exit0 in my tool receipts. Same explicit owned/reused warm environment:
`env DENO_DIR=/private/tmp/arc06-final-review.KTPUOz/deno XDG_CACHE_HOME=/private/tmp/arc06-final-review.KTPUOz/xdg`.
Every Rust command uses `cargo test --locked --all-features`; its remaining
argv is shown below. All selected tests pass with0 failed/ignored.

| Remaining Rust argv | Passed; filtered |
|---|---|
| `-p lykn-lang --lib analysis::lexical_owners::tests -- --nocapture` |14;1261 |
| `-p lykn-cli --test compile_validation_parity -- --nocapture` |3;0 |
| `-p lykn-cli --test semantic_roles anonymous_fn_statement_bodies_preserve_statement_and_value_roles -- --exact --nocapture` |1;61 |
| `-p lykn-cli --test semantic_roles exported_adt_pattern_fields_bind_and_read_once -- --exact --nocapture` |1;61 |
| `-p lykn-cli --test semantic_roles unexported_adt_pattern_fields_bind_and_read_once -- --exact --nocapture` |1;61 |
| `-p lykn-lang --lib expander::embedded::tests -- --nocapture` |4;1271 |
| `-p lykn-cli --bin lykn test_compiler::tests -- --nocapture` |1;258 |
| `-p lykn-cli --test plugin_create public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host -- --exact --nocapture` |1;10 |
| `-p lykn-cli --test plugins_add public_create_build_test_dist_add_and_nested_consumer_invocation -- --exact --nocapture` |1;14 |
| `-p lykn-cli --test plugins_add package_ambiguity_requires_exact_selectors_and_profiles_leave_bare_exports_available -- --exact --nocapture` |1;14 |

Two existing public JS controls were executed separately using
`deno test --config project.json -A --filter '<selector>' test/forms/semantic-roles.test.js`:
`public JavaScript compiler preserves shared semantic-role fixtures` passes1
with46 steps/15 filtered, and `public JavaScript compiler rejects a consumed
one-arm if` passes1/15 filtered. Actual changed ADT and fn fixture subprocesses
report runtime0 with expected stdout/empty stderr. These are product test
executions, not authored helper logic or new public-registry-version evidence.
The28 Rust tests plus2 Deno tests are the approved30 selected population.

Direct filename-headed receipts are
[final-composition-moving-release-review.raw](final-composition-moving-release-review.raw),
1756 lines, SHA256 `7fd152aa20541151293b1c5c17f80788b80f3b0594ca4e7168b4492cd9736893`.
Own before/after source binary hash is unchanged:
`1f76d7c29025a20819c1a5e47f326ce38759f83ebff3657229825ef8ca552a8c`,
matching the author's book before/after hash. Source7d/book2f tracked trees
were clean and no native session remained. All source/build/book-output leases
were returned before root's witness preparation.

### Applicability and exact witness readiness

**Local technical PASS at7d/book2f, with the author-exit receipt limit above.**
All28 S01–03 rows retain their complete explicit table disposition through
unchanged14 task patches, cumulative upstream review and fresh compiler/bridge/
generated-profile30 plus full current outputs. C5 own39 and earlier21/51/manual
public-v1/generated-local-v2 same-consumer, repeat/noop, integrity/refusal/recovery
and manifest/lock byte proof retain original inputs/attribution. Unchanged
installer/registry/generator/dist/cache logic justifies that retention; changed
compiler payloads/analysis/emitters receive current focused proof. Prior proof
is not called new Linux/manual execution. A06-05/06/07 code/help/guide/book
coherence, accepted S04/S05 and all previously stated scope limits remain.

I independently inspected complete committed44-line workflow and actual body
at e583bcb7bb552f95cc0ec525aa62d928c611a681/tree
fe9bb3196c85eb03bb411f37eace79e14593fa20, parent EXACT7d. It adds only
`.github/workflows/arc06-linux-witness.yml`; native product diff excluding
ONLY that path exits0 and both required trailers are adjacent. YAML SHA256 is
`1f6b4d8ee9c7de31f633fd94fea9e5a2d52694f14aab6a6bf13763613ca4ea65`.
Only the product pin differs from607. Same remote-v3 filter, read-only token,
single45-minute job, fixed Rust1.97/Deno2.9.6, frozen prerequisite, unchanged
full makecheck/package-list/tracked-clean semantics remain intact.

**e583 is technically ready for root's authorized ONE Ubuntu push/run under
the user's moving-stream continuation; actual7d Linux remains pending.**
There is no renewed stable-window or pin-only approval prerequisite. Root owns
final target divergence reconciliation before FF integration; this disposition
does not accept a future unreviewed combined tree. Canonical technical closure
awaits current Linux disposition. Arc06 rolling acceptance, P08-11 human
acceptance and D-2612-DWRT remain OPEN. Review/raw writes are frozen for CDC.

Root subsequently reports ordinary e583→remote-v3 push native0 and the single
[run49233551524](https://github.com/lykn-lang/lykn/actions/runs/49233551524)
in progress at exacte583. Complete official output/metadata and my independent
Linux disposition remain pending; no additional local gate is authorized here.

## Final exact-product platform disposition — PASS

Reviewer: same sole independent verifier, GPT-6.1-Sol/high. Date:2026-12-14 CST.
**Technical PASS at source7dcd8a74d322041a51e4a4eab07d8a7b7360f912/tree
8773904f85f5e4819c37709f0660b70dd1c31f6e and book2f/treea156.** The held
current Linux condition is met. I recommend CDC close the28 S01–03 technical
rows at these exact inputs and complete A06-05/06/07 technical delivery after
root's exact-input FF reconciliation. This is not rolling/human acceptance or
acceptance of a future unreviewed combined tree.

### Actual authorized Ubuntu witness

I independently inspected saved structured metadata and the complete official
archive for [run49233551524, attempt1](https://github.com/lykn-lang/lykn/actions/runs/49233551524).
It is a completed successful push run at exacte583bcb7bb552f95cc0ec525aa62d928c611a681,
with one successful witness job151462911685, started07:14:41Z and completed
07:18:07Z on2026-12-14. Every executed step concludes success. Root's native
watch receipt is0. This is the currently authorized single run, not a relabelled
old893 success or an additional local replay.

The archive's identity step records exacte583. Its exact-product guard
successfully compares HEAD to7d, excluding ONLY
`.github/workflows/arc06-linux-witness.yml`. The product is therefore the
same immutable7d reviewed above. Actual platform is Ubuntu26.04.1 LTS,
x86_64 GNU/Linux, kernel7.0.0-1020-azure; actual rustc1.97.0(2d8144b78),
Deno2.9.6 x86_64-unknown-linux-gnu, V8 15.0.245.2-rusty and TypeScript6.0.3.
The locked assertion-cache prerequisite executes with `--check=all
--frozen-lockfile --config project.json`, before unchanged `make check` with
NO_COLOR1/RUST_TEST_NOCAPTURE1.

Complete [official archive](final-integration-ubuntu-49233551524.zip) SHA256:
`fa1f6c691c3270bcdbd91052dc782de69f82f1e342394513345864e9e7b76459`.
[Structured metadata](final-integration-ubuntu-49233551524-metadata.json)
SHA256: `eaa9ddf39c01cd357eef11fc8d0c976bcb31a0c94a46b7cdcff1fa1e945b607b`.
I checked both durable hashes. Archive entry
`witness/12_Run unchanged canonical gate.txt` byte-compares equal to the
recovered gate text (native cmp0), SHA256
`807042ec26335cf0a2c91a29eb744dca245ffbfc0f7b1ce6981a2e4555d9a271`.
Native line count is12867, with the full-bar footer at12866. There is no
missing-tail substitution of step metadata for absent test output.

### Executed populations, packaging and preserved limits

The complete gate includes successful build/Clippy/format/syntax/lint217 files;
Rust109/259/1275 and all ordinary integration/doctest targets with0 failed.
Current affected targets include dist5 (both freshness/takeover controls),
hygiene18, semantic preparation5, parity3, semantic_roles62, lexical-owner14,
embedded-cache4, current bridge1, provider11, add15, local-override15,
package1, package-dist9, source-imports10 and scaffold2. Registry FS-root
refusal/scoped positives and actual two-frontend provider witness individually
pass in the full populations. Target associations come from actual blocks.
Main corpus finishes1661 passed (76 steps)/0 failed; documentation generation
reports22 files/482 blocks/15 skipped, then482 passed/0 failed. The final
gate line is `All checks passed (build + lint + test)` and the actual Actions
gate step succeeds.

`cargo package -p lykn-cli --list` succeeds and includes onboarding.rs,
test_compiler.rs, test-compile.lykn, test-resolve.lykn, bundled generator source/
templates/assets/config and the affected CLI tests. Final `git diff --exit-code`
succeeds with no tracked differences. Package inclusion and fixture dry-run
controls do not claim publication.

The preceding Mac/book/render success outputs, source-resident hash checks,
own30 actual native0 controls, cumulative upstream/14-patch preservation and
explicit prior39/21/51/manual public-local applicability remain intact. The
missing author Mac/book/render exit scalars stay a provenance qualification;
Linux status does not invent those receipts. No broad local gate, cold/public
consumer proof, source audit, native15 or UI repeat was performed for this
disposition. D-2612-FRJS's exact transported repair is exercised successfully
on both platforms. All28 technical row dispositions are now supported at7d/2f;
accepted S04's9 and S05's3 remain separately attributed. Earlier public-v1/
local-or-staged-v2, same-Rust-host, numeric-editor, source-freshness, cache/
concurrency, cross-file atomicity and Windows claim limits remain unchanged.

Root owns FF-only source/book integration and target preservation; CDC owns
canonical row closure/delivery records. A06-08/09 rolling closure, P08-11 human
acceptance and D-2612-DWRT remain OPEN. No source/book/Git/build/remote action
was taken by this reviewer. This sole final review append is frozen and its
write lease returned for CDC's named-path commit.

## Source promotion — local PASS ate974; normal release CI pending

Reviewer: same sole independent verifier, GPT-6.1-Sol/high. Date:2026-12-14 CST.
I read complete promotion07. The user explicitly authorized latest-GitHub
rebase/validation/release push and normal CI monitoring. This preserves prior
technical40/40 acceptance and rolling/human limits; it does not reopen slices
or introduce another witness/permission/stationary-tip requirement.

Exact producte974f7c21fa8a9df8ea6874197ae9646b6127103/tree
18cbe672c5f0b0ac7642a4ffc8e85f0a289597b1 is based on immutable
fede5999b6b40bc4e35637e7edf95ae759445345. My native oldba2..7d versus
fede..e974 range-diff has all14 ordered `=` and no task merges. Actual7d→e974
is exactly17 upstream files/1433 insertions/1 deletion, with README the sole
task-path intersection. Project config adds only the lib/htmx workspace/member
and htmx/ build alias. The new runtime package has no plugin descriptor.
Native comparisons show config/HTMX/test inputs equal upstreamfede and all
crates/packages/scripts/Make/AGENTS/workflows unchanged from accepted7d.

My integration inspection covered actual config/README delta, package metadata,
mod/browser entrypoints, initialization guard, cold-import test and browser
fixture interface/boundary. Root/CDC's full HTMX implementation read is retained
as their own upstream input review; I did not expand this into browser/API
parity acceptance. Import initialization is guarded without browser globals,
and the new member introduces no onboarding provider/command collision. The
upstream root README's older “no forms” prose differs from the library README's
implemented-form description; root acknowledged this nonblocking upstream
prose mismatch outside plugin promotion. No source correction was requested.

I inspected the actual [promotion full-gate raw](final-integration-promotion-make-check.raw)
and author record. Original complete start/completion objects were retained:
make session52176 has actual native exit0. Current output includes Rust
109/259/1275, ordinary affected targets, lint226 files, HTMX workspace build
and cold-import1/1, main1662 passed/76 steps/0 failed, docs482 passed/0 failed
with15 skipped, and the final build/lint/test footer. These are fresh e974
observations; earlier1661 results are not relabelled.

Published book remains exact2f/treea156. The fresh
[actual book-cwd raw](final-integration-promotion-book-doctest.raw) and original
complete session49386 receipt show native0,178 generated files/431 blocks/
19 skipped/431 passed/0 failed, including CLI chapter3/3. It used the absolute
checkout-resident source binary with ordinary DENO_DIR/XDG_CACHE_HOME unset.
No book edit, render, publication or UI/native15 repeat occurred. Historical
iteration06 missing exit scalars remain qualified; current receipts do not
retroactively rewrite them.

After explicit author lease return I ran the agreed4, each actual native0,
with the same explicit owned/reused warm DENO_DIR/XDG_CACHE_HOME prefix above:

| Actual argv after that environment prefix | Passing population |
|---|---|
| `bin/lykn test test/htmx/cold-import_test.lykn` |1 compiled test file/1 passed/0 failed. Browser-global/module-import safety; not network-cold registry evidence. |
| `cargo test --locked --all-features -p lykn-cli --bin lykn test_compiler::tests -- --nocapture` |1 passed/0 failed/0 ignored,258 filtered. |
| `cargo test --locked --all-features -p lykn-cli --test plugin_create public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host -- --exact --nocapture` |1 passed/0 failed/0 ignored,10 filtered. |
| `cargo test --locked --all-features -p lykn-cli --test plugins_add public_create_build_test_dist_add_and_nested_consumer_invocation -- --exact --nocapture` |1 passed/0 failed/0 ignored,14 filtered. |

Direct filename-headed receipts:
[final-composition-promotion-review.raw](final-composition-promotion-review.raw),
38 lines, SHA256 `4a3d25f9e557cc60558f3588245524ecd1df4f970dbbb1870b064f17e8dacf0a`.
Own before/after source binary SHA256 remains
`1f76d7c29025a20819c1a5e47f326ce38759f83ebff3657229825ef8ca552a8c`,
matching the current author's book hashes. Equal bytes to7d are expected with
unchanged compiled core; these are fresh observations against actuale974 config.
Sourcee974/book2f tracked states were clean, no command remained active, and
all source/build/book-output leases were returned before this planning append.

**Local promotion PASS ate974/book2f.** Prior39/30/21/51 and real public-v1/
generated-local-v2 same-consumer, repeat/noop, integrity/refusal/recovery and
manifest/lock byte controls retain their original identity through unchanged14
patches/core inputs. The new workspace route receives actual fresh import and
current bridge/provider/generated workflow proof. Existing28 technical rows,
S04/S05, A06-05/06/07 coherence and FRJS repair remain accepted with all earlier
scope limits. This is not new HTMX browser parity, publication or human UAT.

I read the existing complete normal ci.yml at exacte974. The release push
triggers six Ubuntu jobs: build/lint, Rust+JS+Lykn tests, docs, Rust integration
including ignored tests after fresh-artifacts, bundle-size and publishing
tests. Rust jobs pin1.97; most use Deno v2.x and bundle-size pins2.7.7, so
actual CI versions/results must be collected. No witness workflow is carried
or required. Root owns the already-authorized ordinary release push, final
target reconciliation and those actual CI receipts; current promotion remains
pending them. Rolling Arc06 A06-08/09, P08-11 human acceptance and DWRT stay
OPEN. This append/raw is frozen and its write lease returned to CDC.

## Normal-CI fixture repair — review PASS; replacement CI pending

Reviewer: same sole independent verifier, GPT-6.1-Sol/high. Date:2026-12-14 CST.
I read bounded08 completely. Publisheda6db990f0c0aff52c24b901abec7a4b07e46c0db
has tree18cbe672c5f0b0ac7642a4ffc8e85f0a289597b1, identical to validatede974.
The first [normal release run49334924259](https://github.com/lykn-lang/lykn/actions/runs/49334924259)
is retained as FAILURE, not promotion success. I independently read its saved
metadata and all three failing target tails: lint/docs/bundle-size succeed;
tests and publishing have plugins_add14 passed/1 failed, and Layer2 has13
passed/2 failed. Every generated-provider invocation reports actual4 passed/0
failed, but ANSI interrupts the exact plain receipt assertion atline87.
Layer2 also reports code26/ETXTBSY during the offline-precondition spawn atline51.
Actual CI FORCE_COLOR inheritance was not measured; ANSI itself is present.

The [official failed archive](source-promotion-49334924259.zip) and
[metadata](source-promotion-49334924259.json) remain unchanged; I verified their
SHA256 values5cd821ccddb0c0abeb140bb6f6e302d2babdac1bb2464e81c188ad59996ef3b0
and9b10eb71c77a8db92934e536a74dccc1ea5b2e3cf50d13ac5d697e553cc8d05d.
These observed failures establish a fixture boundary problem; no product
semantic failure is evidenced by them.

I inspected the entire immutable fix/body at
fc7b5277f0467d64f69f670f91fac3276b95eece/tree
0e9ab400f83f4e106d3e1f20b5690456e650c8e2, parent EXACTa6db. Only
crates/lykn-cli/tests/plugins_add.rs changes,17 insertions in new/run/
run_with_env. Native diff excluding ONLY that test path exits0; all15 test
bodies and assertions, including the strict generated4-pass string, are
unchanged. Required trailers are adjacent. I compared the existing neighbouring
plugin_create fixture: Unix external cp/null stdin/captured status and non-Unix
fs::copy fallback now match. Executable writes occur outside the parallel Rust
fixture process. Both child helpers set NO_COLOR1/remove FORCE_COLOR while
preserving cwd/argv/status, isolated DENO_DIR, plugin-context removal and selected
ARC06_SECRET values. No retry, sleep, serialization, ignored test, global env
mutation, ANSI stripping or looser assertion was introduced.

Author [forced-colour full-target raw](final-integration-fixture-plugins-add.raw)
and retained original session74780/final native0 receipt show all15 passed,
0 failed/ignored/filtered under `env FORCE_COLOR=1 cargo test --locked
--all-features -p lykn-cli --test plugins_add -- --nocapture`, with ordinary
parallelism. After explicit lease return I independently ran its two original
failure selectors with the same `env FORCE_COLOR=1 cargo test --locked
--all-features -p lykn-cli --test plugins_add` prefix and
`-- --exact --nocapture`: `public_create_build_test_dist_add_and_nested_consumer_invocation`
and `registry_only_add_flags_and_offline_preconditions_fail_before_mutation`.
Both actual native exits are0, each1 passed/0 failed/0 ignored/14 filtered.
No parent NO_COLOR override, duplicate15/full gate/book/render or remote action
was performed by me. Local macOS selected passes do not prove universal Linux
concurrency; unchanged replacement normal CI remains the decisive platform gate.

Direct filename-headed own receipts are
[final-composition-fixture-review.raw](final-composition-fixture-review.raw),
19 lines, SHA256 `19b51d940023ade0c3a7195809bc936951d0c9872fd81837bb61b2b1c1ccd27e`.
Source tracked state was clean, no native session remained, and all source/
Git/build/test leases were returned before this append.

**Bounded fixture repair review PASS atfc7.** Product/book implementation and
prior14-patch/40-row acceptance, full Mac/book/current workspace4, prior39/30/
21/51/public-local proof retain their established applicability. No source,
workflow, tool, permission or book behavior changed. Root owns the authorized
normal release push and all six replacement CI outcomes; source promotion is
not called complete until those actual outcomes are disposed. Rolling/human
A06-08/09, P08-11 and DWRT remain OPEN. This same-record append/raw is frozen
and its review-write lease returned to CDC.

## Terminal normal release-CI disposition — PASS

Same sole verifier, GPT-6.1-Sol/high;2026-12-14. I independently checked
[normal run49337164376](https://github.com/lykn-lang/lykn/actions/runs/49337164376):
metadata and all six checkout logs identify exactfc7b5277f0467d64f69f670f91fac3276b95eece.
All six jobs conclude SUCCESS,16:37:27Z–16:40:16Z; root's native watch is0.
The [official archive](source-promotion-49337164376.zip) and
[metadata](source-promotion-49337164376.json) byte-compare equal to the inspected
originals. Verified SHA256 values respectively:
`eb9b4fe384c603c220cb3856f19d62da4dd5d21107b393e1f78dc4aa70edb367`;
`29dca6d00428a77acbca956eec04dcdceb5a2b57972488e077c6955efbe970bf`.

I read all three repaired plugins_add blocks: each actual15 passed/0 failed/
0 ignored/0 filtered, including both original failure selectors. Complete
job tails confirm lint226, main1662/76 steps plus docs482, separate docs482,
Layer2 with ignored tests included, publishing pipeline and bundle-size gate
all pass. The fixture-only repair succeeds in the normal Linux parallel jobs
without weakening assertions or changing product/workflow scope. This is the
replacement run's proof; failed49334924259 remains preserved as FAILURE.

**Normal source-promotion CI condition is satisfied atfc7.** Prior exact-input
product/book and40-row technical acceptance remain applicable with their
recorded limits. No new local test, source audit, context, report or remote
action was performed for this disposition. Rolling A06-08/09, P08-11 human
acceptance and DWRT remain OPEN. This terminal append is frozen; review-write
lease returned to CDC for the final named-path checkpoint.
