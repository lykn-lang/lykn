# S04 CC evidence

## Phase 1 intake, 2026-12-17

Read-only intake under issued cc-prompt.md (planning 0ea4438d), with the physical evidence home routed by CDC to isolated planning-sync01. The issued prompt is unchanged. Source `/private/tmp/lykn-p12-a03-source` is clean on `codex/p12-a03-source` at `90c0a9a6bc436c348019ff4b9d32701f6a1bbe8c`; Book `/private/tmp/lykn-p12-a03-book` is clean on `codex/p12-a03-book` at `adf82b6a9302060fb37c091bf0217aec997b557a`. Both worktree lists, branch/status and HEAD were inspected. Both AGENTS files were read in full. No product, test or helper edit and no build, test or render has been performed in this intake.

### Reading coverage

Loaded the full active prompt, slice plan and ledger, Project12 project-plan/ledger/assessment-and-design, Arc03 plan/ledger, original full-stack-2026-12-16 backlog README/staging input/receipts, S02 verification/close and preserved02 source-doc correction, S01 embedded-cache residual and S03 preserved02 tool/PATH correction. Read S04 readiness01 README, readiness, default-lock, exports-boundary and literal-payload.lykn, and the current 90c replay and retained readiness02 actual source/config/generated manifests and logs. Readback below distinguishes those historical baselines from new acceptance.

Resolved the installed collaboration-framework, project-management, engineering-methods, work-verification, agent-coordination, testing, rust-guidelines, javascript-deno-guidelines, code-review and methodology-stewardship SKILL.md files and read their full text. Read PM README and guides 01–05, including 02 filename preservation and 03 issuing/executing iterations. Read engineering 01 lines 26–135 and 330–554 and full 07 lines 1–532. Read work-verification 01/02/05 and testing 01/03. Relevant consequences include immutable issued prompts, distinct independent review, retaining observations at their actual revision, real behavior checks, and proportionate validation. The assigned approved design governs public semantics and failure boundaries.

Read source AGENTS, skills/lykn/SKILL.md, docs/philosophy.md and source guides 01/09/10/15 in the assigned source checkout. Read config.rs package kinds, exports/default/readers and npm dependency extraction/errors, dist.rs error types and public docs, path/key admission, package_exports and callers, plugin validation/assets, workspace identity/nested ownership, import planners, live outputs/source inventory, compile/copy/rewrite, runtime/macro/tooling and metadata/build ordering. Read full tests dist_live_outputs, source_module_imports, plugins_package_dist, publishing_build_each_kind, publishing_cross_package, npm_dependency_metadata, member_runtime_imports, root_runtime_imports, publishing_dry_run and publishing_real_packages. Read protected plugin source/assets/descriptors and literal fixtures, bounded old-metadata assertion queries, Makefile gates and bin/lykn materializer, main run/dist/config selection and native flags/loader. Read Book AGENTS, book.toml/Makefile, full owned chapters 16/30/31 and adjacent navigation/context, including native workflow and scoped recipe. Tool output truncations in the initial reads were recovered by bounded contiguous reads; the implementation-relevant source and guidance were reread after context recovery.

### Contract readback

At source 90c, config.rs:389–410 stores exports as a defaulted JSON Value, so omission and explicit null coincide; 441–448 reads the package config. Runtime is the default kind. config.rs:485–575 already supplies typed, deterministic npm dependency extraction, including subpath normalization and conflict errors. Retain its single ownership. dist.rs:194–224 validates relative paths/public keys, and 288–435 `package_exports` accepts string or object, resolves source and .js templates and checks containment/regular files. It currently reports Plugin errors. Its protected callers include validate_plugin (437–559) and staged_jsr_imports (1296–1380). Preserve plugin error typing and asset/confinement checks. Ordinary package errors need package/config/key/target context, with #Errors updated if a new public variant is added.

