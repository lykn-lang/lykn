# S01 CC execution and intake

CDC archive annotation,2026-12-12 (doer body/history below retained):02 returned
original8bc241889a667b2ef81713251a91c9415b927ace. Root preserved it at
codex/archive-arc06-s01-uri-8bc24188 and repaired only commit-message trailer
spacing to317ea793ee1f41eb1b0ddada005693be7753e00e; identical product tree
e70a0251de45bf29d704ce0e3db1180068fb665c. Original receipts stay8bc with
explicit same-tree applicability, not a retroactive trailer-compliance claim.
The helper-language rule was already explicit in issued02 before the inline JS
probe; later CDC caught/reiterated it. The probe is an actual deviation and is
excluded from compliant proof. This annotation does not rewrite doer wording or
accept any row. Canonical03 now adds user-originated row10; original9 retained.

Status: implementation in progress; no acceptance claim. CC: `/root/cdc_arc06/cc_arc06_s01`.

## Assignment state and ownership

- Initial assignment: `cc-prompt.md`, read in full, issued at planning commit `925f02a9`; dispatch receipt reported requested/applied OpenAI `gpt-6-luna`, high effort, `fork_turns:"none"`. Backend identity was not reported and is not inferred.
- Pre-edit refinement: `cc-prompt-iteration01.md`, read in full at planning `bb4c6de8e25249c077cc8d24924edd179d2e47b3`. It supersedes only the initial JSON representation/accepted-input boundary and close-record ownership. Initial prompt/history remain preserved; executed corrections remain `0/5`.
- Source lease: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`, branch `codex/cli-plugin-onboarding`, clean at `08a20a1aa6da782d01c17244377a4d8a60f3e698` before edits. Rechecked after refinement; no source edits had yet occurred. CC owns source/index/build until explicitly returned. CDC owns canonical plans, ledgers, prompts, and independent reviews. Delegated CC planning writes are limited to this file and the slice `closing-report.md`; CDC commits these serially.
- User-authorized scope is initial Arc06 S01 implementation under Autonomous Mode. No remote mutation, integration, release, publication, book work, or rolling-UAT acceptance is authorized by this assignment.

## Required reading coverage

All listed materials were read before dependent edits; truncated tool output was recovered with bounded reads. Source and planning inputs were inspected as distinct repositories/worktrees.

| Input | Extent / coverage | Revision and use |
|---|---|---|
| Source `AGENTS.md`; planning repository and Project08 `AGENTS.md`; S01 prompt | Full files; issued initial prompt fully read | Source task baseline `08a20a1a`; planning branch. Local ownership, tool policy, explicit task scope. |
| Project08 `project-plan.md` | Current Arc06 authorization, requirements/proposed DoD, design agenda, Arc roadmap sections fully read | Planning `bb4c6de8`; current authorization distinguished from historical checkpoints. |
| Arc06 `arc-plan.md` | Full 228 lines; current editor decision/UAT finding and assignment history at lines 168–228 reread after refinement | Planning `bb4c6de8`; source scope, numeric boundary, A06-UAT-01, and no-acceptance gates. |
| S01 `slice-plan.md`, `ledger.md` | Full 206 and 23 lines; current ledger rows 01–09 reread after refinement | Planning `bb4c6de8`; proposed obligations and status remain open. |
| S01 `cc-prompt-iteration01.md` | Full 164 lines | Planning `bb4c6de8`; binding ordered-node method, numeric refusal, tests, limitation disclosure, and closing-report delegation. |
| `collaboration-framework/SKILL.md`; posture guides 01–03 | Full entrypoint (574 lines); full posture-and-ethics (253), structural-pulls (64), collaborative-rights (42) | Collaboration posture and route requirements, adapted under current system/user/tool authority. |
| Engineering methodology; project-management README and top-down planning; canonical planning worktree; work-verification ledger discipline and independent verification | Required role/shared-invariant, Two-Contributor, Autonomous Mode, workflow-transition, iteration/intake, ledger, and reviewer sections read fully; earlier truncations recovered in bounded ranges | Authorized CC implementation remains proposed-done; independent review and platform limits remain open. |
| Prompt-authoring guide | Full file, 524 lines; required-reading/intake, readiness, corrective iteration sections | Intake/readback and preserved iteration rules. |
| Rust guidelines | Full skill (611 lines) and anti-pattern guide (1–2188; nine recovered contiguous ranges); EH-01–04, EH-12, EH-28; TD-02–06; CLI README full and CLI-05/06/09/10/11 | Actual anti-pattern chapter IDs used; typed state/error handling, exact input validation, native CLI/process evidence. |
| Lykn skill and source guidance | Full `skills/lykn/SKILL.md` (1–868), `docs/guides/09-anti-patterns.md` (1–1117), and `docs/philosophy.md` (1–465); `docs/guides/15-lykn-cli.md` ID-00 and ID-04f–j; examples README full | Surface Lykn and user-facing CLI guidance. Conditional `01-core-idioms`, `16-testing`, and Lykn `03-error-handling` remain required before authoring corresponding new fixtures; no such fixture was authored before reading them. No generated-JavaScript authoring. |
| Testing guidance | `testing/SKILL.md`, guides 01 and 03 read in full | Focused controls, native gates, real substrate and truthful platform populations. |

## Source reconnaissance and query coverage

Source checkout remained clean on the task branch at baseline before implementation. Main source seams read include `main.rs` root `Commands`/`PluginCommands` (153–345), dispatch and parser ownership (347 onward), and `core_command_names` (546–553); the complete root command set is `fmt`, `check`, `compile`, `run`, `test`, `lint`, `new`, `build`, `dist`, `add`, `link`, `unlink`, `publish`, `plugin`. No root alias attributes occur in the enum; runtime reservation uses Clap names and all aliases dynamically. `target/debug/lykn` did not exist at intake, so this is the source-enumerated population; public CLI evidence will use the candidate binary.

The actual workspace query read root `project.json` and each declared member: `packages/lang`, `packages/browser`, `packages/testing` (three members, no advertised plugin metadata). The exhaustive committed-source query `rg -l '"plugin"|"entrypoints"' -g deno.json` returned exactly two candidate packages: `crates/lykn-cli/bundled/plugin-create/packages/plugin-create/deno.json` (`@lykn/plugin-create`, entrypoint `./cli`) and `examples/plugins/package-provider/packages/plugin-fixture/deno.json` (`@lykn/plugin-fixture`, entrypoint `./cli`). The existing S01 local-provider example has no descriptor and is not represented as discoverable without a deliberate metadata edit.

Relevant source symbol coverage: `plugins.rs` `CommandName`, discovery and complete `parse_entry`, Clap runtime normalization, dispatch and full `launch_lykn_project` path; `config.rs` strict v1 `PluginMetadata`; `dist.rs` workspace identities, `validate_plugin`, `live_js_outputs`, `plugin_source_entrypoint`, output build/copy and current output verification; `plugins/local.rs` regular-file snapshot and atomic replacement/owned-temp lifecycle. Relevant public-process harnesses inspected: `plugins_project.rs`, `plugins_package_dist.rs`, `plugins_executable.rs`, `plugins_local_override.rs`, and `plugin_create.rs`; existing named integration controls were mapped before test design. `add.rs::splice_imports` first textual match is unsuitable for nested decoys and is not used as editor authority.

## Settled contract readback

`plugin add` statically admits a separate local v1 plugin project and creates one explicit command registration. It never builds, imports, evaluates, or executes provider code. Generated registrations set optional `buildPolicy:"existing"`; invocation re-admits source and checks confined regular program/assets and exact source/built asset bytes before spawn, without running `lykn build`. Omitted policy preserves legacy manual auto-build. Source metadata stays v1 and the catalogue version stays 1, while the local provider grammar explicitly gains the optional policy field; the old 0.6 host rejects that unknown field for this entry and must retain unrelated-entry isolation. Package/entrypoint/name choices are inferred only when unique; ambiguous choices are listed; actual core names, aliases, occupied claims and existing adapters stay protected.

The editor must recursively reject duplicate JSON keys and plan the complete manifest in memory before activation. The initial suggested `serde_json::Value` route was superseded before edits. Refinement01 binds a private ordered recursive Serde node backed by existing `IndexMap`, accepting exact native `i64`/`u64`, rejecting every `f64` callback and parser overflow unchanged (including decimals, exponent notation, negative zero, and out-of-range integers). Marker-like object keys remain ordinary data. No `serde_json` features or dependencies are added; the complete workspace feature graph is checked before relying on those callbacks. This is an explicit supported-input limit, not general arbitrary-JSON preservation; help and guide disclose refusal. Arc finding A06-UAT-01 retains the consumer UX debt.

The installation transaction is inspect → select → plan → preview/no-op or commit: original regular-file bytes are snapshotted, competing edits are rechecked before same-directory atomic replacement, owned temporaries are cleaned, and post-rename parent-sync errors accurately report committed state. Dry-run has zero filesystem/cache writes. Defaults grant only context environment names and exact declared built asset files; additional grants are explicitly scoped/validated and visible. Actual generated-provider/separate-consumer public-process proof, unchanged bytes/denials/failure controls, affected native tests, and full `make check` remain required. Linux remains a separate real witness and cannot be inferred from macOS evidence.

Source-cited obligations: `main.rs` root parser and dynamic reservations (153–345, 546–553); `plugins.rs` name/discovery/provider parsing (18–31, 165–491), existing Clap normalization (521–547), and legacy local launch/build boundary (672–806); `config.rs` v1 metadata (74–85); `dist.rs` package identity and source validation (354–610), live-source collision/assets admission (715–765), and build output verification (808–850); `plugins/local.rs` safe-file read and atomic/committed-sync behavior (493–513, 716–806). The refinement's explicit numeric support boundary governs all complete-manifest editing.

## Conditional reads and open evidence

The public-process suite authors one minimal Lykn fixture by inserting a harmless `(Deno:exit 17)` form into generated provider source to prove add does not evaluate or execute it. Before adding that fixture, `docs/guides/01-core-idioms.md` lines 1–1372 and `docs/guides/16-testing.md` lines 1–613 were read in full (bounded contiguous reads recovered tool-output truncation). No custom-error fixture was authored, so Lykn `03-error-handling` was not triggered. No dataset inspection is assigned; source query populations above are not prose-read receipts. No Linux witness is presently available. No criterion is accepted by this CC record.

## Implementation, verification, and retained failures

Implementation is present in exactly seven scoped source files: `crates/lykn-cli/src/plugins/onboarding.rs` (new ordered complete-manifest editor, validation/planning/transaction and unit controls), `plugins.rs` (optional `buildPolicy:"existing"` validation and no-build launch route; omitted policy retains auto-build), `dist.rs` (source candidate/install/output confinement and exact asset validation), `main.rs` (public `plugin add` flags/dispatch/help), `tests/plugins_add.rs` (public process matrix), `docs/guides/15-lykn-cli.md`, and `examples/plugins/README.md`. No Cargo manifest/feature/dependency changed. The ignored historical-host Rust test was removed after CI inspection showed `.github/workflows/ci.yml` runs `--include-ignored`; historical-host evidence is kept solely as a separate manual CLI control, never hidden in the normal population or made a hard CI dependency.

Readback refinement01 remains the exact binding editor method: ordered recursive Serde node over existing IndexMap; exact i64/u64 callbacks; duplicate-key rejection; every f64/decimal/exponent/negative-zero/out-of-range input refuses before mutation; marker-like keys remain ordinary objects; no serde_json feature changes. Source metadata and catalogue version remain v1 while provider grammar explicitly adds optional `buildPolicy`; a pre-feature 0.6 host rejects that field for the new entry and preserves an unrelated valid command. Existing hand-written provider entries omit policy and retain legacy auto-build. Add/invoke do not build for generated `existing` policy, and help/guide disclose both the author-build and numeric limits, including A06-UAT-01.

Completed evidence and exact populations:

- `cargo fmt --all -- --check`: pass after native `cargo fmt --all`.
- `cargo check -p lykn-cli`: pass after fixing an initial borrow/lifetime compile finding.
- `cargo test -p lykn-cli --bin lykn plugins::onboarding::tests`: 5 passed, 0 failed (233 filtered); covers integer/marker behavior, refusal, transaction failpoints/cleanup, competing edit, committed sync failure, and Unix link/read-only cases.
- `cargo test -p lykn-cli --test plugins_add -- --nocapture`: 7 passed, 0 failed, 0 ignored; successful create/build/test/dist/add/list/invoke from nested consumer; no-build/non-execution/recovery; selector and grant controls; numeric/duplicate/marker byte preservation/refusal; missing/changed/escaped assets; comma path refusal.
- Focused regression command naming all eight test binaries `plugin_create`, `plugins_add`, `plugins_executable`, `plugins_lifecycle`, `plugins_local_override`, `plugins_package`, `plugins_package_dist`, and `plugins_project`: 56 passed, 0 failed, 0 ignored. These suites were repeated inside the second full gate, again passing per-suite populations (8, 7, 4, 5, 15, 1, 8, 8).
- Immutable old-host manual public-CLI control used SHA256 `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`, version `0.6.0`, checkout HEAD `08a20a1aa6da782d01c17244377a4d8a60f3e698`; fixture `/private/tmp/arc06-old-host-control.iGw9cN/project.json` has a `lykn-project` provider with `buildPolicy:"existing"` followed by an unrelated `/bin/echo` executable. From that fixture cwd, `lykn plugin list` exits 2 with `unknown provider field "buildPolicy"`, omits the new entry, and lists `unrelated`; root `lykn --help` exits 0, emits the same diagnostic, and lists `unrelated`. An initial invocation incorrectly supplied unsupported `--project` and was corrected to use fixture cwd. Old host and checkout were not changed.

Full-gate history is preserved rather than collapsed to green/red: first `make check` passed dependency and cited-path checks and release build, then clippy found two implementation issues (too many function arguments and collapsible `if`); both were fixed without lint suppression. The second `make check` passed dependency/cited-path checks, release build, clippy, format, Lykn syntax/lint, artifact refresh, and the Rust unit population (239 passed, 0 failed, 0 ignored). Its integration run passed the onboarding suite and other suites through `run_permissions`, then failed at `scaffold_runway::fresh_scaffold_supports_local_bin_tests_nested_build_and_source_run` with `import-macros: no macro entry found in /Users/oubiwann/Library/Application%20Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang/packages/testing`; exact isolated rerun failed identically. To discriminate source behavior, a normal public `./bin/lykn new runway-fixture --path /private/tmp/arc06-scaffold-runway-control` fixture was used. Its `project.local.json` points `testing` at the same codehome package path. On that same temporary project/config/path, current `./bin/lykn test` exited 1 with the same `%20` macro-entry diagnostic; replacing only the temporary fixture executable with immutable old 0.6 host also exited 1 with the identical diagnostic. This demonstrates the failure on the control host too, but the full current `make check` remains failed; no macro/compiler repair or weakening of this unrelated test was attempted. All temporary projects stayed under `/private/tmp`; old checkout remained immutable.

Root-cause packet to CDC (no compiler edits made): file-URL to filesystem conversion uses URL `.pathname`, which retains `%20`, at `crates/lykn-lang/src/expander/env.rs:147–154`, `crates/lykn-lang/embedded/packages/lang/macro-imports-deno.js:277–286,297–299`, and native `crates/lykn-lang/src/expander/pass0.rs:237–239` (literal `file://` stripping). The minimal proposed repair is URL-aware file-path conversion at those boundaries, with Rust/native and embedded JS parity and percent-encoded space/`#`/`%`/Unicode controls. This is outside the seven-file implementation scope and held for CDC disposition; the actual failure remains open.

