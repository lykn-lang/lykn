# CC phase 1 intake — 2026-12-17

Read-first checkpoint only. No product edits, helper/test authorship, candidate execution or renders. The evidence below is CC readback and a proposed command/oracle plan. CDC owns independent review and the committed phase 2 release. All R01–R10 remain open for acceptance.

## Homes and receipts

Source /private/tmp/lykn-p12-a03-source, codex/p12-a03-source, HEAD 8510de1eae6b72c888e7b26dcd583d61675cd5b6. Book /private/tmp/lykn-p12-a03-book, codex/p12-a03-book, HEAD f745425741aa2d160ca338d4f7a09e910e89f9cd. Both git status --short --branch outputs contain only the branch line. Both rev-parse HEAD outputs match. No refs changed.

The following are the intake text extents. Paths in the source and Book lists are relative to the pinned homes above. Planning paths are under lang/.worktrees/planning/project12-language-workflow-hardening unless identified otherwise.

- Full project-plan.md, ledger.md, artifacts/assessment-and-design.md, arc03-portable-staging/arc-plan.md and ledger.md, and the entire slice01-root-runtime-imports open set, including this issued cc-prompt.md, slice-plan.md and ledger.md. Read accepted slice03-npm-dependency-identities closing report, independent verification and preserved policy correction. Original backlog/full-stack-2026-12-16 README, handoff and referenced staging inputs were read. Earlier unrelated project history was excluded.
- Full host SKILL.md for collaboration-framework, project-management, engineering-methods, work-verification, agent-coordination, testing, rust-guidelines and javascript-deno-guidelines. Routed project-management README and guides 01–03, including iteration naming/preservation and issuing/executing; engineering-methods 01 lines 26–135 and 330–554 and full 07; work-verification 01/02/05, testing discipline/validation 01/03 and agent-coordination 02. Rust error-handling, API and anti-pattern guides were consulted for EH, API and AP patterns. Conditional code-review and methodology-stewardship SKILL.md read for later review/closure. Closing 04/05 belong to CDC closure.
- Source AGENTS.md, skills/lykn/SKILL.md, docs/philosophy.md, docs/guides/09-anti-patterns.md in full. config.rs definitions, readers, constructors, npm normalizer and tests. dist.rs error types, workspace ownership, staging, copying, imports, metadata, build orchestration, inline fixtures and snapshots. All staging/metadata call sites queried with rg. CLI integration tests dist_live_outputs.rs, source_module_imports.rs, plugins_package_dist.rs, npm_dependency_metadata.rs, publishing_cross_package.rs, publishing_dry_run.rs and publishing_real_packages.rs read, as were main.rs run/publish and native config selection.
- Source docs/guides/10-project-structure.md dependency/staging and 15-lykn-cli.md distribution/publishing/native sections; Makefile check, fresh-artifacts, test-publishing and citation targets. Book AGENTS.md, book.toml, Makefile and four full chapters named below. Original retained Mycelium native app README, project.json and actual turso-smoke/mod.lykn and owning inputs, original staging workflow-checks.lykn and configs were read. Current Book native recipe and loader-specific limits were compared with the original program.
- Readiness evidence under /private/tmp/lykn-p12-a03-s01-readiness01, including stage8510.log and run8510.log, generated root and relocated config; /private/tmp/lykn-p12-a03-policy-readiness01 six JSON forms and logs; source target/p12-a03/shared-readiness01 configs and compile-helper01/compile-main01/compile-root01/member-precedence01/root-fallback01 logs. These are prior readiness outputs, not candidate results. Original whole-dist relocation in /private/tmp/lykn-p12-a03-relocated01 failed resolving @tursodatabase/database in storage.js after stage succeeded.
- Native PATH and versions were checked without invoking npm or Node. Source bin/lykn SHA256 e4fa2e300f3c43c51407c62af1fec84eca2943adbd465a1cbcd36d03f046faec; Deno 2.9.6 aarch64-apple-darwin, rustc/cargo 1.97.0. Book tools under /private/tmp/lykn-p12-a01-tools/bin report mdbook 0.5.4, mermaid 0.17.1 and epub 0.5.4. The Book tool PATH uses that explicit prefix. /usr/bin/which npm node exits 1 with no output under the restricted native PATH. This checks existing tool identity, without building a candidate.

## Behavioral readback

### Config and stage ownership

