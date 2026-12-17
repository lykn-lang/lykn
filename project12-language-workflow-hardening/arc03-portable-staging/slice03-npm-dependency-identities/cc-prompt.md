# CC assignment — Arc03 Slice03 npm dependency identities

Issued2026-12-17, initial prompt, preserved after issue. This is the first
executed slice (S03→S01→S02→S04), not a renumbering. You are the Operator-selected
CC **OpenAI gpt-6-luna, high**, fresh context. CDC is **gpt-6.1-sol, high**.
Whole Arc03 Autonomous authority is already given; internal checkpoints do not
require another Operator confirmation. You implement source and paired Book;
CDC independently verifies and owns integration. Stop at this assignment's
handoff, not at an unverified claim of completion. No role substitutions.

## 1. Homes, immutable inputs and first STOP

- SOURCE=/private/tmp/lykn-p12-a03-source, codex/p12-a03-source,
  baseline124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb.
- BOOK=/private/tmp/lykn-p12-a03-book, codex/p12-a03-book,
  baselinea83053c500fed491f9fe17c513179dd235c55ac9.
- PLAN=/Users/oubiwann/lab/lykn/lang/.worktrees/planning,
  project12-language-workflow-hardening/arc03-portable-staging/
  slice03-npm-dependency-identities (SLICE below).
- Deno2.9.6=/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno;
  Cargo tools in ~/.cargo/bin; existing compatible Book tools in
  /private/tmp/lykn-p12-a01-tools/bin. Verify versions/current Book config.

**PHASE1 INTAKE ONLY.** Inspect worktree/branch/status and both AGENTS. Read all
required material below, recover every truncation. Record actual full/section
receipts, source-cited contract readback, planned discriminating commands and
missing inputs in SLICE/artifacts/cc-evidence.md. Source/Book must remain tracked
clean at pinned inputs. Do not edit product, author implementation helpers/tests,
run candidate gates or render before CDC reviews and commits the explicit phase2
release in slice-plan.md. Reading existing baseline outputs is permitted.
Yield with receipts and exact clean pins. A checklist without actual readback is
insufficient. No assertion that later reading happened before earlier edits.

## 2. Required-reading manifest and how to report it

Resolve host skills through the installed catalog; do not fabricate paths or
install substitutes. Paths below are relative to that root. Read a named
SKILL fully; follow its relevant routed guides, respecting the selected scope.
List actual read ranges/headings, truncations recovered and rule application.

FULL required planning: project12 project-plan.md and ledger.md; Arc03
arc-plan.md and ledger.md; this slice-plan.md, ledger.md and complete prompt;
project12 artifacts/assessment-and-design.md; backlog/full-stack-2026-12-16/
README.md and handoff.md.
DATA required: original staging repro config/member/source inputs referenced
by that packet and project12 artifacts/repros/staging; source readiness01
npm-consumer01 and npm-control01 fixtures, their
stage/run logs and generated manifests described in section4. Do not claim an
unread entire historical backlog. Other arcs are reference-only unless a cited
invariant or discovered failure needs their exact owning evidence.

FULL required skills: collaboration-framework, project-management,
engineering-methods, work-verification, agent-coordination, testing,
rust-guidelines, javascript-deno-guidelines. Their relevant routes include:
- project-management/guides/README.md,01-scales-of-work.md,
  02-canonical-planning-worktree.md,03-planning-top-down.md; iteration filename /
  preservation and issuing/executing sections before any follow-up.
- engineering-methods/guides/01-engineering-methodology.md roles/shared
  invariants (lines26–135), Autonomous Mode (330–554); full
  07-implementation-prompt-authoring.md, including intake/source-cited readback.
- work-verification/guides/01-ledger-discipline.md and02-evidence-strength.md;
  plus05-independent-verification.md. No acceptance
  from CC attestation; close guides conditional before authoring a close record.
- testing routed discipline/validation guides; agent-coordination context
  packet guide. Rust error handling and anti-pattern guidance relevant to
  recoverable typed errors, borrowed inputs, deterministic collections and
  context propagation; cite actual installed guide/IDs, not guessed labels.
  JavaScript/Deno guidance applies to actual consumer/config semantics; no new
  handwritten JS helper. Source-owned staged npm metadata is an explicit
  contextual exception to a generic no-package.json project preference, not
  permission to introduce Node tooling.