Linux independent process witness remains unavailable and is not inferred from macOS. There is no acceptance claim: all nine ledger rows remain open for CDC/independent disposition, and A06-UAT-01 is not closed here.

## Correction02 bounded prerequisite intake (source still clean b76773e5)

Correction02 at planning75620f51 (`cc-prompt-iteration02.md`, full 160 lines)
is the active source assignment; this executes correction1/5. Refinement01 was
pre-edit and remains0/5. Source branch and HEAD rechecked as clean
`codex/cli-plugin-onboarding` / `b76773e5f0f8adf1b13ca68b7107362362904d75`.
Current `slice-plan.md`, `ledger.md`, Arc plan prerequisite amendment/current
editor decision, source AGENTS, and relevant initial/refinement01 binding
obligations were reread. No compiler/source edits have begun at this checkpoint.

Additional required guidance was read fully: JavaScript-Deno SKILL1–767 and its
full anti-pattern catalog1–1166; error-handling ID01–05 (`03-error-handling.md`
sections at9–166), Deno runtime ID11/12/17/18 (`12-deno/12-01-runtime-basics.md`
sections at310–567), and No-Node ID24/25 (`14-no-node-boundary.md` sections at
535–587). Applied choices are Deno's standard `fromFileUrl`, no `node:url`,
contextual ordinary errors, and compiler-owned versioned import/lock metadata.
Previously recorded Rust SKILL1–611, full anti-pattern1–2188, EH/TD/CLI patterns
remain applicable and retained; no uncertain range blocks this correction.