The source inventory (1450–1468, 1729–1779, 2245–2333) defines current owned outputs and nested-member exclusions. The shared admission must additionally reject ambiguous output collisions, nested-owner targets and symlink traversal, including ancestors; a stale build file cannot establish ownership. Root/member planners at 913–1295 already reason from source ownership and guard symlinks. Keep their mapping and source-import lowering intact, including existing protected handwritten-JS behavior. live_js_outputs (1399–1438) checks duplicate/asset collisions. stage_runtime (1602–1665), compile/copy (1886–2134), and metadata writers (2353–2455) are the wiring points. Current ordinary Deno metadata copies raw exports while npm always advertises mod.js. Macro (1671–1699, 2168–2194) separately generates VERSION mod stub and copies sources; tooling delegates runtime (1703–1719). Preserve macro semantics and plugin JS bytes, descriptor and declared assets.

Use one admitted normalized export map for ordinary explicit string/object declarations and feed both writers. Preserve Deno string/object form. npm uses exact public keys, with main precisely the '.' target iff present. Empty/helper-only maps acquire no root. For null/omitted keep Deno null and allow legacy npm '.' only for a real current owned mod.js output, otherwise emit {} and omit main. Verify actual staged outputs before successful metadata. Stage files from current owned output plus eligible sources, present README/LICENSE and declared plugin assets/descriptor, sorted as literal relative paths. Exclude arbitrary files, stale outputs, generated declarations/maps unless explicitly declared, deno.json/config/stamp/locks/tasks. Private JS remains included and unexported. Existing globs do not establish a root-only bug. package.json accompanies the list automatically.

build_dist (2557–2652) plans imports and plugin checks before clearing dist, then stages sequentially. Preflight known invalid declarations before clearing using source inventory; sentinel/outside bytes distinguish this from later compile/IO failure. Later errors can leave partial output. No global rollback is promised. Preserve normalized staged JSR alias behavior and typed plugin errors.

Readiness02 demonstrates why plain full-copy resolution is insufficient. Its base root returns 42, nonmod's actual npm root fails ERR_MODULE_NOT_FOUND because generated main/exports names absent mod.js, helper fails ERR_PACKAGE_PATH_NOT_EXPORTED, and physically present private.js is denied. Deno metadata already names entry.js and nested/helper.js. The repaired test must make entry import relative private and nested source files and return 42, with helper 7. A Lykn helper copies only generated literal files and unchanged package.json to a manual Deno node_modules consumer outside source ancestry. Assert original/copy bytes and exact eligible inventory, root/helper success, and private denial despite physical admission. A separately authored missing-admission control must fail the same inventory oracle. No import map, workspace or lock override may rescue resolution. Separately run the whole relocated Deno workspace against generated normalized declarations and source suffixes. An exact main-to-dot assertion is separate from Deno's exports resolution and cannot prove main-only execution.

### Execution plan after CDC's committed release

Only dist.rs, new public_exports_and_files.rs, narrowly required existing regression expectations, guides 10/15 and the three named Book chapters may change. No config/dependency/compiler/main feature change or generated JS/maps edits. Add focused real-stager tests for string, object, helper-only, empty, omitted/null × runtime/tooling with/without live mod, source suffixes and nested ownership, stale/deleted/duplicate/symlink/escape failures with contextual diagnostics and sentinel/outside preservation, plus plugin/macro regressions. Manually inspect snapshots and byte changes. Readiness01 literal-payload.lykn is a bounded starting point, not accepted current behavior.

After release use exact PATH `/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`. Record `which npm node` exit 1 and empty output before gates. Use fresh target/p12-a03/s04/cc01 with empty XDG; warm only proven Deno registry bytes, materialize own-bin and compare extracted embedded compiler bytes to current source before dependent checks. Rebuild after semantic changes. Focused cargo integration tests exercise generated metadata and actual consumer; then make check, make test-publishing, make fresh-artifacts, own five packages, bin/lykn dist and make check-cited-paths. Capture actual exits/counts/warnings. Explicitly run with --nocapture the conditional npm tests publishing_dry_run::npm_dry_run_produces_expected_file_list and publishing_real_packages::real_packages_dry_run_npm. Without npm their bodies are unrun even if Cargo exits zero. No npm/Node/Python/Elixir execution. All new helper/JSON/orchestration/command construction is Lykn; shell is direct invocation/simple filesystem lifecycle only, no authored --jq or dynamic JS tool commands.