FULL required source: AGENTS.md; skills/lykn/SKILL.md; docs/philosophy.md;
docs/guides/09-anti-patterns.md. SECTION required source:
- config.rs PackageConfig/ProjectConfig, extract_npm_deps and all tests/callers:
  crates/lykn-cli/src/config.rs baseline1–100,390–490,794–850.
- crates/lykn-cli/src/dist.rs error types1–142; staged_jsr_imports850–953;
  rewrite/stage runtime/macro/tooling1125–1294; metadata/build_dist1918–2150.
  Read any omitted caller context needed to explain actual propagation.
- FULL crates/lykn-cli/tests/publishing_cross_package.rs and relevant actual
  stager controls in dist_live_outputs.rs, source_module_imports.rs,
  plugins_package_dist.rs. Query all extract_npm_deps callers independently.
- docs/guides/15-lykn-cli.md distribution/publishing sections (baseline1005–1105),
  docs/guides/10-project-structure.md dependency/package sections367–415;
  Makefile check/fresh-artifacts/test-publishing/citation targets; main.rs
  cmd_run736–835 and npm publish983–1085; actual lykn run --help.

FULL required Book: AGENTS.md, book.toml, Makefile;
src/part6/chapter30/4-lykn-cli.md and5-project-structure.md. Read their complete
context, including existing plugin/native lessons, not only edit hunk.
CONDITIONAL: code-review/closing/methodology-stewardship guides before their
dependent activities; effective renderer/source/API docs if a new issue needs
them. Stop and report genuinely missing required inputs; useful independent
reading may continue. No extra unrelated whole-project history loading.

Readback must cite actual source locations for: last-@ bug; every helper caller;
runtime/macro/tooling write order and partial-output semantics; raw config
ownership; no source config mutation; existing plugin/JSR protection; actual
lykn run config choice; supported flags/auto policy; why native stager changes
do not need mirrored JS/browser compiler edits. Name all ten acceptance rows,
paired Book files, output/index ownership, exact test oracles and exclusions.

## 3. Binding result and implementation recipe

Only change this bounded dependency metadata contract. Allowed product paths:
crates/lykn-cli/src/config.rs; crates/lykn-cli/src/dist.rs;
crates/lykn-cli/tests/publishing_cross_package.rs;
new crates/lykn-cli/tests/npm_dependency_metadata.rs;
docs/guides/15-lykn-cli.md; docs/guides/10-project-structure.md;
Book src/part6/chapter30/4-lykn-cli.md and5-project-structure.md.
Inline unit tests in config.rs are appropriate. No dependency/Cargo/config/CI
changes, snapshots, generated JS/maps, public exports/main/files edits, root /
member import propagation, add selectors/pins/locks, native installer or JS
rewrite redesign. Surface a necessary extra product path before editing it.

1. Make extract_npm_deps return a Result of deterministic unique dependency
   pairs and a named typed NpmDependencyError (thiserror is already available).
   Borrow import inputs. A small private parser separates identity first:
   unscoped NAME@VERSION or scoped @SCOPE/NAME@VERSION, then optional slash /
   subpath. Alias key does not become registry identity. An @ inside subpath
   must not become the version delimiter. A trailing slash is not version text.
2. Require explicit nonempty version. Reject malformed/empty name or scope,
   unversioned npm targets, whitespace/control-bearing identity/version and
   URL/protocol-like version shapes (colon, backslash, query, fragment or percent
   escape), with a typed unsupported/invalid-specifier error including alias
   and target. Do not build a semver resolver or comprehensive npm name audit.
   Preserve admissible version text exactly, including existing caret/tilde,
   range operators and tags; no latest inference, range intersection or fetch.
   Subpath normalization is structural; it does not prove a registry package
   exports every named subpath. Empty trailing prefix is valid.
3. Same package plus identical version text coalesces once. Same package plus
   different version strings fails, including both aliases/versions and package
   in useful error context; no insertion-order winner. Use ordered data so
   output/error presentation is deterministic. Test reverse insertion orders.