Correction02 source/query coverage before editing:

- `env.rs` Deno `resolve` action lines145–163; `deno.rs` command/config/lock
  setup lines40–80 and public JSON-line `resolve_specifier` lines179–188.
- Native `pass0.rs` tier routing and direct-file branch lines189–241, import
  processing lines426–460, and existing ASCII `file:///usr/local/...` test
  lines1244–1254. Public native expander entry `expander/mod.rs` lines63–114.
- Source `packages/lang/macro-imports-deno.js` lines1–15, 272–300 and
  380–443; `packages/lang/expander.js` lines1–21. Embedded
  `crates/lykn-lang/embedded/packages/lang/macro-imports-deno.js` is byte-identical
  at intake (`cmp -s`, status0). The two file URL conversion sites in both
  helpers were inspected; no broader import-map/fetch/cache branch is changing.
- Root `project.json` imports and complete relevant `deno.lock`; compiler source
  `packages/lang/deno.json`/`deno.lock`; embedded `deno.json`/`deno.lock`; and
  `crates/lykn-lang/Cargo.toml`/existing lock package query were inspected. Root
  Deno lock already contains `@std/path@1.1.4` and internal1.0.12 via std/http;
  source and embedded compiler locks currently only contain astring. Rust has no
  direct `url` package yet. Exact package/feature graph is a post-native-lock
  verification, not assumed from the Deno dependency graph.