- config.rs:390–426 defines PackageConfig imports and ProjectConfig workspace/imports only. read_project_config deserializes the raw project file, so nodeModulesDir and other root fields are discarded. effective_from_root at 615–655 overlays project.local.json imports with local wins for development. dist.rs:2090ff deliberately reads raw config; preserving this boundary prevents local development links reaching distribution. main.rs:732ff selects effective Deno config when overlay requires it; cmd_run at 760ff handles JS and Lykn builds and passes runtime flags. publish at 983ff and 1121ff invokes build_dist; JSR reads generated project.json, npm invokes external npm. No publish command is an intake check.
- dist.rs:875ff staged_jsr_imports translates local public exports to JSR identities for plugin workspaces while keeping external JSR/npm targets. build_dist at 2090–2155 chooses Some(staged_imports) only when a plugin exists, validates plugin routing, then clears the dist root, stages members in order, writes root metadata last. Partial output can remain on later failure. Runtime at 1175–1240 uses that Option both for deno.json imports and as the byte-preservation switch for JS copying. Tooling at 1276ff delegates to runtime. Ordinary root propagation must use a separate value so Some does not disable existing rewrite_imports behavior. Macro at 1244ff copies source/stubs and writes its own metadata. Preserve all plugin validation, public-export translation, byte copying and macro policies.
- rewrite_imports at 1143ff rewrites quoted prefix aliases whose values begin ./packages/ or ./target/lykn/build/ to @lykn/<alias>/; it does not presently rewrite lib/ spellings. A staged root compatibility entry must resolve each emitted alias to its same owner; an incompatible explicit key is an error. Preserve ordinary rewriting and relative-source and plugin paths.
- workspace_packages at 545ff validates member paths and package identity. live_js_outputs at 978ff and package_js_outputs at 1019ff describe current admitted output, rather than all files in a stale build directory. source_module_inventory at 1302ff and resolve_source_module_specifier at 1358ff handle source suffix/output identity and reject collisions/escapes/nested ownership. Source/build copying through 1498–1710 excludes nested members and copies only current live outputs. Canonical nested ownership must be checked against the registered member; explicit root target symlinks and handwritten JS paths need confinement checks as well. Exact .lykn/.lyk targets map to owned .js, live handwritten JS remains JS, and prefixes mirror the staged owner. Accept packages/, lib/ and target/lykn/build/<short>/ only where registered and representable. Omit known macro-module local defaults. Reject missing, stale, absolute/file, traversal, symlink, ambiguous, unsupported and colliding targets with config/alias/target context. Never invent mod.js or copy arbitrary root files.
- Root inputs are raw imports and explicit nodeModulesDir only. External npm/jsr/http(s) targets remain literal without graph inference. No root tasks, lint, permission, lock, plugin-dev or overlay ingestion. The six Deno 2.9.6 readiness forms auto/manual/none/true/false/null all exited 0, with boolean deprecation warnings. Missing/null retain default without inventing auto. Optional JSON value transport keeps native rejection of unsupported forms. Update all actual ProjectConfig literals at config.rs:846,859,869 and the effective merge behavior as needed.
- write_deno_json at 1926ff receives optional staged imports; write_package_json at 1973ff invokes extract_npm_deps on member imports; write_dist_project_json at 2021ff currently emits workspace alone. stage_runtime 1223/1230 and stage_macro_module 1268/1269 are the metadata callers, stage_tooling delegates runtime, build_dist calls runtime/macro/tooling and finally root writer. Preserve macro/plugin policies. Ordinary runtime/tooling npm metadata merges root external npm defaults with member declarations by exact key, member wins before one normalizer call. Local root edges never enter legacy registry conversion. Existing member ./packages/ prefix conversion remains.
- config.rs:458–565 defines NpmDependencyError::Invalid and Conflict and extract_npm_deps. Scoped names and explicit literal versions are parsed separately from subpaths, equal versions coalesce, conflicting literal versions fail deterministically through ordered maps/sets, unsupported npm forms return typed errors. Non-npm values are ignored except the existing member legacy key-ending-slash ./packages/ conversion to @lykn/<alias> with ^member.version. Tests at 877–1028 cover scoped/subpath, order, legacy conflict and invalid forms. An exact-key non-npm member override must remove that root npm default before normalization. Preserve the accepted parser and contextual error chain.
- This is native Rust staging and metadata generation. The public JS/browser compiler mirrors compiler behavior and does not own Rust filesystem staging or distribution metadata, so no compiler mirror change follows. Member runtime import propagation is S02. Public exports/main/files is S04. Browser assets and Chapter39 remain outside this slice.

### Original consumer and teaching

The original app root project.json has auto, Turso bare/prefix 0.8.4, build-namespace app alias and development fields. Stage exit 0 produces a root with workspace only; relocated run exit 1 fails at storage.js:4:23. The 35 retained workflow checks exercise the actual HTTP workflow. The native demo separately tests create/query and fresh readonly reopen with fileMustExist. Use the actual macOS ARM64 library, cached Deno and explicit loader environment names NAPI_RS_NATIVE_LIBRARY_PATH, NAPI_RS_ENFORCE_VERSION_CHECK, NAPI_RS_FORCE_WASI. Scope FFI to that library and reads/writes to owned paths, HTTP to 127.0.0.1, deny run. Native code has OS privileges and its database I/O is outside Deno's filesystem scopes. Distinguish missing mapping, denied FFI and scoped success. Check absent-DB failure without creation. Deno may prepare cached node_modules. No browser acceptance or npm pack claim.

The four Book paths are src/part6/chapter30/4-lykn-cli.md, src/part6/chapter30/5-project-structure.md, src/part6/chapter31/5-deployment.md, and src/part8/chapter38/6-deploy.md. Teach raw root defaults, explicit native policy, whole workspace relocation, and honest member/library limits. Correct S03's root npm inheritance statement while preserving the outstanding member runtime limitation. Chapter31 needs a complete runnable local/root example, assertions and actual staging/relocation commands. Chapter38 needs only the runtime graph versus browser assets distinction and real Chapter31 .html link plus section name. Existing Chapter38 directory compile remains Arc04-owned. Chapter30's native recipe distinguishes raw/effective config and scopes its actual selected library; do not promise native installation on every platform. Cross-format links use real chapter .html paths and explicit section names.

## Commands and discriminating plan after release

Every source Cargo/Make/test/consumer command will explicitly use PATH=/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin. No inherited suffix. First /usr/bin/which npm node must exit 1 with empty output. Book adds /private/tmp/lykn-p12-a01-tools/bin as explicit prefix. No Python, Node/npm or Elixir execution. Authored helpers, fixtures, orchestration and JSON logic must be Lykn. Shell is direct invocation/simple lifecycle only. No fake binaries or test filters to hide behavior.