Run original native Turso graph from retained source programs on current staged outputs, 35/35, denied FFI then exact scoped FFI, fresh-process frozen read-only reopen and absent database no-create. Preserve source/overlay hashes and loader/library facts. Scope is macOS ARM64, Deno 2.9.6/Turso 0.8.4 warm cache and native IO trust. No browser, cold registry or global FFI claim.

Book chapters 16/6, 30/4 and 31/5 must teach module exports versus package paths, actual producer/config/consumer lifecycle and whole workspace versus local dependency-free package boundary. Keep existing native/member/alias CLI lessons. Use lisp fences, top-level exports and bind. Run current source bin/lykn from source cwd with three absolute --docs paths and --fence lisp, require nonzero selected counts and immediately snapshot actual target/lykn/test/doctest. Separately execute complete real programs and report runtime versus compilation counts. Run Book's 15-tool gate and normal HTML+EPUB using verified Book tools PATH prefix. Immediately before rendering independently check !-e and !-L for both exact book01 and render01.log paths; preserve any existing output and choose fresh literal book02/render02 if needed. Run the prompt's literal make build-mdbook PUBLISH_CONTENT=target/p12-a03/s04/cc01/book01 with log redirection. Inspect rendered paragraphs, full programs, functional chapter.html links, section-name prose, EPUB CRC/hrefs/nav and warnings. No Chapter39, publish-readiness or npm-pack claim.

Yield clean paired commits with explicit paths and contiguous trailers and record actual own-bin identity, tests, limitations and retained artifacts. CDC owns independent acceptance, ref integration, authorized publication and closure. No source/Book mutations or validation have yet occurred. Await committed CDC pre-edit release.

### Phase 1 Rust guidance and symlink boundary clarification

After CDC's request, read the installed rust-guidelines `guides/03-error-handling.md` lines 1–566 (EH-01–14), `02-api-design.md` lines 33–88, 710–747, 1221–1260 (API-02/03/23/39), `04-ownership-borrowing.md` lines 142–262 (OB-05–07), `01-core-idioms.md` lines 191–220, 272–316, 990–1027 (ID-08/13/39), `13-documentation.md` lines 142–167 (DC-05), and `11-anti-patterns.md` lines 247–281, 341–386, 614–645, 782–813, 1036–1076 (AP-09/12/19/25/33). These are routed sections, not claims of full chapter reads. EH-01/04/08/12 require recoverable user/filesystem errors, typed domain context and propagation. EH-13 advises considering extension of public error enums, with compatibility assessed against the existing DistError surface; EH-14/DC-05 require documenting actual errors on public fallible functions. API-02/03 and OB-05–07 support borrowed config/path inputs with owned normalized output paths, and purposeful clones where metadata needs ownership. API-39 supports admission at the boundary, and AP-09/25/33 warn against panics or discarded errors for malformed declarations. Use BTreeMap and sorted relative file entries for deterministic metadata, matching existing dist.rs collections.

The prior phrase about rejecting symlink traversal was too broad. At 90c dist.rs:288–435 canonicalizes the selected export and checks containment and regular-file status; an internal link resolving within the package can pass. validate_plugin 437–559 does likewise for declared assets, and protects its typed Plugin errors. Keep those existing protected semantics. The ordinary declared export must correspond to a unique current member-owned live output, with invalid escape, dangling target, nested-owner, stale-only and ambiguous output rejected. Compare selected source and output against the current owned inventory, checking canonical containment and nested ownership. Do not impose a blanket ban on internal plugin symlinks or unrelated handwritten JS; package_files_owned_by_member 2245ff excludes canonical nested roots without being a general filesystem confinement mechanism. Existing root/member import-specific symlink checks remain scoped to those planners. No new global filesystem policy or rollback guarantee is implied.

## Phase 2 implementation and actual author verification