4. Preserve non-npm JSR/http exclusions and existing ./packages/ prefix-to-
   @lykn/name ^packageversion conversion. Apply collision handling coherently
   when a legacy-derived identity meets an explicit npm identity. No invented
   JSR conversion. Preserve plugin/JSR runtime import admission semantics.
5. write_package_json propagates failure through a contextual DistError with
   package name; update ALL callers including publishing_cross_package.rs.
   Runtime, macro and tooling metadata writers share this path. Source config
   bytes remain unchanged. build_dist clears/stages incrementally, so error
   can leave partial output; no transactional rollback/preserved-old-dist claim.
6. Explain this bounded member-declaration/registry-identity behavior in both
   source guides and both Book lessons. Do not imply S01/S02 root/member fixes
   already exist, or npm pack/publish readiness. No product planning internals.

## 4. Source-grounded red and actual consumer oracle

Parent readiness is preserved at SOURCE/target/p12-a03/readiness01/. Fresh own
baseline bin/five packages SHA2564033aad6ff81fb2a2f5e0cf7c8fc7302c928db2ec56186bb401ffa7c9e7f61a4.
npm-consumer01 member has name @p12/npm-check/version0.0.0/exports./mod.js,
kind runtime and imports as follows; root project has that workspace and no
imports. Its complete mod.lykn is:

```lisp
(import "astring" (generate))
(bind result (generate (obj :type "Literal" :value 42)))
(if (!= result "42") (throw (new Error "Expected astring to generate 42")))
```

```json
{"astring":"npm:astring@1.9.0","astring/":"npm:astring@1.9.0/"}
```

Actual baseline lykn dist exits0 but generated package.json stores1.9.0/.
Whole unedited dist payload copied into an outside-ancestry consumer with own
project.json workspace ./payload/npm-check, nodeModulesDir auto and imports{}.
Actual supported lykn run --no-prompt --cached-only payload/npm-check/mod.js
exits1 invalid-version1.9.0/ (npm-consumer-run02.log). Separate bare-only control
uses identical program/payload procedure and exits0 (npm-control-run01.log).
Owned deno-cache01 is a warm copy, not a cold-fetch claim. Earlier deno info
--cached-only and lykn run --node-modules-dir usage failures remain recorded;
those flags are unsupported. Put auto policy in owning consumer config.

After release create new cc01 fixtures and repeat discriminating red/green /
negative controls, using actual newly built task bin and whole unedited staged
payload outside source ancestry. No hand-written generated JS, patched
generated manifest or consumer import-map workaround. Astring1.9.0 exports
root only: do not teach fictitious astring subpath as runtime-public. Structural
unit subpaths and actual exported-package subpath are different claims.

Required tests: scoped/unscoped identities, bare/prefix/subpath and @-in-path;
literal versions; custom aliases; duplicates/order reversal; conflicting
versions both orders; malformed/missing versions/protocol shapes; JSR/http
ignored; legacy workspace preserved/collision; contextual CLI nonzero and
unchanged source configs. New Rust integration tests must invoke real lykn dist
and inspect actual generated metadata, not merely duplicate helper logic.
Exercise runtime/tooling/macro metadata applicability and existing plugin gates.
Keep prior root omission and export/files defects explicitly outside this
slice rather than fixing them through fixture-specific generated edits.

## 5. Book lesson and exact gate plan

CLI chapter teaches a complete program and actual staged dependency consumer,
with static root/member/consumer config, correct Lykn commands and explicit
trust/cache/platform limits. Structure lesson distinguishes aliases from
registry package identities and points to the concrete CLI lesson. Functional
cross-chapter links use actual rendered chapter.html targets plus section-name
prose; .md/# fragments are not assumed EPUB-compatible. Verify both formats.
Use lisp fence tags. Bare program fence joins normal compilation; separate
real staged/runtime assertion is mandatory, with no implicit paired-output eval
or capability grants. Preserve existing plugin/native programs and their claims.