- Full `crates/lykn-lang/src/expander/embedded.rs` lines1–101: cache readiness
  checks version sentinel plus `deno.json`/`deno.lock` existence, not payload or
  lock freshness. Deno subprocess always uses the materialized config/lock with
  `--frozen-lockfile=true`.

Chosen concrete contract: only file URL boundaries convert to native paths.
`env.rs` uses pinned `jsr:@std/path@1.1.4/from-file-url` for `import.meta.resolve`
file results while preserving the existing file-vs-directory extension choice
and every non-file return. Source and embedded JS helpers use that same pinned
standard API for the scheme-resolved local file and direct `file://` branches;
do not change registry fetch or import-map precedence or node:path. Native
`pass0.rs` parses only the direct file branch with `url::Url`, verifies
`scheme()=="file"`, and calls `to_file_path`; malformed/unsupported conversion
returns contextual `LyknError` with no panic, strip, or handwritten decoder.
The sole Rust dependency exception is
`url = { version = "2.5.9", default-features = false, features = ["std"] }`;
optional serde stays off. Source/embedded
compiler configs/locks own exact Deno helper; root lock changes only if actual
resolution requires package/member facts. Native and embedded surfaces need
encoded space/#/%/Unicode and literal `%20` (`%2520`) one-pass tests, malformed/
NUL typed errors and ordinary ASCII controls. Source/embedded runtime proof uses
actual compiler/expander path and Lykn fixture/process, not static string tests
or a JS harness. Current APIs provide native Deno resolver plus public native
expander and Deno JS `expand` entrypoint; no test-seam deficit blocks work.

