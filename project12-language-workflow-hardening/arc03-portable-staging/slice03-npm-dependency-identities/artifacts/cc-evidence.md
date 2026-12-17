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

## Phase 2 implementation and attempts, 2026-12-17

Read the dated 15:57 UTC release in slice-plan at planning 3a3e0f4b
against preserved initial 392199d7 and follow-up 0d6316c2 before edits.
Source and Book remained clean at their pinned baselines until release.
CC owns both trees until stable handoff. Created the absent source/Book
target/p12-a03/s03/cc01 roots after checking -e and -L. Original readiness
outputs remain untouched.

Source implements typed structural extraction, ordered literal-version
conflicts and contextual staging errors. Runtime, tooling and macro
metadata tested using the actual CLI. Added both source guides and both
Chapter30 lessons. No source config, Cargo, CI, snapshots, exports/files
or root/member propagation changes.

### Source attempts

Logs below are in SOURCE/target/p12-a03/s03/cc01.
- cargo test -p lykn-cli --lib config::tests::test_extract_npm_deps
  focused01.log exit101, 8/9 passed. Test incorrectly assumed alias order
  followed version ordering. Corrected the oracle to check both aliases
  and unchanged reverse-order equality. focused02.log exit0, 9/9.
- cargo test -p lykn-cli --test npm_dependency_metadata
  integration01.log exit0, 2/2. Checks actual dist for runtime/tooling/macro,
  exact generated dependencies, unchanged input, and contextual failures.
- make check check01.log exit2, Clippy result_large_err after the new
  DistError grew to 144 bytes. Boxed the typed source error.
- make check check02.log exit2 at rustfmt. cargo fmt --all changed only
  allowed source files.
- make check check03.log exit2 after Clippy/fmt succeeded, existing macro
  expansion returned OS EPERM. Direct candidate check reproduced this
  under sandbox execution.
- make check check04.log exit0 with narrowly escalated execution after
  the EPERM. Full build/lint/test passed, 487 documentation tests.
- make test-publishing publishing01.log exit0, 31 dist unit tests and
  the full CLI integration population, including the two new tests.
- make fresh-artifacts fresh01.log exit0, five workspace build packages.
  Candidate bin/lykn and target/release/lykn SHA256
  bfa7cdfb421499f76b3f525dda06a27f8b974b88a4ba15a2b94c5fbfed81893a.
- bin/lykn dist workspace-dist01.log exit0, five staged packages.
  package.json SHA256 lang
  cfb6533264f3fff9ff66854bca255e4aeaf8a2fccd233eeb02f8ba3e22cdad2d,
  browser 8946ca680c6eb615ddf720d6fa5b50b7eac3af59101b076320de23b8c35eb283,
  testing 04a7d4d3e16913743d83d4f559ebc422647fa53709672d3c4e24bbc258e532c9,
  htmx ff773ba0f5addc2d1e625542f53f83a6e308e502db111b1957d69eb61057ba0e,
  consl 329c44dc72464c3bbaedb4de64814fa0f3710d70893c4f82c60232b07988779f.

Important execution limitation. The source gates above used PATH
/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:$HOME/.cargo/bin:$PATH.
This inherited /opt/homebrew/bin/npm and node. Existing CLI publishing tests
probe npm and invoke pack when available, including when reached via
make check. CDC independently found actual npm/Node pack debug logs.
I did not directly invoke npm or Node, but the inherited PATH allowed their
execution contrary to the local execution restriction. Rust's successful
test capture does not expose per-pack output in these logs. Preserve these
attempts; source acceptance and closure await CDC reconciliation.
No further inherited-PATH gates were run.

### Actual consumer

producer01 has a root with no imports and a runtime member declaring both
astring aliases. The unmodified staged payload was copied to
/private/tmp/lykn-p12-a03-consumer-cc01/payload/npm-check. stage01.log exit0,
generated package.json contains only astring 1.9.0. The owning consumer
project.json has empty imports and nodeModulesDir auto. Candidate
bin/lykn run --no-prompt --cached-only payload/npm-check/mod.js from the
consumer exited 0 in run01.log. The copied warm Deno cache lives in
cc01/deno-cache01. diff -r -x node_modules against the staged package
returned 0 after execution. Deno created node_modules during execution.
The original baseline invalid-version run02 and bare-only successful
control remain in readiness01. A separately staged producer02 and complete
payload at /private/tmp/lykn-p12-a03-consumer-negative-cc01 produced the
expected assertion failure, run-negative01.log exit1, with no generated
payload edits. Platform and warm-cache limitations remain.

### Book attempts