CDC committed the pre-edit release at 027bb799. Source and Book began clean at
90c0a9a6bc436c348019ff4b9d32701f6a1bbe8c and
adf82b6a9302060fb37c091bf0217aec997b557a. Only the permitted product paths
and this isolated evidence file were changed. No publication or integration
was performed. Final paired author commits are
SOURCE af2021e9249a65106f591bb210a63ab6413752c0 and
BOOK 8d151fde263639b78dd59b66c4c2a6690d32e541. Both statuses were clean after
commit. Both commits carry the two required contiguous co-author trailers.

The shared parser and current owned output inventory normalize ordinary
exports, with preflight before clearing. The writer emits literal sorted
eligible files and verifies public payload membership. The null/omitted
fallback requires live owned mod.js; macro and plugin paths remain separate.
Literal payload names reject the helper's glob metacharacters with contextual
errors. Tests distinguish current owned outputs, unexported physical files,
declared public subpaths, and exact main metadata. Existing import-only
fixtures with no mod source explicitly use null, while fixtures with mod
retain the declared export. The existing source collision diagnostic retains
the 'both emit' detail. Later payload/IO failures may leave partial staging.

### Environment and attempt chronology

All validation used the literal source PATH
/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin
and XDG_CACHE_HOME=/private/tmp/lykn-p12-a03-source/target/p12-a03/s04/cc01/xdg-cache
and DENO_DIR=/private/tmp/lykn-p12-a03-source/target/p12-a03/s04/cc01/deno-cache.
Book prepended only /private/tmp/lykn-p12-a01-tools/bin. Native which npm node
returned exit 1 with empty output for both PATHs. No npm, Node, Python or
Elixir executable was invoked. XDG began empty. Only prior Deno npm/remote
registry cache subtrees were copied to the separate warm Deno cache.

All source logs below are retained in
/private/tmp/lykn-p12-a03-source/target/p12-a03/s04/cc01/.
materialize01 selected no testable blocks; materialize02 failed on uncached
JSR manifest access; materialize03 selected zero Rust tests. None proves
materialization. materialize04 ran the named current-host bridge test 1/1.
Fresh extracted compiler.js, deno.json and deno.lock compared byte-identically
with crates/lykn-lang/embedded/packages/lang/ files, including after final
release build. Compiler SHA256
76f96315e92fd9c48dafee5935a66bbb5ac97928b6acd91c29c7a2fecd954f4b.
The final bin/lykn and target/release/lykn SHA256 both equal
f2a6d73597f86be20e4586a58cb4c6b8d278b906b66d9ddbe194bde3e0266271.

focused01 passed its selected payload test with an overly broad read grant
and is unaccepted. focused02 passed 3/5 and failed two diagnostic/control assertions.
focused03 passed 5/5 with exact read/write scopes, cached-only, no-prompt,
deny-net and deny-run. Its missing-public-admission control actually invokes
the same Lykn oracle. Its copied payload and separate main check remain
distinct from actual Deno exports resolution. focused04 passed public 6/6
and member 6/6 after adding the literal-glob filename negative.
focused05 passed member 6/6, public 6/6 and source-module 10/10 with the
selective fixture and contextual collision fixes.

make check (check01) failed 120/122 CLI library tests on the two changed
literal files snapshots. The .snap.new outputs were manually inspected,
retained as macro-package-observed01.snap and runtime-package-observed01.snap,
and only the expected arrays were manually updated. No auto-accept was used.
check02 failed three member fixture tests. check03 failed one existing
source collision diagnostic assertion. check04 passed the complete
make check, including clippy, formatting, build, Rust tests, suite and
490 documentation tests. Existing loopback gate access used narrow tool
escalation. make test-publishing (publishing01.log) passed.
make fresh-artifacts (fresh01.log) built the five current packages, and
lykn dist (own-dist01.log) staged all five. The earlier fresh02.log is an
earlier successful build, superseded by the final run. After the source
commit, make check-cited-paths (citations01.log) passed 64 documents and 601
historical citations.

