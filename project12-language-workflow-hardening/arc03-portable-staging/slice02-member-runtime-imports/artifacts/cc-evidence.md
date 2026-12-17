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
