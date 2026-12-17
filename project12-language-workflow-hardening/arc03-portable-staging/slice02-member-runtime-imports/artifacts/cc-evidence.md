# S02 CC evidence

## Phase 1 intake, 2026-12-17

Assignment `cc-prompt.md` at c0b66ab3 and preserved correction
`cc-prompt-iteration01.md` at c7ffe1fa. CC OpenAI gpt-6-luna high, fresh
context, reports to CDC OpenAI gpt-6.1-sol high. The correction changes only
the Book render command. No semantic refinement has executed. Both product
trees remained clean throughout this intake. No product/helper/test edits,
build, candidate tests, render, Git ref/index mutation or fetch were made.
CDC retains product mutation and execution ownership until its committed
reviewed pre-edit release. M01–M10 remain open for independent disposition.

`/private/tmp/lykn-p12-a03-source` is `codex/p12-a03-source` at
`d91e3ba6443bb05c9a5d5d31a18b7a6510bc5b57`; `/private/tmp/lykn-p12-a03-book`
is `codex/p12-a03-book` at `a3da36ad895aeb5d51cbb3e336c77e483fc47b3f`.
Read-only `GIT_OPTIONAL_LOCKS=0 git -C … status --short --branch` and
`rev-parse HEAD` returned those branches and pins, with no dirty paths.
Planning is the existing `lang/.worktrees/planning` branch. Its state can
advance independently. Only this evidence file is CC-owned in phase 1.

## Reading coverage

Full active initial and correction prompts, current slice plan and ledger,
project plan and ledger, Arc03 plan and ledger, and assessment/design read.
Read the original full-stack README and handoff, S03 close/current CDC review
and preserved correction02, S01 close/current CDC review and follow-up03,
and EC-01 residual. Read the registered shadow fixture's configs and Lykn
sources, the actual S03 alias input/generated metadata and failing run log,
and the shared-readiness source/config and precedence/fallback logs.
S01's failed review01 and corrected review02 remain distinct. Current S01
full check had 490 passing documentation tests and 15 skipped fences, not
15 ignored Rust tests. S03's metadata success and alias failure coexist.

Read the full source and Book AGENTS, source `skills/lykn/SKILL.md`,
`docs/philosophy.md`, `docs/guides/09-anti-patterns.md`, Book `book.toml`
and Makefile, and all four assigned Book chapters in full. Read complete
`root_runtime_imports.rs`, `npm_dependency_metadata.rs`,
`source_module_imports.rs`, `dist_live_outputs.rs`, `plugins_package_dist.rs`,
`publishing_cross_package.rs`, `publishing_build_each_kind.rs`,
`publishing_dry_run.rs` and `publishing_real_packages.rs`. Read the owning
config definitions/readers/normalizer and its call sites, dist planning,
inventory, source resolution, staging and metadata callers, main run/dist
and config selection, Makefile gate routes, source guide10 ID-13–16 and
22–26 and guide15 ID-04d/e, native setup and overlay sections. Read the
retained Mycelium `artifacts/spikes/01-turso-persistence/app/README.md`,
project and member config and complete `packages/turso-smoke/mod.lykn`, plus
the original staging workflow and configs. No app or Chapter39 ownership.

Loaded full installed SKILL.md for collaboration-framework, project-management,
engineering-methods, work-verification, agent-coordination, testing,
rust-guidelines and javascript-deno-guidelines. Host skill root is
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Read PM guides README, 01, 02 and 03 including iteration preservation and
issuing; engineering 01 lines 26–135 and 330–554 and full 07; verification
01/02/05, testing 01/03, coordination 02. Rust guides 03 EH-01/04/07/08/
10/12/13/14/23/24, 02 API-02/03/20/23/39, 04 OB-05/06/12/13,
11 AP-09/12/18/25/33/54/59, and 08 ordered-map guidance. Recovered
truncated combined reads with bounded ranges. Before dependent self-review
load code-review guidance. CDC owns closing retrospective with
methodology-stewardship. No JS helper is planned; the JS skill's ESM and
no-Node boundary informs review of existing emitted output only.