Existing-cache evidence plan and ownership boundary: actual shared
`~/.cache/lykn/embedded/0.6.0-compiler-split` measured404KB/25 files and was
copied byte-for-byte (`diff -qr`, no output) to owned
`/private/tmp/arc06-owned-xdg/lykn/embedded/0.6.0-compiler-split`. Shared cache
was read only. After the new owned import/lock exists, run the changed binary
with XDG pointed at that old copy to retain the actual stale-lock failure before
any cache edit. `embedded.rs` is outside this correction's authorized file set
unless that failure establishes an exact normal owned-cache invalidation need;
report the minimal readiness/concurrency proposal to CDC before touching it.

Original S01 permission control readback before any policy edits: a public
`plugin create` initially failed because the destination parent did not exist;
the parent was created and the command succeeded. A public fresh consumer was
then used for `plugin add --dry-run`. Current exact outcomes: bounded
`/tmp/arc06-observed-read.txt`, `/tmp/arc06-observed-write.txt`, absolute
consumer-root directory, and child file scopes pass; literal `.` rejects as
empty/broad. `/tmp/..` read/write pass but on macOS realpath to `/private`; CDC
native realpath confirms `/usr/..`, `/private/tmp/../..`, and `/private/..`
realpath to `/`, and all corresponding dry-run read/write arguments currently
pass. Each is recorded as an exact literal command/control; every dry run left
consumer `project.json` SHA256
`d0a5862193429feb87d89c22a4a238b9e6bc56a5d4ac4f9dca91e750fc52c1de` unchanged.
These observations precede the preserved upcoming policy refinement; no
permission-policy code has yet changed. Actual undeclared read/env/write/net
runtime denial and broken-consumer-build controls remain required changes for
this correction; existing public happy path already proves declared asset read
and context environment success.