- R01 — CDC reviews this actual readback and commits phase 2 release in slice-plan before any dependent work. Preserve both clean pins until then. No missing input currently identified.
- R02 — Stage a fresh complete fixture; inspect generated root and run native Deno policy controls for absent/null/auto/manual/none/boolean. Poison overlay/dev fields and compare source bytes; no root tasks/lint/permissions or local macro defaults in staged output. No default auto injection.
- R03 — Fresh candidate bin/lykn dist; copy entire dist outside source ancestry to a new /private/tmp/lykn-p12-a03-s01-cc01-* home. Run complete Lykn-authored local exact/source-suffix and prefix/build namespace program, asserting 42. Cover packages/ and lib/, owned .lykn/.lyk and supported handwritten JS; inspect legacy rewritten @lykn alias and matching root map. Negative fixtures cover stale/missing, absolute/file/traversal/symlink, nested owner and generated-key collision, asserting contextual failures. Relative control and existing plugin byte preservation remain protected. No generated edits or consumer import map.
- R04 — Inspect generated npm metadata for pinned bare/prefix Turso once, scoped/subpath, exact-key member selection before normalization, distinct-key version conflict, non-npm exclusion and member legacy conversion. Separate plugin/macro controls. Test both successful artifacts and contextual errors, with no npm execution.
- R05 — Stage the original 35-check workflow, relocate the entire dist, run actual workflow under raw staged config with scoped grants and real native library. Compare original missing mapping versus corrected preparation, FFI denial versus scoped success and fresh readonly/absent DB controls. Keep full commands and count runtime assertions separately from compilation. Platform, warm cache and native privilege limits remain explicit.
- R06 — Focused cargo test -p lykn-cli --test root_runtime_imports and protected dist_live_outputs, source_module_imports, plugins_package_dist, npm_dependency_metadata, publishing_cross_package. Run make check (includes docs), make test-publishing, make fresh-artifacts, fresh bin/lykn dist and make check-cited-paths against committed HEAD. Inspect fresh own bin and five package outputs, protected metadata and only manually reviewed workspace_project_json.snap semantic change. Record actual counts, warnings, exits and hashes. The npm_dry_run_produces_expected_file_list and real_packages_dry_run_npm bodies in publishing_dry_run.rs and publishing_real_packages.rs conditionally skip without npm even when Cargo reports ok. Run each targeted unchanged with --nocapture and record both bodies unrun separately. No npm pack/publish proof.
- R07 — Edit all four Book chapters within their lessons. Run SOURCE/bin/lykn test --docs for each changed path, repeating --docs and --fence lisp. Record selected nonzero counts, compile-only versus runtime counts and expected failures. Preserve actual docs output before another invocation overwrites config-parent target/lykn/test/doctest. Run real documented shell and consumer controls separately. No blanket FFI grant.
- R08 — Run Book make test-build, then make build-mdbook PUBLISH_CONTENT=target/p12-a03/s01/cc01/book01. Immediately beforehand request CDC's independent separate test ! -e and test ! -L on both absolute BOOK/target/p12-a03/s01/cc01/book01 and BOOK/target/p12-a03/s01/cc01/render01.log, each exit 0. Redirect to the named log. Preserve previous outputs; retries use new numbered paths and repeat checks. Inspect actual HTML and unpacked EPUB prose, navigation and link destinations. No PDF/Calibre or human edition acceptance claim.
- R09 — CDC owns fresh refs, recovery, necessary rebase/drift revalidation, FF-only normal release/0.6.x and Book main pushes, exact source CI/Pages/latest EPUB and integrated fresh own-bin/package/consumer readback. CC does not push or fetch independently.
- R10 — CDC independently reproduces/reconciles rows, closes report and retrospective, bubbles arc/project, and normally pushes and reads back planning. Stop before S02 until closure. No force, merge, tag, registry release or unrelated push.

## Phase boundary

No source or Book changes, candidate builds/tests, new helpers, or renders were performed. Both tracked trees remain clean at the pins above. Only this contributor evidence file was authored. Await CDC's committed phase 2 release.

## Intake receipt clarification — before phase 2

The exact current 8510 relocated witness is /private/tmp/lykn-p12-a03-s01-relocated01 and its run log is /private/tmp/lykn-p12-a03-s01-readiness01/run8510.log. The earlier shorter relocated path in the receipt was incorrect. The stage log is /private/tmp/lykn-p12-a03-s01-readiness01/stage8510.log.

Rust routed guide reads under the host rust-guidelines/guides directory

- 03-error-handling.md EH-01–08 (lines 1–328) and EH-12–14 (444–565). Recoverable filesystem/config input uses Result, propagation preserves context and sources, and public fallible functions document # Errors.
- 02-api-design.md API-02 (33–57), API-20 (607–655), API-23 (710–747), API-39 (1221–1260). Prefer borrowed inputs and owned results, concrete meaningful errors and validation at the boundary.
- 11-anti-patterns.md AP-09 (247–281), AP-25 (782–813), AP-33 (1036–1076), AP-59 (1744–1774), AP-62 (1835–1857). Avoid panics and discarded errors for invalid targets; preserve actionable reasons. Favor clear string handling. Deterministic map/set ordering follows the accepted config.rs normalizer.
- Full rust-guidelines and javascript-deno-guidelines SKILL.md were recovered in separate untruncated reads. The previously truncated collaboration-framework SKILL.md middle was recovered with lines 190–465, including its posture, practice and anti-degradation sections. The planning assessment-and-design.md was reread in full, project-plan.md tail 538–545 was recovered, and source Makefile gate and CLI guide tail 1211–1450 were read separately. These reads occurred during phase 1, before any dependent edits or execution.

## Follow-up 01 acknowledgement — before dependent edits