## Actual contract readback

At source pin d91e3ba6, `config.rs:391–450` separates package raw imports
from project raw imports and optional `nodeModulesDir`. `634–657` merges
local overlay only for effective dev configuration. `main.rs:736–760,760–850`
selects effective config for run and passes runtime flags to Deno; `1120`
calls dist on cwd. `dist.rs:2415ff` reads raw root and member configs,
plans imports and validates plugins before clearing dist, then stages each
member. Existing later failures can leave partial output. No general rollback
or safety guarantee for unrelated build paths follows.

`dist.rs:953–1120` resolves root local source/build namespaces against
registered packages, nested ownership and live output. It checks mapped build
path components with symlink-aware metadata (`935–951`), permits missing
fresh build components, and rejects ambiguous, missing or symlinked targets.
`1324–1343` inventories current owned `.js`, `.lykn`, `.lyk` to JS outputs.
`1603–1758` checks output collisions and resolves relative source imports;
`2119ff` excludes nested member ownership. Reuse these mechanisms for
member-relative mappings. Validate exact source suffixes, owned `.js` backed
by source, directory prefixes with live outputs, and confinement before dist
clear or compile. Reject stale-only, escaping, file/absolute, symlink,
nested-owner and ambiguous inputs with member config, alias and target.
Leave existing unrelated handwritten-JS behavior alone.

`1122–1168` currently only emits equal-key external overrides and rejects
other overlaps; a nonoverlapping member alias disappears. `1476–1543`
passes `plugin.or(member)` to the deno writer but uses plugin presence alone
for byte preservation; `1577` routes tooling through runtime. `1545–1575`
keeps macro policy distinct and `1170ff` handles plugin JSR mappings.
`2227–2272` writes member imports at that member's generated deno.json
base; `2333ff` writes the generated root workspace/imports and explicit
node policy. Plan each ordinary member's own raw map, with external targets
literal and local mappings translated to its own live output. Keep root
defaults once at root, without dev overlays, tasks, locks or grants. Deno
chooses exact and longest matching prefixes at the member base. Test actual
resolution as well as JSON. Cross-member edges use root mappings.

`1438–1458` rewrites literal `from 'KEY` and `from "KEY` only for raw
root keys ending `/` whose targets begin `./packages/` or
`./target/lykn/build/`. This ordered text replacement emits `@lykn/KEY`.
A member exact key beneath that prefix and a more specific member prefix
must also receive the corresponding emitted spelling in that member map.
Keep the original keys; add compatibility entries only for actual rewrites.
Reject incompatible explicit/generated collisions with both contexts. Check
both quote spellings and avoid a global rewrite change or plugin mode switch.

`2274–2331` merges root npm defaults then exact member aliases before
`config.rs:468–484,487–590` normalizes identity, literal versions and
legacy `./packages/` prefix caret conversion. `extract_npm_deps` reports
typed Invalid/Conflict, ordered deterministically; do not add another parser.
`publishing_cross_package.rs:92` also uses that API. Fallible public docs need
real `# Errors` sections under Rust EH-14/API-20. Return contextual errors
through Result, retaining owned values only where needed. Keep insertion order
in IndexMap and deterministic error ordering in BTree collections.

The retained `slice01…/artifacts/review01/shadow` has root `helper` to the
registered root-helper value 7, and member `helper` to `member-helper.lykn`
value 42; `mod.lykn` asserts 42 and `observer.lykn` prints the value.
S01 correctly rejects it before staging. Shared-readiness
`member-precedence01.log` and `root-fallback01.log` distinguish actual 42
from root fallback 7. S02 must stage and relocate the registered graph with
unchanged metadata/payload and run 42, plus root-only 7 control. S03's
`target/p12-a03/s03/cdc01/alias01` has `generator` →
`npm:astring@1.9.0` and its slash prefix, correct package dependency identity,
but generated member deno.json lacks imports and `run-alias01.log` fails
resolving generator. Require the actual generated program to produce 42.
The canonical registry-name control remains successful. Metadata alone is
insufficient and no consumer map may rescue either run.