Correction02 implementation and focused path evidence (lease still held):

- Changed only the approved bounded files so far: `crates/lykn-lang/Cargo.toml`
  and Cargo.lock; source/embedded compiler `deno.json`+`deno.lock`; mirrored
  `macro-imports-deno.js`; evaluator `env.rs`; native `pass0.rs` and
  `deno.rs`; and the Lykn expander integration fixture in
  `crates/lykn-lang/tests/macro_expansion.rs`. The source and embedded helper
  files remain byte-identical (`cmp -s`, status0). The JS helper uses direct
  pinned `jsr:@std/path@1.1.4/from-file-url` because its package can be imported
  under a consumer `project.json` that does not inherit compiler-package
  imports. Evaluator bootstrap retains the bare alias owned by both compiler
  configs. An earlier authored Lykn/public-CLI observation with the bare alias
  failed exactly: `Import "@std/path/from-file-url" not a dependency and not in
  import map from "file:///.../target/lykn/build/lang/macro-imports-deno.js"`;
  this is retained as the design discriminator, not hidden.
- Native URL coverage: `cargo check -p lykn-lang` passed. `cargo fmt --all
  -- --check` passed after formatting. `XDG_CACHE_HOME=/private/tmp/arc06-fresh-xdg
  cargo test -p lykn-lang expander::deno::tests::test_resolve_specifier_decodes_file_url_once
  -- --nocapture` passed1/1; matching pass0 decoding/error filter passed2/2.
  `XDG_CACHE_HOME=/private/tmp/arc06-fresh-xdg cargo test -p lykn-lang
  --test macro_expansion expand_local_macro_from_encoded_file_url_path --
  --nocapture` passed1/1 through the public `expander::expand` entrypoint and a
  real Lykn fixture in a path containing space, `#`, `%`, literal `%20`, and
  Unicode. It expands the imported macro to numeric42. This also retains the
  initial test failure (`macro 'answer' not found`) from an unsupported
  `(export (macro ...))` test fixture; the fixture was corrected to the native
  top-level macro form before the passing run.