Candidate bin/lykn test --docs with both absolute Chapter30 paths and
--fence lisp produced book-fences01.log exit0, 7 CLI blocks. Added one
structure example, preserved first output in Book cc01/fences01, reran
book-fences02.log exit0, 7 CLI plus 1 structure, 0 skipped. Generated
outputs retained in Book cc01/fences02. These are compile checks only.
The separate staged runtime proof above checks actual execution.
Book make test-build book-test01.log exit0, 15 tests passed plus fmt/clippy.
After CDC's immediate absent-path check and internal release, ran
make build-mdbook PUBLISH_CONTENT=target/p12-a03/s03/cc01/book01
with PATH /private/tmp/lykn-p12-a01-tools/bin:$HOME/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin.
render01.log exit0, HTML and EPUB complete, with the existing
mdbook-mermaid 0.5.0/0.5.4 compatibility warning. EPUB SHA256
baeee85c9831db43e767c8fa738bed13b727a9cc8cc670b09f2b6f3f8c3dd338.
HTML changed-page SHA256 36ee7648286a819587f6e00b9b0680910b3e54fb85eeae1f9e46177cc979e7af
and 0196c4e319ae8066b168f2a7c2f3931f1477f82e73d1f0e33b9b96a405108b93.
Full EPUB extracted to Book cc01/epub-unpacked01. Both changed pages,
the example text and relative 4-lykn-cli.html link and destination were
inspected in HTML and EPUB. Retain both formats and logs.

## Follow-up02, gate correction pass 1/5

Read complete cc-prompt-iteration02.md (09370103) and current slice plan,
ledger, both existing npm test bodies and Makefile dependencies before
execution. No product repair was required for this correction. The prior
check04/publishing01 are noncompliant historical attempts, with actual
retained npm launches in npm-policy-incident01. They cannot establish
policy-compliant acceptance. The irreversible launches remain recorded.

Native /usr/bin/which npm node with the exact prescribed PATH exited 1 with
no output. Every following source gate and child used this PATH with no
inherited suffix:
`/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`.
Known compiler macro sandbox EPERM required narrowly escalated execution.

- make check check05.log exit0, including 487 documentation tests.
- make test-publishing publishing02.log exit0, 31 dist unit tests and
  all CLI test binaries. Two conditional npm bodies did not run in each
  full gate. Cargo reports their early returns as ok.
- cargo test -p lykn-cli --test publishing_dry_run
  npm_dry_run_produces_expected_file_list -- --nocapture:
  npm-skip01.log exit0, explicit SKIP: npm not found on PATH.
- cargo test -p lykn-cli --test publishing_real_packages
  real_packages_dry_run_npm -- --nocapture:
  npm-skip02.log exit0, explicit SKIP: npm not found on PATH.
  Neither check constitutes a successful npm pack.
- make fresh-artifacts fresh02.log exit0 and bin/lykn dist
  workspace-dist02.log exit0. Binary and five manifest hashes match
  the earlier recorded values. No npm/Node invocation was added.
- After source commit 0dc1cd2377579995f76a2ec1f52c3ee879b821ec,
  make check-cited-paths citations01.log exit0, 64 documents and
  601 historical census citations.

Book commit 4b63c1ab13410bc13e0868a2b1785b3dba208407 retains the
unchanged reviewed candidate from before the correction. The previously
released render01 and its actual HTML/EPUB and href evidence remain
unchanged. No repeat render was performed. Both commits have the required
contiguous trailers. Source and Book status were clean after commits.

## Follow-up03 intake only

Read complete cc-prompt-iteration03.md (5b3f75ff), current slice plan,
ledger and CDC Review01, preserved original prompt and follow-ups01/02,
and the cited actual source and Book sections. Read Rust
rust-guidelines/guides/03-error-handling.md EH-14 in full, lines529–565.
The original full manifest and its recovered reading receipts remain above.
No claim of earlier compliance is added. Both tracked trees were clean
at intake, source 0dc1cd2377579995f76a2ec1f52c3ee879b821ec and
Book 4b63c1ab13410bc13e0868a2b1785b3dba208407, on the assigned branches.

### Four findings and proposed bounded repairs

1. N06. Book 5-project-structure.md:70–90 shows generator as an alias
   for astring, then points to the CLI staged example. dist.rs:1926–1956
   emits imports only when supplied, and stage_runtime:1223–1230 passes
   staged_imports. build_dist:2076–2086 creates that map only for plugin
   workspaces. Ordinary member imports generate npm identity metadata
   without preserving arbitrary runtime aliases. CDC Review01's actual
   cdc01/run01.log succeeds with canonical astring, while run-alias01.log
   fails on generator. Retain the custom identity example and explain
   its runtime mapping requirement and compile-only fence. Keep the
   canonical runnable astring lesson, without a consumer-map workaround.
2. N06. Book 4-lykn-cli.md:883–889 says no npm package installation.
   The actual cdc01/run01.log reports Initialize astring@1.9.0 and CDC
   inspected node_modules/astring pointing into .deno. main.rs:724–740
   selects the owning config for run, and :828–833 passes it to Deno.
   The example's nodeModulesDir auto prepares cached package files.
   Explain this preparation and the absence of a separate npm CLI or
   publication step. Preserve warm-cache and platform limitations.