Book `src/part3/chapter16/6-module-design.md` teaches module ownership;
`src/part6/chapter30/4-lykn-cli.md` and `5-project-structure.md` teach the
CLI, dependency bases and scoped native setup; `src/part6/chapter31/5-deployment.md`
teaches whole-workspace relocation. Replace their still-current limitations
with a complete local example and honest precedence/ownership and external
alias guidance. Use actual Surface Lykn, top-level exports and bind, lisp
fences, and runnable assertions. Keep whole workspace vs standalone/npm and
browser distinctions, native trust and exact scoped grants. Chapter38's
browser distinction stays context, Chapter39 belongs to Mycelium. Cross-format
links use actual chapter `.html` targets with section-name prose.

## Planned proof after committed CDC release

No commands below have been run in this phase. Before the first build, use
native `/usr/bin/which npm node` with exit 1 and empty output under
`PATH=/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`.
Use that literal PATH for every source gate. Book prepends only
`/private/tmp/lykn-p12-a01-tools/bin` and repeats the absence check. Verify
Deno 2.9.6, Rust/Book tools and actual platform rather than trusting labels.
Use initially empty `SOURCE/target/p12-a03/s02/cc01/xdg-cache` and an
explicitly sourced warm Deno cache copy under `…/cc01/deno-cache`. Compare
fresh extracted compiler bytes to committed embedded bytes. EC-01 in
`embedded.rs:17–65` checks version and metadata without JS byte identity;
the copied stale control retained 6391de… while current fresh bytes were
76f963… at S01. P08 owns repair. No copied materialization cache.

* M01 requires this actual readback and CDC's committed release before any
  dependent changes. M02–M04 use actual dist CLI controls for ordinary runtime
  and tooling, two owners with distinct helpers, exact and prefix local source
  and `.js` output spellings, relative source control, registered root7/member42
  and root-only7, root legacy prefix with exact-under-prefix and nested-prefix
  overrides, explicit/generated alias collisions, and exact external override.
  Compare source config bytes and inspect generated maps and actual execution.
  Negative missing/stale/escape/absolute/file/symlink/nested/collision inputs
  must fail contextually before promised dist clearing or writes. Use owned
  sentinels and before/after outside hashes, preserve unrelated JS and assets.
* M05 uses whole unedited copies outside source ancestry, including the retained
  generator program and the complete Book example. Compare generated payload
  and config before/after except Deno's separately observed node_modules/lock
  preparation. Native controls use the original 35-check workflow and fresh
  Turso smoke: actual stage, explicit `deno install --config project.json
  --cached-only`, FFI denial, scoped 35/35, smoke create0, fresh frozen readonly0,
  absent readonly1 and absent path checks. Deno 2.9.6/macOS ARM64, Turso 0.8.4
  actual Mach-O arm64 `turso.darwin-arm64.node` and hash, exact FFI file,
  `NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI`.
  Limit reads to required paths, network loopback only for workflow, deny run
  and writes as in the retained recipe. Native OS I/O lies outside Deno's
  filesystem sandbox. No cold-registry, cross-platform, browser or npm pack
  claim. No broad grants or lifecycle scripts.
* M06 runs focused tests, unmodified `make check` and `make test-publishing`,
  then fresh own-bin/five packages and `bin/lykn dist`, and committed-HEAD
  `make check-cited-paths`. Capture exact exits, test populations, warnings,
  manually inspect relevant snapshots. `publishing_dry_run.rs:180` and
  `publishing_real_packages.rs:125` return SKIP if npm absent. Observe each
  unchanged test with `--nocapture` and report two unrun npm bodies per full
  suite even if Cargo says green. Preserve failures and fresh numbered logs.
