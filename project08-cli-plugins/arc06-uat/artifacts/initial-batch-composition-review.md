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