Explicit cargo test -p lykn-cli --test publishing_dry_run
npm_dry_run_produces_expected_file_list -- --nocapture and
cargo test -p lykn-cli --test publishing_real_packages
real_packages_dry_run_npm -- --nocapture each exited 0 with
"SKIP: npm not found on PATH". The two conditional bodies remain unrun.
No npm packing or registry publication proof is claimed.

cargo doc -p lykn-cli --no-deps used a fresh separate
CARGO_TARGET_DIR=.../cc01/rustdoc-output01. rustdoc01.log exited 0 with
three pre-existing warnings in config.rs:226 and main.rs:206 twice. Generated
doc/lykn_cli/dist/fn.build_dist.html links PublicExports and describes the
preflight and partial-output boundary; enum.DistError.html contains the new
variant documentation. No unrelated warning fixes were made.

### Native original-source controls

Original Mycelium planning worktree HEAD
10ea1cafb17dd5a05ac30aaee3552d9f021d77b4, clean for both input trees.
Copied only project.json and packages from
/Users/oubiwann/lab/lykn/mycelium/.worktrees/planning/project07-full-stack/artifacts/spikes/02-full-stack/full-stack-spike
and sibling 01-turso-persistence/app. The copies under
/private/tmp/lykn-p12-a03-s04-cc01/{native-producer,smoke-producer}
matched the originals with diff -qr on packages and cmp on project.json.
Original and overlay checks followed staging. Actual copied source SHA256
workflow-checks.lykn 1b3af8306cee4d8c335bc2b03848a3e85fcc682cb2e85fd5de45167a2b515260,
storage.lykn 1d4bca33f1d8ee31028becb5e80fe965a77ca6c0c607865f0f3c76fef48d88b6,
and smoke mod.lykn e0c5c9a1bac554260266a5a5c1b275841a0726303ba90f04a7f09d7ff36d7c07.

Each producer ran lykn dist. Its entire unchanged target/lykn/dist was copied
to /private/tmp/lykn-p12-a03-s04-consumer-cc01/native or smoke. Each consumer
ran deno install --config project.json --cached-only, reusing three packages
and downloading zero. Only the owned target DB directories were created.
The actual loader file was Mach-O arm64, SHA256
262ffe6e4fd0dcb5aef9d5098bd93f09ab4e2ddab34ee9551bfd7b2e0488b916.
The following exact invocations ran from the indicated copied workspace.
The native workflow used narrow loopback tool escalation.

```
lykn run --no-prompt --cached-only --frozen --deny-run --deny-write --allow-net=127.0.0.1 --allow-read=./node_modules,./full-stack-spike/client.js --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI full-stack-spike/workflow-checks.js
lykn run --no-prompt --cached-only --frozen --deny-run --deny-write --allow-net=127.0.0.1 --allow-read=./node_modules,./full-stack-spike/client.js --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node full-stack-spike/workflow-checks.js
```

native-deny01 exited 1 with NotCapable for the exact FFI library.
native-workflow01 exited 0, RESULT passed 35, browserExecution not run.

```
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node turso-smoke/mod.js -- smoke target/smoke01.db
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node turso-smoke/mod.js -- verify target/smoke01.db
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node turso-smoke/mod.js -- verify target/absent01.db
```

smoke-run01 and smoke-verify01 exited 0, creating/querying and reopening
read-only in a new process. smoke-absent01 exited 1 with entity not found.
Independent native !-e and !-L checks before and after confirmed no absent DB.
Scope is macOS ARM64, Deno 2.9.6, Turso 0.8.4, warm registry cache and native
OS IO trust. Browser, other platforms, cold registry and global FFI were not
tested.

### Book author evidence

Book target/p12-a03/s04/cc01/tools01.log records make test-build, 15 passed.
From SOURCE cwd the actual command was

```
lykn test --docs /private/tmp/lykn-p12-a03-book/src/part3/chapter16/6-module-design.md --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter30/4-lykn-cli.md --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter31/5-deployment.md --fence lisp
```