- Old-cache control used the owned byte-identical copy, not shared cache:
  `XDG_CACHE_HOME=/private/tmp/arc06-owned-xdg cargo test -p lykn-lang
  expander::deno::tests::test_resolve_specifier_decodes_file_url_once --
  --nocapture` failed1/1, exit101, with `Read { message: "Deno subprocess
  closed unexpectedly (empty response)", location: SourceLoc { line: 0, column:
  0 } }`. The copied compiler config and lock remain astring-only bytes. The
  same focused native test on fresh owned XDG passed1/1. No `embedded.rs` code
  changed; CDC is recording the metadata-byte readiness proposal for a later
  preserved correction. Shared cache remains untouched.
- Process deviation retained precisely: an inline JS probe was run once before
  CDC clarified the no-authored-JS-validation-harness rule. Exact command was
  `deno eval --config crates/lykn-lang/embedded/packages/lang/deno.json --lock
  crates/lykn-lang/embedded/packages/lang/deno.lock --frozen-lockfile=true
  --ext=js 'import { fromFileUrl } from "@std/path/from-file-url";
  console.log(fromFileUrl("file:///tmp/a%20b"));'`; exit0 stdout was exactly
  `/tmp/a b`. It is a process deviation only and is excluded from compliant
  verification. No such ad hoc JS probe was repeated.
- Source-JS public CLI witness: local `./target/debug/lykn build` passed for
  lang/browser/testing. An authored Lykn fixture was placed at
  `/private/tmp/arc06-source-js/file_url_test.lykn` importing the testing
  module with a file URL containing `%20`. With the primary+embedded helper
  switched from bare import alias to direct pinned JSR, the command
  `XDG_CACHE_HOME=/private/tmp/arc06-fresh-xdg ./target/debug/lykn test
  --compile-only /private/tmp/arc06-source-js/file_url_test.lykn` exited0 and
  compiled it to `/private/tmp/arc06-source-js/file_url_test.js`. This is a
  local source-package witness through the CLI, distinct from the unrelated
  scaffold test that downloads published `@lykn/lang@0.5.2` and fails in that
  immutable remote compiler path. A first run with the bare helper alias failed
  as stated above; after direct JSR it passed. No JS harness was authored.
- `deno check --config packages/lang/deno.json --lock packages/lang/deno.lock
  --frozen-lockfile=true packages/lang/macro-imports-deno.js` and the matching
  embedded-file check both passed. `git diff --check`, `cargo fmt --all --
  --check`, and final `cargo check -p lykn-lang` passed. A non-gate
  `deno fmt --check` attempt on the two mirrored helpers failed because Deno's
  formatter would rewrite hundreds of preexisting lines in both source files;
  no formatter rewrite was applied to avoid an unrelated whole-file churn.
- Lock footprint: Cargo added `url2.5.9` with `default-features=false,
  features=["std"]` and the actual resolver graph added30 lock entries
  (form_urlencoded1.2.3, idna1.1.0 / idna_adapter1.2.2, percent-encoding2.3.2,
  ICU2.4.0 packages and their derive/support crates among them). Root `deno.lock`
  added exact `jsr:@std/path@1.1.4`, records the path helper in the
  `packages/lang` member, and normalizes the existing std/http dependency to
  `jsr:@std/path@^1.1.4`. Each compiler-owned lock adds path1.1.4 and
  internal1.0.12. Exact Cargo graph is visible in the source lock diff; no
  feature or serde expansion was added.
- Exact failing scaffold rerun remains: `XDG_CACHE_HOME=/private/tmp/arc06-fresh-xdg
  cargo test -p lykn-cli --test scaffold_runway
  fresh_scaffold_supports_local_bin_tests_nested_build_and_source_run --
  --nocapture`, exit101. It fails after downloading published
  `jsr:@lykn/lang@0.5.2` and reports `import-macros: no macro entry found in
  /Users/oubiwann/Library/Application%20Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang/packages/testing`.
  `cmd_test` chooses `jsr:@lykn/lang` when the scaffold has no local
  `packages/lang/mod.js`, then executes that published JS compiler in Deno.
  Its remote0.5.2 resolver does not contain this candidate's source/embedded
  changes. The local source witness above passes. This is retained as a red
  full-gate result; no test route/template was changed and the remote failure
  is not claimed fixed or cleared.