* M07 runs actual SOURCE/bin/lykn from SOURCE cwd with `test --docs` for the
  four absolute Book paths and `--fence lisp`, requiring nonzero selected
  count. Save actual SOURCE/target/lykn/test/doctest immediately to fresh
  `SOURCE/target/p12-a03/s02/cc01/book-doctest01` before other test commands.
  These compile fences do not execute the examples. Run the actual complete
  program by staging and relocating separately. M08 runs Book `make test-build`
  and normal HTML/EPUB build with current Book config and tools. Inspect actual
  four chapter passages, headings, fences, ZIP CRC, href destinations and
  EPUB nav/toc in both formats. No graphical or edition-wide human acceptance.
* M09 belongs to CDC after stable paired yield. Refresh refs, preserve recovery
  and foreign work for any required safe rebase, revalidate changed baseline,
  FF-only normal push release/0.6.x and Book main, exact source CI and public
  Pages/latest EPUB bytes/digest, integrated fresh own-bin and route. M10
  needs independent review, full row walk, retrospective/bubble-up and actual
  normal planning push/readback before S04. No force, tag, registry release,
  lang main promotion or Arc04 dispatch. No self-acceptance.

## Renderer correction and missing inputs

Book Makefile lines 4–5, 26–33, 43–48 and 76–78 show `build` invokes
`clean-all`, `build-mdbook`, `build-calibre`. `BUILD_DIR` is unused;
`PUBLISH_CONTENT` defaults to `book` and cleanup removes it. The initial
literal must never execute. `book.toml` enables HTML and EPUB. The corrected
normal renderer is `make build-mdbook PUBLISH_CONTENT=target/p12-a03/s02/cc01/book01`
from BOOK cwd, redirecting to `target/p12-a03/s02/cc01/render01.log` under the
explicit Book PATH in correction01. Before that exact command CDC/root must
independently observe four native checks, `! -e` and `! -L` for each absolute
book01 and render01.log, immediately before execution. Any existing or
dangling path requires fresh literal numbered destinations and checks.
No render occurred in intake. No missing required input identified after
recovering truncated reads. The command correction is binding; no change to
scope, approval, or evidence requirements is implied.

## Phase 2 implementation and paired yield

CDC committed the independent pre-edit release at `71c25e53`. I implemented
the original issued prompt and correction01 without changing either. Product
source commit `4e484cd37d525eb50c2c266f651fad6f906e9cec` and Book commit
`adf82b6a9302060fb37c091bf0217aec997b557a` are clean on the specified slice
branches. Both carry the contiguous Codex and Billo AI trailers. The first
Book commit attempt failed before acquiring the shared worktree index lock
under the sandbox. The same exact four-path commit succeeded with narrow
tool escalation. No source/Book fetch, integration or push was performed.

### Implementation readback

* `crates/lykn-cli/src/dist.rs:1138` validates each ordinary member target
  against its own canonical source and live JS-output inventory
  (`:1450`), excluding nested owners and rejecting unsafe paths, symlinked
  ancestors, missing and ambiguous output. A `.js` spelling can be backed
  by live Lykn before an output exists. External targets retain their literal
  values. Contextual errors use the member config, alias and target (`:1122`).
* `dist.rs:1229` retains each member map at the generated member base.
  Legacy root-prefix rewrites (`:1564`) receive compatible member aliases
  for exact and nested keys, including a broader member prefix over a narrower
  root prefix. Incompatible explicit/generated keys fail. Root defaults remain
  at the root, and the npm metadata path retains exact-key selection and
  `config.rs:536` normalization. Plugin and macro policies remain separate.
  `dist.rs:2541` plans before clearing dist. Sequential staging can still
  leave partial output on other failures.