3. N06/N07. Book 4-lykn-cli.md:645 starts the native addon h2 and
   :824 puts the pure-JS metadata h3 under it. Promote the metadata
   lesson to its own ordinary h2 and preserve native grants and trust
   material at :786–822. Review the complete rendered headings and
   relative chapter links in both HTML and EPUB.
4. N06. config.rs:482–495 exposes a fallible extract_npm_deps without
   an Errors section. EH-14 requires one for public fallible functions.
   Its Invalid variant names an unsupported target and alias; Conflict
   names a package and two distinct literal version requests. Parser
   :499–560 accepts explicit structural npm identities with optional
   subpaths, preserves internal ASCII spaces and does no range solving.
   Add only the public doc comment, with those two failure conditions.

No executable change is needed. Retain independently reproduced
executable gates at0dc1 only after proving the final source diff is
documentation-only. After a committed CDC release, use restricted PATH
and native which proof, fresh own-bin/five packages, fmt and committed
citation checks. Retest changed Book fences with both absolute docs
paths, preserve actual generated outputs, and render normal HTML/EPUB
to new cc02/book01 after CDC's immediate literal absence check. Retain
unchanged Book tooling test evidence if its subtree remains unchanged.
No missing required inputs found. No product edits, builds or renders
have occurred for03. Await CDC's committed dated phase2 release.

### Intake citation correction before release

CDC identified transposed line references in finding 4. Reread the actual
numbered source at0dc1. config.rs:458–475 defines NpmDependencyError,
including Invalid and Conflict. The private parser is :477–515.
The public function and its existing documentation are :517–524, with
error construction at :528–533 and :545–555. The previous :482 and
:499–560 references were inaccurate. The required # Errors section
belongs immediately before the public function at :521. This correction
was made after the initial readback and before any product edit or
build. The substantive finding remains unchanged.

## Follow-up03, documentation repair pass 2/5

After the citation correction above, CDC committed the dated 16:35 UTC
phase2 release at86c96e46. I read the checkpoint before edits. The only
source delta from0dc1 to8510 is seven Rustdoc comment lines in config.rs.
The public # Errors section documents Invalid and Conflict. No executable
source, tests or dependencies changed. The two Book lessons now distinguish
metadata aliases from ordinary staged runtime resolution, describe Deno
auto preparation, and give the metadata lesson its own h2. Existing native
lesson and grants remain untouched.

Native which npm node with the exact02 restricted PATH returned exit1
and no output. All new local source gates used that PATH without a suffix.
Source target/p12-a03/s03/cc02 contains fmt01.log exit0, fresh01.log
exit0, stage01.log exit0 and run01.log exit0 for the canonical relocated
consumer /private/tmp/lykn-p12-a03-consumer-cc02. The own binary reported
Initialize astring@1.9.0. Its staged payload is unedited. The warm cache
was copied into cc02/deno-cache01. The prior generator failure and
negative assertion remain at cdc01/cc01 respectively and still apply to
unchanged executable behavior. No alias workaround was added.

Source commit 8510de1eae6b72c888e7b26dcd583d61675cd5b6.
Committed citations01.log exit0, 64 documents/601 historical citations.
Post-commit fresh02.log and workspace-dist02.log exit0. Own bin/lykn and
target/release/lykn SHA256 e4fa2e300f3c43c51407c62af1fec84eca2943adbd465a1cbcd36d03f046faec.
Five package.json SHA256 values match the five values recorded above.
The prior full executable source gates and independent reproduction at0dc1
remain applicable because the source delta is only Rustdoc. Those gates
had two conditional npm bodies unrun per suite. The initial local
npm/Node incident remains noncompliant historical evidence.

book-fences01.log exit0, 8/8 compile checks, 7 CLI and 1 structure,
0 skipped. Actual generated output retained in Book cc02/fences01.
The generator fence checks compilation only. Canonical astring runtime
was separately exercised above. Book tool/config files did not change
from4b63; book-test01's 15 tests plus fmt/clippy remain applicable.
After CDC's immediate absence checks and release, the exact prescribed
make build-mdbook PUBLISH_CONTENT=target/p12-a03/s03/cc02/book01
ran with the restricted Book PATH. render01.log exit0, HTML and EPUB
complete with the mdbook-mermaid 0.5.0/0.5.4 warning. Extracted to
Book cc02/epub-unpacked01. Inspected both complete changed passages,
heading hierarchy, actual 4-lykn-cli.html relative link and destination
in HTML and EPUB, and EPUB navigation entries. EPUB SHA256
630681075bcfc7ac9af568ba815adc675d74634ab48d62e99f9dbd722cb17b3e;
HTML CLI 2748592979e005577d4c9a2f5f584051279721da773bed7ceb6bdfc1e29c692a,
structure e744a6565adf148a16a849f95390ad88cb8d35780129159998eb15d0b4eff8ac.

Book commit f745425741aa2d160ca338d4f7a09e910e89f9cd.
Both commits have the required contiguous trailers. Exact clean pair
yielded to CDC for independent review and delivery.