Read committed cc-prompt-iteration01.md in full. In publishing_build_each_kind.rs:47–75 and 133–161, the single-package helper registers only fixture-runtime-imports while the test declares lang/ targeting ./packages/lang/. Its original rewrite assertions exercise text without a registered owner. The new root confinement rejects that fixture. Follow-up authorizes registering a real lang member with a Lykn reader and checking both root mappings and staged output. Chapter30 project-structure's limitation paragraph precedes its direction sentence, and Chapter31's new examples should follow Book AGENTS' top-level exports convention. I will make only those bounded corrections and rerun affected checks. Original check04 failure and prior artifacts remain preserved.

## Stable author handoff — phase 2 attestation

Source 35be80df83c03df9ce239c1b6f06660048aff6fa, Book
b3b3b4505fc4720467be60aa0378e69362468d20. Both tracked trees clean on their
assigned branches. Explicit path commits carry both required attribution
trailers. Source and Book full diffs from the issued pins are
/private/tmp/lykn-p12-a03-source/target/p12-a03/s01/cc01/source.diff and
book.diff in the same directory. No push, fetch, rebase or integration by CC.

All source commands used the exact native PATH recorded in the intake, with
XDG_CACHE_HOME=SOURCE/target/p12-a03/s01/cc01/xdg-cache,
DENO_DIR=SOURCE/target/p12-a03/s01/cc01/deno-cache and
DENO_NO_UPDATE_CHECK=1. These are owned copies of warm caches. Book commands
prepend /private/tmp/lykn-p12-a01-tools/bin. Native boundary01.log records the
post-gate repeat of /usr/bin/which npm node (1, empty), versions and matching
bin/lykn and target/release/lykn SHA256
34144bdae6b28bd9979fabf0f273799d6761a4a5f8a4533553fbf3a0c9a97799.
The pre-gate which check also exited 1 empty. No npm/Node/Python/Elixir executed.

## Source command and log index

Paths below are in SOURCE/target/p12-a03/s01/cc01 unless absolute. Each
command used the native environment above. Full individual Rust counts and
warnings remain in the full logs.

- cargo check -p lykn-cli passed. Initial focused root_runtime_imports had
  4/5 pass and one fixture duplicate import binding failure. Corrected the
  Lykn fixture to distinct exported names and the exact build-output to owned
  source lookup. Focused repeat passed 5/5. The source readback caught a
  legitimate build/mod.js whose source is mod.lykn, addressed before gates.
- cargo test -p lykn-cli --lib -- dist::tests::snapshot_workspace_project_json
  --nocapture initially failed with the expected generated root change. The
  .snap.new was inspected, and only the expected imports were manually added
  to workspace_project_json.snap. Focused repeat passed 1/1. No autoaccept.
- make-check01.log records make check exit 2 on Clippy collapsible_if.
  Corrected the conditional. make-check02.log records exit 2 when the
  compiler's embedded cache tried to lock the nonwritable default HOME cache.
  Source embedded.rs uses XDG_CACHE_HOME. With owned caches the unchanged
  bin/lykn check test/surface/func_test.lykn passed.
- make-check03.log records exit 2 in the existing scoped plugin loopback
  test, 266 passed/1 failed, Deno.listen returned OS error 1. Narrow sandbox
  escalation permitted the unchanged check. make-check04.log then reached
  publishing_build_each_kind.rs and rejected its unregistered lang target.
  Follow-up01 authorized a genuine registered lang member in that test.
- focused02.log records cargo test -p lykn-cli --test
  publishing_build_each_kind --test root_runtime_imports -- --nocapture,
  exit 0, 6/6 and 5/5. It includes native Deno runs for all seven
  absent/null/auto/manual/none/true/false policy forms. The previous fixture
  assertions remain and new checks inspect both root aliases and owned output.
- make-check05.log records exit 2 at generated_name_hygiene's stale compiler
  preflight. Test source was newer than Cargo's cached release binary.
  Touched the already-modified dist.rs to force a real release recompile.
  make-check06.log records make check exit 0, full test suite 1765 passed
  (98 steps), docs 487 passed and 15 skipped blocks. Rust individual counts,
  lint, clippy and formatting are in the log. This final check ran outside
  the sandbox for the existing scoped loopback test.
- test-publishing01.log records make test-publishing exit 0. The separate
  npm-dry-run-unrun01.log and npm-real-unrun01.log each report Cargo 1/1
  green with SKIP: npm not found on PATH. Both conditional bodies remain
  unrun. No npm pack or publication proof is claimed.
- fresh-artifacts01.log records make fresh-artifacts exit 0, fresh own
  release bin and lang/browser/testing/htmx/consl outputs. own-dist01.log
  records bin/lykn dist exit 0 for all five. Inspected generated root and
  manifests. Root aliases map to the staged owners; ordinary packages include
  astring ^1.9.0, macro testing retains its own metadata without root
  inheritance. No generated files were hand-edited.
- check-cited-paths01.log records make check-cited-paths exit 0 after
  committing the source candidate, 64 documents and 601 historical
  citations accepted by the existing census. native-boundary01.log records
  final executable identity. Source test/formatting and Book diff checks
  passed.

## Native and local consumer commands

The original root-only app was copied from the preserved readiness input to
/private/tmp/lykn-p12-a03-s01-cc01-native-producer. SOURCE/bin/lykn dist
exited 0 (native-stage01.log); its entire dist was copied to
/private/tmp/lykn-p12-a03-s01-cc01-native-consumer. No generated payload or
config was edited. DENO_DIR used an owned copy of Mycelium's retained warm
Turso cache. An initial deno install --cached-only with no explicit config
exited 0 but prepared nothing (native-prepare01.log). The correct
deno install --config project.json --cached-only exited 0, initialized
three cached packages and downloaded none (native-prepare02.log), creating
the normal Deno lock and node_modules. No lifecycle scripts were allowed.