* `tests/member_runtime_imports.rs:92,182,215,247,312,391` exercises two
  owners, runtime/tooling, exact/prefix/source/output spellings, the real
  generator, local override of root npm, opposing raw/staged prefixes,
  collision and invalid/symlink/ambiguous inputs. The previous conservative
  overlap negatives in `root_runtime_imports.rs` become genuine invalid
  targets; the new positive controls preserve their distinguishing cases.
  `npm_dependency_metadata.rs` adds the actual nested legacy source.
* Source guides 10 and 15 describe the ownership and limits. Book chapter16
  module design introduces local aliases, chapter30 CLI and project structure
  explain generator identity and member bases, and chapter31 deployment gives
  the full relocated workspace example. Whole-workspace Deno resolution,
  npm metadata, registry exports and standalone-package limits remain distinct.

### Actual executions

Source logs and snapshots below are under
`/private/tmp/lykn-p12-a03-source/target/p12-a03/s02/cc01/`. The literal
validation PATH was `/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`.
Book prepended `/private/tmp/lykn-p12-a01-tools/bin`. Native `which npm node`
returned 1 with no output for both. Deno 2.9.6 aarch64-apple-darwin,
rustc 1.97.0, mdbook 0.5.4, epub 0.5.4, mermaid 0.17.1. All source commands
used the initially empty owned `xdg-cache` and owned `deno-cache`. The latter
was copied warm from Mycelium's `workbench/turso-smoke-cache`; after
`focused-other01` failed four plugin cases loading uncached JSR, only the
`remote` subtree from S01 `cc01/deno-cache` was copied into the current Deno
cache. No prior XDG was copied. Current extracted compiler, deno.json and
deno.lock matched their embedded source hashes respectively
`76f96315e92fd9c48dafee5935a66bbb5ac97928b6acd91c29c7a2fecd954f4b`,
`d5babd2afb670544d35588b81be6bcf44b945d680fa981ddbe9bc8f27added70`,
`739f42d4212589d44d2d621943be66739b4ccd9747a3823699f2bdeeb29db728`.

* `shadow-red01` failed on wrong cwd; `shadow-red02` rejected root/member
  overlap, exit 1. `alias-red-stage01` exited 0 and `alias-red-run01` exited
  1 on missing generator import. Current `shadow-stage01`/`shadow-run01`
  exited 0, actual 42; source-only root control `shadow-root-stage01` and
  `shadow-root-run01` exited 0, actual 7. `alias-stage01`/`alias-run01`
  exited 0 with generated generator mapping and astring 1.9.0 identity.
  Whole copies were unedited; `cmp` verified the relocated alias config,
  package metadata and JS against producer output after execution.
* `member-focused01` passed 5; `member-focused02` passed 5/6, with a missing
  raw root JS target in the new test fixture. Corrected that fixture;
  `member-focused03` passed 6/6. `focused-other01` exited 101 for the four
  uncached JSR loads. After the remote-cache copy, `focused-other02` passed
  plugin 9/9 and failed one old metadata fixture with a nonexistent member
  prefix. Added genuine owned source; `focused-other03` passed all seven
  requested suites. `invalid-reject01` exited 1 on the member symlink;
  `invalid-before01.sha256` and `invalid-after01.sha256` compare equal for
  config, outside source and dist sentinel.
* `make check` `check01` exited 2 after 266/267 Rust tests because the
  sandbox denied the scoped loopback listener. `check02` outside sandbox
  reached two failed `native_test` cases, `trailing_deno_deny_remains_effective_after_existing_all_grant`
  and `directory_run_keeps_symlink_alias_name_and_executes_selected_test`.
  Both reported the debug binary older than crates sources. The debug binary
  mtime 13:46:57 preceded the final test fixture mtime 13:53:00. The tests
  set `LYKN_BIN=CARGO_BIN_EXE_lykn`, and `native/test.rs:568–583` compares
  that binary against all Rust source/test mtimes. No prior debug hash was
  captured, so its contents cannot be established retrospectively. Touching
  the already modified `dist.rs` forced a genuine rebuild without content
  changes. `check03` outside sandbox exited 0, Rust/lint/format/clippy green,
  1776 suite tests (98 steps), 490 doc blocks passed and 15 skipped.
