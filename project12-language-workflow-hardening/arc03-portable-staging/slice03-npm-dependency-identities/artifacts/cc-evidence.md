# CC evidence — Slice03

## Phase 1 intake, 2026-12-17

CC OpenAI gpt-6-luna high. Initial assignment cc-prompt.md (392199d7).
During intake CDC issued cc-prompt-iteration01.md (0d6316c2), correcting
the version whitespace rule before any product edits. I read that complete
follow-up and current slice plan after issue. The original prompt remains
preserved. No implementation refinement has been executed, 0/5.

### Ownership and actual inputs

Inspected both AGENTS.md files and git status --short --branch / rev-parse HEAD
in both worktrees. Source /private/tmp/lykn-p12-a03-source branch
codex/p12-a03-source at 124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb;
Book /private/tmp/lykn-p12-a03-book branch codex/p12-a03-book at
a83053c500fed491f9fe17c513179dd235c55ac9. Both clean. Rechecked after
reading with the same results. Planning is shared; only this record is mine.
CDC owns the plan, ledger, release, review and integration. No product edits,
implementation helpers/tests, candidate gates or renders have occurred.

### Reading receipts

Read project12 project-plan.md and ledger.md, Arc03 arc-plan.md and ledger.md,
this slice-plan.md and ledger.md, complete initial prompt and follow-up,
project12 artifacts/assessment-and-design.md, and
backlog/full-stack-2026-12-16/README.md and handoff.md. Read the original
staging repro project/member/source inputs and referenced staging artifacts
under project12 artifacts/repros/staging. Read source
target/p12-a03/readiness01 npm-consumer01 and npm-control01 fixtures, their
generated manifests, stage/run logs including consumer run01/run02, control
run01, and fresh01.log. Baseline stage succeeds but emits astring 1.9.0/;
actual relocated run02 fails on invalid version, bare-only control runs.
The prior unsupported-option attempts remain evidence of usage errors.
Warm cache, ARM64 macOS and Deno 2.9.6 only. Baseline readiness is CDC's
observation and does not establish candidate behavior.

Read complete SKILL.md for collaboration-framework, project-management,
engineering-methods, work-verification, agent-coordination, testing,
rust-guidelines and javascript-deno-guidelines. Read project-management
guides README, 01, 02, 03 in full, including iteration filename preservation
and issuance. Read engineering-methods 01 roles/shared invariants 26–135 and
Autonomous Mode 330–554, and complete 07 implementation prompt authoring,
including required-reading and CC intake. Read work-verification 01, 02, 05,
testing 01, 03 and agent-coordination 02 in full. Read Rust error-handling
03 and anti-pattern 11 relevant to recoverable errors, borrowing, ordering
and propagation. Read JS/Deno anti-pattern 09 ID-33, no-node boundary 14
ID-05/06/07/24/26, and runtime basics 12-01 ID-13/17/23. These support
explicit Deno configuration and ESM imports; generated npm metadata is
a bounded source-owned publishing compatibility surface. No Node tooling or
handwritten JS helper is required.

Read source AGENTS.md, skills/lykn/SKILL.md, docs/philosophy.md and
docs/guides/09-anti-patterns.md in full. Read config.rs 1–100,390–490,
794–850 and caller search; dist.rs 1–142,850–953,1125–1294,
1918–2150 and workspace_packages 537–582. Read complete
tests/publishing_cross_package.rs and relevant stager controls in
dist_live_outputs.rs, source_module_imports.rs and plugins_package_dist.rs.
Read source guides 15-lykn-cli.md 1005–1105 and 10-project-structure.md
367–415, Makefile check/fresh-artifacts/test-publishing/citation targets,
main.rs cmd_run 736–845 and publish 983–1085. Ran the pinned baseline
bin/lykn run --help only. Read complete Book AGENTS.md, book.toml,
Makefile and both complete Chapter30 lessons 4-lykn-cli.md and
5-project-structure.md, including existing plugin/native examples.

Long combined tool output was truncated during reading. Recovered the
affected planning, skill-guide, source and Book sections in bounded
subsequent reads, including engineering-methods 01 441–554 and 07 451–end,
work-verification 05, testing 01/03, agent-coordination 02, project-management
02/03 and source plugin assertions 500–526. No candidate work preceded
these recovered reads. Conditional closing/review/retrospective guidance
will be loaded before those activities; CDC owns those records.

Verified runtime /private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno
reports 2.9.6 aarch64-apple-darwin. Book tools in
/private/tmp/lykn-p12-a01-tools/bin report mdbook 0.5.4, mdbook-epub 0.5.4,
mdbook-mermaid 0.17.1. Current book.toml config includes HTML and EPUB
renderers, with mermaid preprocessing. Cargo and rustc 1.95.0 were inspected.
No required input missing. Baseline bin SHA256
4033aad6ff81fb2a2f5e0cf7c8fc7302c928db2ec56186bb401ffa7c9e7f61a4
is the parent readiness witness, not a candidate artifact.

### Contract readback

config.rs:390–409 deserializes member identity/version/exports/imports/kind
and 417–439 reads root imports separately. dist.rs:537–580 reads each
member's deno.json without writing source config. config.rs:464–483
currently rfind('@') on the entire npm target, so a slash prefix becomes
part of the version and an @ in a subpath can move the delimiter. The
alias is not the registry name. Legacy ./packages/ prefix conversion uses
the alias without its trailing slash and ^member-version. Other targets
are ignored. Query rg -n extract_npm_deps crates/lykn-cli found production
dist.rs:1969, six config.rs tests at 797–845 and
tests/publishing_cross_package.rs:92. All callers must handle the Result.