From that consumer, SOURCE/bin/lykn run --no-prompt --cached-only --frozen
--deny-run --deny-write --allow-net=127.0.0.1
--allow-read=./node_modules,./full-stack-spike/client.js
--allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI
full-stack-spike/workflow-checks.js exited 1 without FFI grant. The
native-deny-ffi01.log shows the loader's NotCapable FFI cause. With
--allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node
added, the unchanged actual workflow exited 0, 35/35 runtime checks
(native-workflow01.log). Browser execution remains explicitly not run.
The host was macOS ARM64, Deno 2.9.6, warm cache. Native code has OS
privileges beyond Deno file scopes. The workflow ran after all compiler and
stager code changes and before the touch-only release rebuild. The earlier
binary hash was not captured. The later rebuild followed test-only changes
and a source timestamp change, with unchanged compiler/stager source bytes.

Separate /private/tmp/lykn-p12-a03-s01-cc01-smoke-producer and
smoke-consumer staged the retained Turso smoke source, prepared the cache
and ran turso-smoke/mod.js with the same native file grant, --deny-net,
--deny-run, --deny-write, --allow-read=./node_modules and the three named
environment permissions. smoke-stage01.log and smoke-prepare01.log exit 0.
smoke-run01.log creates and reopens the expected row, exit 0.
smoke-verify01.log is a fresh readonly process, exit 0.
smoke-absent01.log is readonly fileMustExist on target/absent01.db, exit 1;
test ! -e target/absent01.db exited 0. The program does not seed in verify
mode. Sidecars remain in the owned consumer.

## Book gates and rendered review

Book target/p12-a03/s01/cc01/test-build01.log records make test-build exit 0,
15 tests passed. The first four-path --fence lisp docs run passed 12 blocks
(book-docs01.log), all compile-only. After the follow-up Book corrections,
book-docs02.log passed 12/12 compile-only. The generated config-parent
target/lykn/test/doctest was copied before subsequent overwrite to
SOURCE/target/p12-a03/s01/cc01/book-docs02. The new Chapter31's three
fences compile; the actual documented program was run separately.
The command was SOURCE/bin/lykn test --docs src/part6/chapter30/4-lykn-cli.md
--docs src/part6/chapter30/5-project-structure.md
--docs src/part6/chapter31/5-deployment.md
--docs src/part8/chapter38/6-deploy.md --fence lisp from Book.

The Book example was reproduced in
/private/tmp/lykn-p12-a03-s01-cc01-book-example02/portable-demo. The
producer files follow the revised Book programs. lykn dist exit 0, copy
the entire producer/target/lykn/dist to fresh consumer, then
lykn run --no-prompt --cached-only app/main.js exit 0, PASS portable
workspace 42. book-example-stage02.log and book-example-run02.log retain
the results. Earlier example01 also passed before the export-style correction.
The prior source and Book outputs remain preserved.

CDC independently checked !-e and !-L for each exact book01 directory and
render01.log. make build-mdbook PUBLISH_CONTENT=target/p12-a03/s01/cc01/book01
failed exit 2 when the EPUB backend could not resolve the existing
Creative Commons image URL. Book book01/render01.log remain preserved.
CDC separately checked !-e and !-L for book02 and render02.log, all exit 0.
The same normal command with PUBLISH_CONTENT=target/p12-a03/s01/cc01/book02
succeeded under narrow network escalation. render02.log reports the
mdbook-mermaid 0.5.0 versus mdbook 0.5.4 warning. HTML is book02/html and
EPUB book02/epub/Lykn.epub, SHA256
520049ebfd16faba136fc350942a0572a25108a4a180107ffa07d3520b695e41.
Actual HTML prose and hrefs were inspected in all four chapters. The four
chapter files plus nav.xhtml and toc.ncx were extracted to
SOURCE/target/p12-a03/s01/cc01/book-epub-unpacked02. Actual EPUB hrefs
and section names resolve to the real chapter.html files. nav.xhtml lists
all four chapter destinations. No PDF, Calibre, browser DOM or human
edition acceptance is claimed.

## Row attestation

- R01 CDC accepted the pre-edit checkpoint and committed release5713d5b7.
- R02 CC attests raw root allowlist, overlay poison, native policy controls
  and unchanged source in root_runtime_imports; focused02 and actual own
  and original app generated root configs support the claim.
- R03 CC attests owned source/build mappings, suffixes, legacy compatibility,
  missing/escape/symlink/collision controls and nested member selection.
  focused02 and the actual relocated 42 program support the claim.
- R04 CC attests exact-key selection, conflict and coalescing, member legacy
  conversion and separate macro/plugin protections. focused02 and full
  check06/publishing01 cover these paths. npm execution remains unrun.
- R05 CC attests native-stage/prepare/workflow and smoke controls as above.
  The workflow executable-hash limitation is disclosed. Scoped native proof
  is distinct from the Book compile-only fences.
- R06 CC attests make check06, publishing01, fresh-artifacts01, own-dist01
  and committed citation01. Both conditional npm bodies unrun. Preserved
  failures and environment recoveries above.
- R07 CC attests four changed lessons, docs02 12 compile-only and separate
  actual example02 runtime 42. Member alias and browser limitations retained.
- R08 CC attests normal render02 and inspected actual HTML and EPUB
  destinations, with render01 failure and renderer warning preserved.
  CDC owns independent acceptance and human edition acceptance is separate.
- R09 remains CDC-owned for exact delivery, public and integrated readback.
- R10 remains CDC-owned for independent acceptance, closure, retrospective,
  bubble-up and planning publication/readback.

CC transfers source/Book mutation, index and build execution ownership to
CDC at these exact clean commits. CC will not continue editing or executing
on those homes while reviewed. No self-acceptance.