* `make test-publishing` `publishing01` exited 2 at the same sandbox loopback
  denial, `publishing02` exited 0 outside sandbox. Separate unchanged
  `npm-dry-unrun01` and `npm-real-unrun01` targeted tests each report Cargo
  1/1 with `SKIP: npm not found on PATH`. Both npm bodies remain unrun.
  No npm pack or publication proof is claimed.
* `fresh-artifacts01` and `own-dist01` exited 0 for lang, browser, testing,
  htmx and consl. `citations01` ran after the source commit and passed 64
  documents with 601 historical citations accepted through the census.
  Baseline bin SHA256 was `557cfbddc8e9186447ec5696ef452458ff2c86becbdcb1a5cafa4df295d96feb`.
  The final bin and release binary both hash to
  `7fd099bf65b1c21b082a95e39f7048cd8a5dd9b97312ce74ed48fd19e33df5ed`.
  Baseline bin/build/dist/doctest were copied into fresh `baseline-*` paths
  before the Makefile refreshed ordinary outputs.
* The retained original Mycelium native source was staged and copied whole
  outside source ancestry. `native-prepare01` used explicit
  `deno install --config project.json --cached-only`, reusing three cached
  packages and downloading zero. The actual Mach-O arm64 library SHA256 was
  `262ffe6e4fd0dcb5aef9d5098bd93f09ab4e2ddab34ee9551bfd7b2e0488b916`.
  `native-deny01` exited 1 with NotCapable for FFI. `native-workflow01`
  exited 1 because the consumer's database directory was absent. After
  creating only that owned directory, `native-workflow02` exited 0 with
  35/35 checks. Browser execution was not run. Runtime used the exact
  platform FFI file, scoped read paths, loopback network, denied run/write,
  and the three named NAPI environment permissions. Native OS I/O remains
  outside Deno filesystem scopes.
* `smoke-stage01`/`smoke-prepare01` exited 0; `smoke-run01` created and
  queried the row, `smoke-verify01` reopened read-only in a fresh process,
  and `smoke-absent01` exited 1 without creating the absent DB. The smoke
  used denied net/run/write, scoped node_modules read, the same exact FFI
  file and three environment names. Sidecars remain in the owned consumer.
* `book-fences01` used source bin from source cwd, all four absolute Book
  paths and `--fence lisp`, 14 passed, 0 skipped. The actual generated
  doctests were immediately copied to `book-doctest01`. The separate complete
  Book deployment example staged and ran from the whole copied workspace,
  `book-example-stage01`/`book-example-run01`, actual 42. The CLI generator
  example with `nodeModulesDir=auto` staged and ran from its copied workspace,
  `book-generator-stage01`/`book-generator-run01`, exit 0 with cached
  astring initialized. These use warm cache, not a cold registry.
* Book `target/p12-a03/s02/cc01/test-build01.log` records fmt/clippy and
  15 tests passed. Corrected `make build-mdbook PUBLISH_CONTENT=.../book01`
  `render01.log` exited 2 on sandbox DNS for the Creative Commons badge.
  After the independent four absent-path checks, the identical normal
  renderer to `book02` under narrow network escalation exited 0, with the
  existing mermaid 0.5.0/0.5.4 version warning. `epub-crc02.log` reports
  clean CRC, EPUB SHA256
  `12361b4ce74566891ddd0adcaaa4631f4d891a7078407245dc33cb476b1767d0`.
  I inspected the four actual HTML/EPUB passages, fences, relative `.html`
  links and EPUB nav entries against their target files. No PDF, browser,
  graphical or edition-wide human acceptance is claimed.