Use SOURCE/target/p12-a03/s03/cc01 for source logs/fixtures and
BOOK/target/p12-a03/s03/cc01 for Book artifacts. Check -e and -L absence before
first creating either owned attempt root; preserve readiness01 and every prior
attempt. New rerun uses cc01/check02, render02 etc, never overwrites retained
outputs. All authored helper/validator/JSON/command-construction logic is Lykn;
static config fixtures are data, compiler Rust integration tests are product
tests. Native direct CLI/simple lifecycle is permitted, not shell scripting as
a substitute implementation. No Python, npm/Node or Elixir execution.

After code: focused cargo tests for normalizer/new integration, then
make check (includes docs) and make test-publishing; no skipped gates or automatic
snapshot acceptance. Fresh make fresh-artifacts provides own bin/five package
outputs; record exact commit plus bin/release hashes. Keep generated outputs
ignored under target/bin owners. After explicit product commits run
make check-cited-paths against committed HEAD; no citation census expansion.
Serialize all same-tree builds/install/gates. Record actual denominators,
unexpected failures and reruns, not just final exit0.

Changed Book fences through actual candidate binary (absolute Book file paths):

```sh
/private/tmp/lykn-p12-a03-source/bin/lykn test --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter30/4-lykn-cli.md --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter30/5-project-structure.md --fence lisp
```

Actual test --help confirms repeatable --docs; a second positional argument
would select corpus. Never accept zero selected. Capture each exit/count/expected failure and compile /
runtime population separately. Docs generated output lives under actual config
parent target, not necessarily requested --out-dir; inspect/copy the actual
successful output into fresh BOOK/target/p12-a03/s03/cc01/fences01 before a
subsequent docs run can replace it. No stale artifact inference.

Run Book make test-build (formatter/clippy/tests), and normal HTML+EPUB using
current unchanged renderer config. Before render send CDC exact absent literal
path for an independent immediate -e/-L check and await internal release:

```sh
make build-mdbook PUBLISH_CONTENT=target/p12-a03/s03/cc01/book01 > target/p12-a03/s03/cc01/render01.log 2>&1
```

Run from BOOK with verified tools on PATH; this target builds normal HTML and
EPUB, not Calibre PDF. Never run clean-all over retained outputs. Review actual
rendered prose/fences/TOC and resolve changed href destinations in both HTML and
unpacked EPUB. Use Lykn for any authored extraction/check logic. Retain actual
HTML, EPUB, extraction and logs with hashes. Any network/cache/tool restriction
must be retained/resolved through narrowly authorized setup, not broad product
grants. No native dependency added to global Book fence gate.

## 6. Evidence, commit/yield and delivered endpoint

Keep SLICE/artifacts/cc-evidence.md as your single canonical contributor record:
intake receipts/readback, exact inputs/commands/exit/count/hash/output paths,
failures, source/Book pins, expected negatives, limits and clean ownership yield.
Supporting authored Lykn fixtures may live beside it when reconstruction needs
them. No new blanket inventory/report or acceptance/retrospective fabrication.
CDC alone edits governing planning records; coordinate cc-evidence writes.
No external messages. Do not fetch/rebase/integrate/push or change refs beyond
your exact product commits; CDC owns synchronization.

Commit explicit allowed source and Book paths separately, with contiguous:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Use git commit --only followed by exact paths, never blanket staging or index
adoption. Book metadata permissions may need narrow escalated Git execution,
already authorized by paired Book work. Preserve others' files/index. Yield
stable exact clean source/Book pair and transfer exclusive mutation/build/index
ownership to CDC before independent review. Proposed-done is not acceptance.
No edits after yield until numbered preserved follow-up. Maximum five follow-up
assignments; all failures/prompts/attempts survive. Clarifications after intake
cannot be relabelled pre-edit reading.

CDC independently reviews/reproduces all N01–N08 source/prose/actual artifacts.
Then standing N09/N10: fresh lang main/release0.6/planning and Bookmain refs,
preserved recovery/necessary explicit rebase and composition revalidation;
FF-only normal source release0.6 and Bookmain push; exact source CI plus actual
public Pages/latest EPUB success; fresh integrated own-bin/packages/consumer;
normal planning push/readback with foreign work preserved; formal ten-row
slice close/verification/retro/bubble-up. Only then dispatch S01. Source-only
acceptance with Book delayed is forbidden. No force/merge/registry publication,
tags, unrelated propagation, Arc04 or waiver of future artifact preservation.