## Follow-up02 phase1 acknowledgement — 2026-12-17

Read complete cc-prompt-iteration02.md, current slice-plan and ledger, source guide10 ID13–16 and guide15 ID04d including its publishing and native addon context. Both product trees remain clean at source35be80df83c03df9ce239c1b6f06660048aff6fa and Bookb3b3b4505fc4720467be60aa0378e69362468d20. Restricted PATH /usr/bin/which npm node returned exit1/no output. The new cc02 destination is absent, including symlinks.

Source dist.rs staged_runtime_imports (900 onward) admits external schemes unchanged, validates registered local source/build targets against live owned outputs, normalizes suffixes and adds matching legacy rewritten prefix aliases. It rejects unsupported, missing, ambiguous, escaping and symlink targets. Macro targets remain distinct. build_dist (2304 onward) selects the plugin Some(staged_imports) preserve-bytes path for a workspace containing a plugin; ordinary workspaces use raw root imports and explicit nodeModulesDir at the generated root. write_package_json (2164 onward) receives ordinary runtime/tooling root npm defaults, then exact member aliases override before config.rs extract_npm_deps (527 onward) normalizes identity, subpaths, versions, legacy member prefixes and conflicts. Macro passes None; plugin workspace behavior remains distinct. ProjectConfig (422 onward) stores optional nodeModulesDir as JSON, so absent/null does not infer auto and legacy booleans retain native semantics.

Guide10 ID13 currently instructs member declaration without the ordinary root default. Guide15 ID04d explicitly denies root npm inheritance. Book chapter30 CLI and project structure and chapter31 deployment already describe ordinary whole-workspace mappings, exact-key metadata precedence, native policy and the separate member-alias limitation. Correct only the two guide files after release. State the boundary and limits, retain member legacy conversion and separate macro/plugin behavior, and retain scoped native permissions and preparation caveats.

After committed release, use SOURCE/bin/lykn test --docs docs/guides/10-project-structure.md --docs docs/guides/15-lykn-cli.md with supported fence selection, save actual doctest outputs to new cc02, then commit the two explicit guide paths and run committed-HEAD make check-cited-paths. Preserve prior source/Book gates at their original pins and all prior failures. No full source rerun or render is commissioned for prose-only changes. Prior native workflow did not capture the previous binary hash; final candidate binary identity remains recorded. Both conditional npm bodies remain separately unrun. No npm pack claim.

Yielding before product edits or affected gate execution. CDC owns product execution until a committed release.

## Follow-up02 stable yield — 2026-12-17

After committed CDC release391cbd7b, corrected only source guide10 ID13
and guide15 ID04d. The guides now describe ordinary workspace root runtime
mapping, owned outputs and failures, exact member-key npm precedence and
normalization, legacy conversion, distinct plugin/macro policy, explicit
nodeModulesDir and native limits, and the remaining member-alias limitation.
The exact prose diff passed git diff --check and is retained in
SOURCE/target/p12-a03/s01/cc02/guide.diff. Committed only those two paths
as e6abb92a8cb194b7b609cedd45dfa2f51647350e with both required trailers.

With restricted native PATH and owned caches, SOURCE/bin/lykn test --docs
docs/guides/10-project-structure.md --docs docs/guides/15-lykn-cli.md
exited0. guide-docs01.log records 11 passed, 0 failed, 1 skipped block;
actual generated files are preserved in cc02/guide-doctest01. The committed
HEAD make check-cited-paths exited0, 64 documents and 601 historical
citations accepted, in cc02/citations01.log. Both logs and source-final.diff
are under SOURCE/target/p12-a03/s01/cc02. The full source diff from8510 is
retained. Source diff from35be is exclusively the two guide files.

Source e6abb92a8cb194b7b609cedd45dfa2f51647350e and Book
b3b3b4505fc4720467be60aa0378e69362468d20 are clean. The executable SHA256
remains 34144bdae6b28bd9979fabf0f273799d6761a4a5f8a4533553fbf3a0c9a97799.
The full make check06, publishing01, fresh-artifacts01, own-dist01 and
native controls retain their original source35be execution identity and
proof. They were not rerun at the guide-only commit. The prior native
workflow binary hash was not captured. Book tests, example and render02
remain at unchanged Bookb3b3; no new render was commissioned. Both
conditional npm test bodies remain separately unrun because npm is absent.
No npm pack or publishing readiness is claimed.

CC transfers source/Book mutation, index and build execution ownership
to CDC at the clean commits above. R02–10 remain pending independent
acceptance. No further CC edits or product execution while reviewed.

## Follow-up03 phase1 acknowledgement — 2026-12-17

Read complete cc-prompt-iteration03.md, cdc-verification.md review01,
all retained artifacts/review01 static inputs and raw logs, arc-plan joint
contract and ledger, and current slice plan/rows. Both tracked trees are
clean at sourcee6abb92a8cb194b7b609cedd45dfa2f51647350e and
Bookb3b3b4505fc4720467be60aa0378e69362468d20. Both new cc03 directories
are absent including symlinks. Restricted native PATH /usr/bin/which npm
node exits1 with no output. No product edits, builds, test executions or
renders have occurred in this intake.

Review01 root-positive actually runs42. shared-original rejects an
unregistered root file, which is distinct from the admitted registered
shadow graph. shadow-stage02 succeeds, shadow-run01 fails the member42
assertion and shadow-observer-run01 prints7. Baseline8510 instead cannot
resolve helper. The preserved build-link02-before/after logs show the
outside-owned compiler-produced file changed from d2f0b366... to aac4c663...
while dist succeeded. The prior build-link01 lacks a before hash. Retain
these inputs and chronology. No generated bytes were edited.