`source-commit01.diff` and Book `book-commit01.diff` retain the exact
committed changes. No generated payload or config was hand-edited. Both
product trees are clean. I yield exclusive source/Book mutation, index and
build execution ownership to CDC now. Independent acceptance, delivery,
public verification and planning closure remain CDC's work.

### Literal native handoff completion — captured by CDC after yield

CDC requested the missing complete argv as a read-only factual handoff. The
same CC returned the following actual prior invocations without edits/reruns;
these remain CC attestation, not new independent proof. Source/Book ownership
stayed with CDC. All commands used literal environment:

```
PATH='/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin' XDG_CACHE_HOME='/private/tmp/lykn-p12-a03-source/target/p12-a03/s02/cc01/xdg-cache' DENO_DIR='/private/tmp/lykn-p12-a03-source/target/p12-a03/s02/cc01/deno-cache'
```

Workflow producer `/private/tmp/lykn-p12-a03-s02-cc01/native-producer`, actual
command cwd `/private/tmp/lykn-p12-a03-s02-consumer-cc01/native`, whole copied
dist. Exact denial and success (logs under SOURCE/target/p12-a03/s02/cc01):

```
lykn run --no-prompt --cached-only --frozen --deny-run --deny-write --allow-net=127.0.0.1 --allow-read=./node_modules,./full-stack-spike/client.js --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI full-stack-spike/workflow-checks.js
lykn run --no-prompt --cached-only --frozen --deny-run --deny-write --allow-net=127.0.0.1 --allow-read=./node_modules,./full-stack-spike/client.js --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node full-stack-spike/workflow-checks.js
```

Redirects respectively native-deny01.log and native-workflow01.log/02.log. Both
success-command attempts used narrow loopback tool escalation; unchanged02
followed native mkdir target. Denial1, initial setup1, success0/35 as above.

Smoke producer `/private/tmp/lykn-p12-a03-s02-cc01/smoke-producer`, command cwd
`/private/tmp/lykn-p12-a03-s02-consumer-cc01/smoke`. Actual create/verify/absent:

```
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node turso-smoke/mod.js -- smoke target/smoke01.db
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node turso-smoke/mod.js -- verify target/smoke01.db
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node turso-smoke/mod.js -- verify target/absent01.db
```

Logs smoke-run01/verify01/absent01:0/0/1, absent !-e/!-L before/after. mkdir target
preceded smoke. Both native consumers first ran literal `deno install --config
project.json --cached-only` under the same environment; whole dist was copied
before preparation. No generated metadata/payload rescue.

Book actual producers `/private/tmp/lykn-p12-a03-s02-cc01/book-example/producer`
and `.../book-generator/producer`; each sibling consumer receives its entire
dist. From producer `lykn dist`; from respective consumer `lykn run --no-prompt
--cached-only app/main.js` or `lykn run --no-prompt --cached-only npm-check/mod.js`,
same environment. Output42 and exit0 respectively as already recorded.

## Follow-up02 intake, before any product edit

Read the preserved `cc-prompt-iteration02.md` in full, initial prompt §§2, 3,
5, 6 and source `AGENTS.md`. Observed clean source
`4e484cd37d525eb50c2c266f651fad6f906e9cec` on `codex/p12-a03-source` and clean
Book `adf82b6a9302060fb37c091bf0217aec997b557a` on `codex/p12-a03-book`.
No product edits or builds were performed during this intake.

At source `crates/lykn-cli/src/dist.rs:2533–2541`, public `build_dist`
returns `Result<Vec<BuiltPackage>, DistError>` and its current rustdoc
describes the staging action and result but lacks `# Errors`. Rust guide
`03-error-handling.md:529–562` EH-14 and `02-api-design.md:607–653` API-20
require that section for public fallible functions. The issued contract
already promised it. The narrow repair is the preceding docblock only.