dist.rs:1965–2004 builds dependencies and writes package.json. Introduce
typed invalid-target and conflict errors and preserve them in DistError
with package context. Parse scoped or unscoped identity before explicit
version and optional slash subpath. Empty trailing prefix is valid.
Reject malformed names/scopes and protocol-like versions, empty versions,
edge whitespace, controls and non-ASCII whitespace. Follow-up01 now permits
internal ASCII spaces verbatim, including range text. Identical literal
versions coalesce; different strings conflict even when semantically
equivalent. Ordered identities and ordered conflict witnesses make results
independent of insertion order. Legacy-derived and explicit identities
share this check. No registry lookup, semver solving, latest inference or
subpath export guarantee is implied.

dist.rs:1195–1229 copies payload, writes deno.json then package.json,
then optional plugin descriptor and build stamp. Macro staging
1236–1263 copies sources and writes its stub and both metadata files;
tooling 1267–1284 delegates to runtime. build_dist 2076–2143 validates
plugins, removes the old dist root, then stages sequentially and writes
the workspace file last. A metadata failure can leave partial output;
no rollback or old-dist preservation is promised. write_package_json
borrows the member config, and generated files belong to dist only.
staged_jsr_imports 867–951 uses root-owned aliases and public export
keys for plugin staging, passes registry imports through, and filters
non-workspace aliases. plugins_package_dist.rs:500–555 protects that
mapping and member metadata independently. Existing plugin, source
module and live-output tests remain relevant.

main.rs:736–740 chooses effective development config or find_config;
config.rs:629–678 writes an overlay only for a nonempty local overlay,
otherwise the raw owning config is used. main.rs:760–845 passes that
config to Deno, builds workspace Lykn sources, compiles standalone sources,
and passes .js through. Actual run --help lists --no-prompt,
--cached-only, --frozen and permission flags; it has no
--node-modules-dir. Set nodeModulesDir auto in the owning relocated
consumer config. main.rs:983–1014 propagates staging failure to nonzero
publish; 1038–1076 invokes npm only on publish, outside this work.
Metadata generation is Rust CLI staging, with no language grammar,
JS codegen or browser compiler change to mirror.

### Acceptance and intended checks

N01 covers scoped/unscoped bare, prefix, subpath and @ within subpath,
custom aliases and exact literal versions. N02 checks equal coalescing and
conflicts in both insertion orders, including legacy collisions and same/
different spaced ranges, with package, aliases and versions in errors.
N03 checks malformed/unversioned/protocol and edge-space/control failures,
ignored JSR/http, legacy conversion and runtime/tooling/macro metadata,
plugin preservation, contextual CLI nonzero and unchanged source bytes.
N04 needs actual new lykn dist, complete unedited payload relocated outside
source ancestry, an owning consumer config without imports, and execution
of the complete astring assertion with the supported flags. Distinguish
unit subpath/range structure from runtime-exported root 1.9.0. Retain
negative and positive controls without editing generated JS or manifests.
N05 requires focused Cargo tests, make check, make test-publishing,
make fresh-artifacts and committed make check-cited-paths, recording
actual counts, failures, own bin and five package hashes. N06 covers both
Book Chapter30 lessons and both source guides, including complete example
and accurate staged scope. N07 requires nonzero changed lisp fences,
separate actual consumer execution, make test-build and normal HTML/EPUB
with real resolved hrefs. N08 preserves intake, actual release, attempts,
clean paired commits and CDC independent review/retrospective. N09 and
N10 require CDC-owned exact integrated source/Book remote CI, Pages/latest
EPUB, fresh integrated artifacts, normal planning push/readback and closure.

After release use only allowed source config.rs, dist.rs, publishing test,
new npm_dependency_metadata.rs and two source guides, plus the two Book
lessons. No Cargo/CI, snapshot, exports/files, root/member propagation,
add/pins/locks or installer changes. Use source
target/p12-a03/s03/cc01 and Book target/p12-a03/s03/cc01 after checking
both paths absent including symlinks. Serialize builds and tests. All
authored helper/check/JSON/orchestration logic is Lykn, static configs are
data and Rust compiler integration tests are product tests. No Python,
npm/Node or Elixir execution. Retain reruns in fresh paths.

Planned focused cargo test -p lykn-cli --lib config::tests::test_extract_npm_deps
and cargo test -p lykn-cli --test npm_dependency_metadata, then make check,
make test-publishing, make fresh-artifacts. Commit only exact allowed
paths with both required trailers; run make check-cited-paths on committed
HEAD. Use candidate bin/lykn dist and actual relocated run, retaining logs
and generated outputs. For Book run the prompt's repeatable --docs
--fence lisp command with absolute paths and inspect actual generated
outputs before another docs run. Run make test-build. Before normal
make build-mdbook PUBLISH_CONTENT=target/p12-a03/s03/cc01/book01,
give CDC the literal absent path and wait for internal release. Capture
render01.log and inspect actual HTML and EPUB navigation and prose.
These commands are planned, unrun at this checkpoint.

### Yield

Phase 1 ready for CDC review. Source and Book pins remain clean as above.
Await committed dated phase 2 release in slice-plan.md before product edits.