Refreshed dist.rs DistError, workspace_packages/nested_workspace_members,
staged_runtime_imports and staged_jsr_imports, package_js_output_sources,
rewrite_imports, stage_runtime/tooling/macro, compile_lykn_sources,
copy_js_to_build/copy_js_files, write_deno_json/write_package_json and
build_dist. config.rs extract_npm_deps remains the single fallible
normalizer. Current build_dist computes root imports before deleting dist,
but write_deno_json gets ordinary None while package metadata merges root
npm and member aliases. Ordinary rewrite needs its own switch independent
of the plugin Some(staged_imports) preserve-bytes path.

Plan a pre-staging ordinary per-member override plan. Exact shared aliases
whose root and member targets are external npm/jsr/http(s) retain the
member mapping in its own generated deno.json. Preserve exact-key npm
ownership and accepted normalization. For any other overlapping keys
(including generated compatibility aliases), reject with root/member config,
alias and target context before staging. A slash-terminated key covers its
descendants. Exact external overrides are admissible only if no unresolved
overlap exists. Nonoverlapping member-only mappings remain S02-owned.
Retained admitted root7/member42 becomes a contextual early rejection in
S01 and must become actual relocated42 in S02. No general graph resolver.

For mapped build targets inspect existing components from canonical project
root with symlink_metadata, including dangling links, before compile,
clear or write. Reject mapped file/ancestor links with context; absent
fresh components remain valid logical namespaces resolved from owned source
inventory. Do not globally prohibit unrelated handwritten JS symlinks.
Test exact/prefix and parent symlinks using isolated outside-owned
compiler-produced42 versus source43, before/after hashes and nonzero
status, plus fresh absent output and existing source/nested/collision controls.

Refreshed root_runtime_imports.rs, publishing_build_each_kind.rs and
dist.rs setup_test_project. The synthetic duplicate lang/ member/root
fixture is not the production browser config, which has no imports.
Separate the synthetic root runtime alias from the retained member legacy
lang/ caret control, with genuine member-relative nested source; preserve
direct @lykn/lang rewriting controls. The per-kind root-only fixture may
remove its redundant copied member alias while retaining real registered
owner and original rewrite assertions. Inspect and manually update only
the named authorized snapshots if actual expected output requires it.

Read source guides10 ID13 and15 ID04d/native recipe and Book chapters
16 module design,30 CLI/project structure,31 deployment. Update owning
passages to describe exact external overrides and early unsupported local/
prefix shadow rejection; retain the generator alias limitation and
whole-workspace/native boundaries. Audit chapter16 without unrelated edits.
No promise of arbitrary member map support or pack/browser/human acceptance.

Rust skill additional routed reads include guides/03-error-handling.md
EH-01,04,06,08,12,23,24; guides/02-api-design.md API-02,03,23,34,39;
guides/11-anti-patterns.md AP-02,03,04,08. These support typed contextual
errors, borrowed path inputs, fallible boundary validation and clear
iteration. Prior complete dated skill/manifest receipts remain above.

After committed release, use fresh source/book cc03 paths, explicit native
PATH and owned caches with documented warm-copy provenance. Run focused
root/protected tests, release rebuild and capture SHA before native execution,
full make check, test-publishing, fresh-artifacts, own-dist and committed
citations. Observe both conditional npm bodies separately unrun via unchanged
nocapture tests. Reproduce actual Turso workflow35, scoped denial/create/
fresh readonly/absent-no-create and relocated local controls with exact
new binary hash. Run four Book docs fences, actual complete example,
make test-build and normal build-mdbook after CDC's four independent
immediate absence checks for exact book01/render01.log. Inspect actual
HTML/EPUB prose and navigation. Preserve all previous evidence and failures.
No Python/Node/npm/Elixir or authored non-Lykn logic, no broadened product
grants. Yield before product work pending committed CDC release.

### Follow-up03 factual intake completion

Read Book src/part8/chapter38/6-deploy.md in full, all 25 lines. Its
existing browser deployment command remains outside this repair. Its final
paragraph already links the Chapter31 Portable workspace staging section
and distinguishes Deno runtime mappings from browser assets/resolution.
Chapter16 was context only. Audit the four commissioned Book chapters,
changing the owning passages where actual behavior requires it.

Source crates/lykn-cli/src/dist.rs stage_runtime:1392–1398 uses
staged_imports.is_some() for copy_js_files' preserve-bytes switch.
Lines1411–1419 pass staged_imports to write_deno_json, whose 2145–2147
emits imports only for Some. build_dist:2305–2324 chooses Some only
for plugin workspaces, otherwise computes staged_runtime_imports;
2329–2334 clears dist after that plan. Runtime/tooling receive
staged_imports.as_ref() at2351/2365 and root npm defaults separately
at2352/2366. Ordinary member write_deno_json therefore receives None.
Add ordinary per-member external override maps independently of that
preserve-bytes switch and validate before clear or compilation. Source and
Book remain clean at e6/b3; no dependent product execution or edits.

## Follow-up03 stable paired yield — 2026-12-17

After committed release15dcc042, source e54eb622ca3cd979a93a8c814bfe48b704e9bf4d
and Book ef604da9ede95cabf3e7b9b113d21768bd78afce are clean. Both commits
have the required contiguous Codex and Billo AI trailers. Source changes
dist.rs, two manually reviewed snapshots, root_runtime_imports.rs,
publishing_build_each_kind.rs and guides10/15. Book changes chapter30 CLI
and structure and chapter31 deployment. Chapter38's existing bounded
distinction remains, and chapter16 was context only. Full binary diffs are
in SOURCE/target/p12-a03/s01/cc03/source-final.diff and
BOOK/target/p12-a03/s01/cc03/book-final.diff.