The current body (`dist.rs:2541–2640`) reads project config and resolves
workspace members before planning plugin or ordinary runtime imports,
validating member overrides and plugin metadata. `workspace_packages:583`
reports empty workspaces, unsafe or duplicate identities and unreadable
member configs. `staged_runtime_imports:953`, `staged_member_target:1138`
and `plan_member_overrides:1229` reject unsupported, conflicting, unowned or
unsafe mappings. `DistError:20–84` also represents config, I/O, serialization,
language, plugin, workspace identity, source module, npm dependency and
root/member import failures. `stage_runtime:1602` compiles and copies live
sources, writes config and npm metadata (`write_package_json:2400` calls
`extract_npm_deps`), and can fail after output has begun. Macro and tooling
routes follow at `:1671` and `:1703`. Planning and initial plugin validation
precede dist clearing at `:2569`; subsequent sequential staging and final
workspace-config writes can leave partial output. The ignored remove result
and later fallible operations do not establish rollback or global write safety.

Retain independently reproduced executable evidence at source `4e484cd3`,
bin `7fd099bf…df5ed`, and Book `adf82b6a`. A comment-only diff can preserve
that evidence with its original pins. Follow-up02 calls for fresh focused
fmt, rustdoc generation and committed citation checks, actual generated-doc
inspection, manual doc-only diff, one exact-path source commit with trailers,
and clean paired yield. No full rerun or Book commit is called for. Use the
literal restricted PATH and fresh `cc02/xdg-cache` if needed. No missing
input remains. CDC retains product ownership pending its committed release.

## Follow-up02 implementation and stable yield

After the CDC committed checkpoint `f0e29cf6`, I changed only the Rustdoc
immediately above `build_dist`. Source `90c0a9a6bc436c348019ff4b9d32701f6a1bbe8c`
is clean on `codex/p12-a03-source`. Book remains clean at
`adf82b6a9302060fb37c091bf0217aec997b557a` on `codex/p12-a03-book`.
`source-commit01.diff` shows 16 added doc-comment lines and no executable
changes. The commit carries both required contiguous trailers.

The new `# Errors` links to configuration, empty workspace, identity,
root/member/source import and plugin errors, then describes initial import
planning and plugin validation before dist clearing. It separately names
language, npm dependency, serialization and I/O failures during later
sequential staging, which can leave partial output. These statements follow
the actual `build_dist:2557` and stage/write calls reviewed in intake.
No rollback or global write-safety guarantee is added.

Under the issued literal restricted PATH, native `which npm node` returned
1 with no output. `SOURCE/target/p12-a03/s02/cc02/` contains `fmt01.log`
(`cargo fmt --all -- --check`, exit 0), `rustdoc01.log` (`cargo doc -p
lykn-cli --no-deps`, exit 0), `citations01.log` (`make check-cited-paths`
at committed HEAD, exit 0, 64 documents/601 historical citations), and the
exact commit diff. The fresh `cc02/xdg-cache` was initially empty. Actual
`target/doc/lykn_cli/dist/fn.build_dist.html` has the Errors heading, working
links to all listed variants and the preclear/partial-output explanation.
Rustdoc reported three unrelated pre-existing broken-link warnings in
`config.rs:226` and `main.rs:206` (two); no new dist.rs warning. Those files
were unchanged and remain outside the assigned docblock repair.

The unchanged bin still hashes to `7fd099bf65b1c21b082a95e39f7048cd8a5dd9b97312ce74ed48fd19e33df5ed`.
Full executable/native evidence remains at source `4e484cd3` and that bin,
with Book `adf82b6a`; no full, publishing, native, Book fence or render rerun
was made for this comment-only change. No Book commit was made. I yield
exclusive source/Book mutation, index and build execution ownership to CDC
now for independent doc-only assessment and delivery.