book-fences01 exited 0 with 19 passed, 0 failed. The actual
target/lykn/test/doctest was immediately copied to book-doctest01 in the
source log directory. This is compile-fence evidence. Separately the complete
chapter 31 producer/consumer programs were recreated under
/private/tmp/lykn-p12-a03-s04-cc01/book-example. The producer ran lykn dist;
only package.json, entry.js, private.js and nested/helper.js were copied
unchanged into the manual consumer, with cmp checks. The three programs were
compiled to consumer/target. lykn run --no-prompt --cached-only target/root.js
printed 42, target/helper.js printed 7, and target/private.js exited 1 with
ERR_PACKAGE_PATH_NOT_EXPORTED. Actual logs are book-example-stage01,
book-root01, book-helper01 and book-private01.

For book01 I performed the four native !-e/!-L checks myself immediately
before render01. Although the renderer exited 0, that is author self-check
and remains unaccepted. CDC independently performed four separate native
checks of !-e and !-L on exact BOOK/target/p12-a03/s04/cc01/book02 and
render02.log, all exit 0, and released the exact command. I then ran from
BOOK cwd with the strict Book PATH and narrow existing network escalation

```
make build-mdbook PUBLISH_CONTENT=target/p12-a03/s04/cc01/book02 > target/p12-a03/s04/cc01/render02.log 2>&1
```

Exit 0. The retained normal HTML and EPUB are under
BOOK/target/p12-a03/s04/cc01/book02. The renderer reported the existing
mermaid 0.5.0 versus mdbook 0.5.4 warning. Inspected all three rendered HTML
pages and the corresponding EPUB HTML, including complete chapter 31 programs,
local payload instructions, native scoped FFI recipe, cross-chapter links and
section-name prose. EPUB nav.xhtml names all three pages. unzip -t passed
without errors. EPUB SHA256
b10da53aa3e6fa6da0cb88373133065556a678afdd11db10b5fac8423931d052.
The result is author verification; independent acceptance remains with CDC.

## Followup01 phase 1 readback

Read the full committed cc-prompt-iteration01.md (9e80d8d0), original
assignment and actual cc-evidence above. Rechecked branch, worktree list,
HEAD and clean status for SOURCE codex/p12-a03-source
af2021e9249a65106f591bb210a63ab6413752c0 and BOOK codex/p12-a03-book
8d151fde263639b78dd59b66c4c2a6690d32e541. Prior full manifest and skill/AGENTS
receipts remain the earlier intake; refreshed the affected contexts below.
No product edits, build, test, render or index mutation in this followup.

Source dist.rs:202–219 clean_relative_path rejects empty, backslash, control,
absolute and drive-style paths and empty/dot/parent components, accepting a
leading ./ for callers. At 2602–2637 admitted_files checks the staged regular
file with symlink_metadata, requires UTF-8, requires clean_relative_path(name)
to equal the relative path, and rejects * ? [ ] { } ! with contextual
PublicExports. The BTreeSet supplies sorted literal entries. The test at
public_exports_and_files.rs:445–454 stages a live a*.js and expects the unsafe
literal payload path error. The public error at dist.rs:57–63 covers safely
unrepresentable exports or staged payloads; build_dist #Errors at 2824ff
distinguishes initial preflight from later payload/IO failure and permits
partial output. This guard applies to literal payload entries, with no global
symlink ban, atomicity guarantee or inference about npm packing.

Reread source guide10:553–569 and guide15:1005–1165 (ID-04d/04e), and
Book CLI distribution section 108–157. All describe the sorted literal
payload and distinguish it from exports, but omit the supported filename
boundary. Proposed one short sentence in each existing files paragraph
explaining clean UTF-8 relative paths and rejection of * ? [ ] { } !.
Keep the existing scope and partial-output language, navigation and all
other lesson text. Only those three prose files may change.