The ordinary pre-stage plan carries exact shared external overrides in
member deno.json separately from the plugin preserve-bytes switch.
Unresolved exact/local and prefix overlaps, including generated root
compatibility keys, reject with both config paths and targets before dist
clear or compilation. Nonoverlapping member-only aliases remain S02-owned.
Mapped build paths inspect existing components with symlink_metadata,
including dangling links, and check actual owned output paths under mapped
prefixes. Absent fresh output paths remain valid. Unrelated handwritten-JS
behavior is unchanged. No global filesystem safety claim follows.

With restricted native PATH, /usr/bin/which npm node exited1 empty.
DENO_DIR is an owned copy of cc01/deno-cache, itself copied from the
retained warm Mycelium cache. XDG_CACHE_HOME is fresh cc03/xdg-cache and
DENO_NO_UPDATE_CHECK=1. No Python/Node/npm/Elixir executed. Logs below
are in SOURCE/target/p12-a03/s01/cc03 unless specified.

focused01.log failed 1/8 because the diagnostic lacked the root config
filename. After correction focused02.log passed 8/8 including actual
relocated astring1.9.0 external override42 and early local/prefix rejection.
The symlink test uses genuine compiler output outside the mapped namespace,
exact/prefix/parent/dangling controls and unchanged bytes. unit01.log
passed 31/31 including the two manually inspected snapshots and preserved
legacy rewrite/caret controls. Synthetic browser fixture now uses a distinct
root runtime-lang alias and genuine member-relative legacy lang/ source.
The per-kind rewrite fixture removes its redundant copied member alias
only in temporary setup.

release01 rebuilt successfully with SHA b9a58fac... before a subsequent
error representation correction. make-check01 failed Clippy result_large_err;
the root context was boxed. release02.log records the genuine final
optimized build. binary-before02.sha256 captured release and bin SHA256
25074e3071ac85250d2c18ca91e26921e0b0c7f4c14bdb9481c3de12b57198dc
before native consumer execution. No Rust/test changes followed. The same
hash appears in binary-after-gates01.sha256 and
binary-after-native01.sha256. Previous cc01 native workflow retains its
uncaptured prior executable hash limitation.

make-check02.log passed full make check outside sandbox for the existing
scoped loopback test, suite 1765 passed (98 steps), docs487 passed with
15 skipped blocks. publishing01.log failed the existing loopback test
with OS permission denied; unchanged publishing02.log passed under narrow
sandbox escalation. fresh-artifacts01.log and own-dist01.log passed for
all five packages. npm-dry-unrun01.log and npm-real-unrun01.log each
show a separate SKIP: npm not found on PATH, despite Cargo reporting 1/1
green. Both conditional bodies remain unrun; no npm pack/publish readiness.
Committed citations01.log passed 64 documents/601 historical citations.

Fresh shadow-reject01.log shows the retained admitted root7/member42
graph rejected1 with both configs and targets, before dist creation.
S02 must restore actual stage0/run0/42. Fresh build-link-before01.sha256
and build-link-after01.sha256 match d2f0b36641619cba9881721fce5c0ea6ca5a8f600e30b724842e89c3b183647a
after build-link-reject01.log exits1 on the mapped symlink. The outside
seed was compiled from Lykn in the isolated owned fixture. Original review01
hash mutation and all earlier failed attempts remain preserved.

Fresh /private/tmp/lykn-p12-a03-s01-cc03-native-producer and
...-native-consumer stage the unchanged original root-only Turso app and
copy the entire dist outside source ancestry. native-stage01 and
native-prepare01 logs exit0, Deno cached-only install reuses three packages
and downloads zero. native-deny-ffi01.log exits1 with actual NotCapable FFI.
native-workflow01.log exits1 because the consumer database target directory
was absent. After mkdir target, native-workflow02.log exits0 with 35/35
actual HTTP/database checks. Scoped grants match the cc01 command, including
the exact macOS ARM64 native library, 127.0.0.1 and named environment keys.
Browser execution remains unrun. Native code has OS privileges beyond Deno
filesystem scopes. Fresh ...-smoke-producer/consumer stage and prepare the
retained smoke program. smoke-run01.log creates/queries/reopens, and
smoke-verify01.log verifies in a fresh read-only process. smoke-absent01.log
exits1 for missing fileMustExist; absent file and symlink checks both pass.
Platform is macOS ARM64, Deno2.9.6, warm cache only.

BOOK/target/p12-a03/s01/cc03/test-build01.log passed15/15. docs01.log
passed13/13 compile-only across four commissioned chapters (12 blocks)
and unchanged chapter16 context (1 block). Actual generated files saved
as book-doctest01. A fresh complete producer copied from the prior documented
example staged0 and the whole dist copied to an external consumer ran0,
PASS portable workspace 42, in source book-example-stage01/run01 logs.
After CDC's four immediate independent !-e/!-L checks, normal
make build-mdbook PUBLISH_CONTENT=target/p12-a03/s01/cc03/book01
passed under narrow network escalation for the existing Creative Commons
image. render01.log retains the mdbook-mermaid0.5.0 vs mdbook0.5.4
warning. HTML and actual unpacked EPUB prose, chapter links, nav.xhtml
and toc.ncx destinations were inspected. epub-review01 retains the selected
actual files. EPUB SHA256 4a4799f7e5037aa8d4b9895947060c3f8495bf9ebff453b25a1cc386424a579a.
No browser, PDF/Calibre or human edition acceptance claimed.

R01 remains accepted. R02–10 are CC attestations pending CDC independent
review and delivery. CC transfers product mutation, index and build execution
ownership to CDC now. No further product execution by CC while reviewed.