After CDC's committed reviewed release, use the initial literal strict PATH
and cc02 evidence home, verify which npm node and current bin/embedded bytes,
commit source prose and run make check-cited-paths against the commit.
Run current-bin three-path --fence lisp selection, immediately copy actual
target/lykn/test/doctest to cc02/book-doctest01. Retain prior native, full
and publishing proof only at its actual executable revision after confirming
the prose-only diff; retain the two unrun npm bodies and 15 Book tool tests
at their actual revision. Request CDC/root four separate native absence
checks and exact release before the prescribed book01/render01 normal
renderer. Inspect actual HTML/EPUB contexts, links/nav and CRC. Commit only
the three permitted prose paths with both trailers and yield clean pins.
No build, test or render has occurred in this followup intake.

## Followup01 phase 2 actual author return

CDC committed reviewed pre-edit release d6ef0821. I changed only the two
source guide paragraphs and the Book CLI paragraph. SOURCE commit
4bd75e45b7dea4abb7a06ebde0183b8b158ac8c7 follows af2021e9. BOOK commit
51ae10d9b8454d318ef01663be4bca8c68844326 follows 8d151fde. Both trees and
indexes are clean. Both commits have the required contiguous Codex and Billo
AI trailers. Exact source diff from af2021e9 is five inserted lines in
docs/guides/10-project-structure.md and 15-lykn-cli.md. Exact Book diff is
two inserted lines in src/part6/chapter30/4-lykn-cli.md. No executable,
test, snapshot, configuration, or other Book content changed.

The new sentences describe clean UTF-8 relative literal payload entries and
the rejected characters * ? [ ] { } !, matching admitted_files and
clean_relative_path. No global symlink rule, atomic staging or npm pack claim
was added. The source/Book diff checks passed. SOURCE and BOOK strict PATH
native which npm node each exited 1 with empty output. Existing cc01 XDG
and Deno cache were reused with their original provenance. The current
bin/lykn equals target/release/lykn and retains SHA256
f2a6d73597f86be20e4586a58cb4c6b8d278b906b66d9ddbe194bde3e0266271.
Extracted compiler.js, deno.json and deno.lock compared equal with current
embedded source. The earlier full, publishing, actual consumer and native
proofs remain attached to af2021e9 and that executable, with the two
conditional npm bodies unrun. CDC separately reported its independent
exact-af controls. No new full/native run is claimed at the prose HEAD.

After source commit, make check-cited-paths exited 0, 64 documents and 601
historical citations, in SOURCE/target/p12-a03/s04/cc02/citations01.log.
From SOURCE cwd the current bin ran the following, exiting 0 with 19 passed
and zero failed, in cc02/book-fences01.log.

```
lykn test --docs /private/tmp/lykn-p12-a03-book/src/part3/chapter16/6-module-design.md --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter30/4-lykn-cli.md --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter31/5-deployment.md --fence lisp
```

The actual target/lykn/test/doctest was immediately copied to
SOURCE/target/p12-a03/s04/cc02/book-doctest01. The runtime programs remain
unchanged and their actual execution is at the earlier paired candidate.
The 15 Book tool tests remain the earlier actual result for unchanged tool
sources.

CDC independently ran four native checks immediately before release
of the renderer command. Its !-e and !-L checks of exact
BOOK/target/p12-a03/s04/cc02/book01 and sibling render01.log each exited 0
with empty output. After CDC's release I ran from BOOK cwd with the exact
strict Book PATH and narrow existing network escalation

```
make build-mdbook PUBLISH_CONTENT=target/p12-a03/s04/cc02/book01 > target/p12-a03/s04/cc02/render01.log 2>&1
```

Exit 0. Current normal HTML and EPUB are in
BOOK/target/p12-a03/s04/cc02/book01. The existing mermaid version warning
reports 0.5.0 versus mdbook 0.5.4. Inspected all three HTML chapter contexts,
the EPUB chapter 30 filename text and chapter 31 complete example, the
cross-chapter .html links and EPUB nav entries. The new literal restriction
appears in both formats. unzip -t passed with no errors. EPUB SHA256
ecb1063b5eb295c05ca66fbb6bdd7e61ae7b8d6029d743f732ce8378f891c725.
All earlier attempts and outputs remain retained. Independent acceptance
and delivery remain with CDC.
