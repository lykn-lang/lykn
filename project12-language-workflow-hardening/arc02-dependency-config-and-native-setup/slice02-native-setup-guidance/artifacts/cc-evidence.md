# S02 CC01 intake and author evidence

## Phase 1 — pre-edit intake

Read at planning 707a7c317f7b423edfe4bfc9912dc4fd0435f748. Source
538b90af405aacf077c5442bc3ebb92ad1c7fb8c and Book
37cf4340380adfa5a78416467f90a446bdf2b6c8 were each checked with
rev-parse HEAD, status --short --branch and diff --cached --name-only.
Branches codex/p12-a02-source and codex/p12-a02-book were clean, with
empty staged output. No source or Book edits, builds, tests, Git mutations or
renderer calls occurred in this intake. Only this planning evidence file is
owned. Other planning paths and the shared index remain with their owners.

### Reading coverage

The following describes the material actually read, in the packet's order.
Line ranges are inclusive. Targeted source queries are described separately
from complete-file readings.

1. Read cc-prompt.md, slice-plan.md, slice ledger, parent arc-plan and ledger
   including S02 preparation, S01 independent verification, closing report,
   retrospective and baseline residual dispositions. Read project-plan Active
   Arc02 authority, Mandate, paired Book and verification/integration/exit
   sections and project ledger P12-02/05/07/08/09 and definitions. The S01
   receipt is 9cb0414a, 10/10. Later scoped readiness is evidence at its own
   pins and does not establish full acceptance of the new composition.
2. Read both AGENTS.md files and source skills/lykn/SKILL.md in contiguous
   ranges 1–911 and docs/philosophy.md in full. Source-only authoring and
   native API conventions govern examples. Authored helper and orchestration
   logic must be Lykn. No Python execution, Node/npm executable, Elixir,
   generated JS/map edits, automatic snapshots or bypassed checks.
3. Read backlog full-stack-2026-12-16 README and provenance/receipts, linked
   DX07 failed and passing native logs and add log, and assessment's
   dependency/native finding, design and evidence/platform limits. Read
   Mycelium committed inputs at 10ea1cafb17dd5a05ac30aaee3552d9f021d77b4:
   spike README, app README and project.json, package deno.json and mod.lykn,
   and add/check/lint/smoke/verify/missing-control logs. The historical
   symlink and broad target grant do not establish today's recipe.
4. Read installed entrypoints for collaboration-framework, project-management,
   engineering-methods, work-verification, agent-coordination, testing,
   code-review, methodology-stewardship, javascript-deno-guidelines and
   rust-guidelines. Read project-management README, guides 01, 04, 05 fully,
   guide 02 canonical/verification/retrospective/iteration preservation sections
   and guide 03 authority/iteration workflow. Read engineering guide 01
   roles/shared invariants and Autonomous Mode through line 555, guide 07
   lines 1–532, verification guides 01–05, testing 03 and stewardship 01.
   Read JS no-Node guide IDs 05–07/24–28 and summaries, Deno runtime guide
   permission, subprocess, env, config/import and Node compatibility sections
   and Deno testing 667–701. Read Rust CLI configuration 1–125, 225–275,
   372–430 and FFI guide 1–100, 909–925, 967–981, 1085–1125,
   1677–1695, with CLI error/testing guide sections. These guide choices
   inform source interpretation, with no authority to add Rust or dependencies.
5. Read source crates/lykn-cli/src/main.rs RunArgs/RunRuntime/deno_args,
   718–850 and 1140–1225; config.rs 514–737; add.rs 1–230;
   doctest.rs 18–87, 472–585, 655–824 and remaining runner context.
   Queried caller/output names find_config, dev_config, cmd_run, cmd_add,
   deno_args, doc_test_config_path, out_dir and expected_output. Read source
   project.json/Cargo metadata, Makefile build/fresh/check/docs/cited/package
   targets and relevant prerequisites, Book Makefile and book.toml in full.
   The docs command's selected config parent controls generated staging.
6. Read preserved native-preflight package and native package metadata,
   loader index.js 1–513, promise.js and declarations including common
   DatabaseOpts and connect declarations. Queried all process.env reads in
   the loader and inspected actual native file type and size. Read preflight
   project config and lock metadata. Consulted primary Deno security, FFI,
   Node compatibility and permissions documentation at the four URLs in
   the prompt. The actual loader has three environment reads, a measured
   Darwin ARM64 branch and fallback errors. No lifecycle command was run.
7. Read source guides/14-no-node-boundary.md 1–418, guide 15 run/add,
   test/lint, production and summary sections (238–340, 922–1004,
   1105–1167, 1185–1222), guide 10 owner/import/lock sections
   367–415 and 487–527. Read the full Book lessons
   src/part6/chapter28/1-why-deno.md, src/part6/chapter30/4-lykn-cli.md
   1–643 in contiguous ranges and src/part8/chapter37/8-production.md.
   The CLI lesson contains substantial plugin teaching to preserve.

### Source-grounded contract

- In main.rs RunRuntime::deno_args (around 103 onward), explicitly requested
  permission scopes and runtime flags are forwarded before FILE; the command
  tail after FILE goes to the program. cmd_run (760–846) uses dev_config,
  builds a workspace source or compiles a standalone source, and invokes Deno.
  No implicit FFI grant is supplied. Do not put runtime flags after FILE.
- main.rs 718–739 walks upward for project.json then deno.json. config.rs
  630–737 writes target/lykn/project.effective.json only for a nonempty
  project.local.json imports overlay, with local imports winning, relative
  import values rebased and workspace removed. No overlay uses raw project.json;
  malformed/unwritable overlay can fall back. The generated config is deeper
  than the project. Deno's local node_modules and lock can consequently be
  rooted there, separately from the raw root. Inspect actual files and locks
  before choosing permissions. Dist/publish deliberately use raw config.
- main.rs 1140–1198 and add.rs distinguish the raw owner from the effective
  config. add locates project.json from cwd, resolves a version if needed,
  upserts the import pair, then caches the pinned specifier. A cache failure
  can leave the import written and reports failure. The kind detection is
  best effort. An explicit 0.8.4 pin and owning nodeModulesDir:auto are
  needed for the demonstrated local native layout. A manual parent conflict
  must remain unchanged in the actual add proof. No symlink is required.
- @tursodatabase/database 0.8.4 package.json exports its promise API and
  declares platform packages as optional dependencies. The installed
  database-darwin-arm64 0.8.4 metadata names turso.darwin-arm64.node
  for darwin/arm64. file reports a Mach-O 64-bit ARM64 dynamically linked
  shared library, 16,719,728 bytes. The loader index.js tries platform
  bindings and retains causes when reporting its generic optional-dependency
  failure. Its environment reads are exactly NAPI_RS_NATIVE_LIBRARY_PATH,
  NAPI_RS_ENFORCE_VERSION_CHECK and NAPI_RS_FORCE_WASI in this version.
  The literal version-check string 0.8.0-pre.11 alone does not prove a
  package mismatch. Do not recommend forced WASI, disabling version checks,
  lifecycle scripts or the generic npm-install suggestion.
- The raw selected file is
  node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node.
  For the effective config the observed runtime path must be inspected under
  target/lykn/ followed by that suffix. Grant read only the actual loader
  module root and FFI only the selected native file, plus the three observed
  env names. Explicit deny-net, deny-run, deny-write and no-prompt keep the
  Deno boundary visible. An exact raw-file grant cannot authorize a different
  target file. Other platforms need their actual package/file inspection.
- Published dist/promise.d.ts exposes connect(path, opts); common
  dist/types.d.ts declares readonly and fileMustExist. The complete committed
  Mycelium program is the basis for a useful local example with a parameterized
  fixed-row upsert, exact row assertions and finally-close. A fresh verifier
  opens readonly/fileMustExist and performs no schema or seed operations.
  Test absent DB and sidecars as well as frozen fresh-process success. Native
  code runs with OS process privileges after admission. Deno read/write grants
  do not sandbox its subsequent native syscalls. Demonstrate the write with
  deny-write explicitly and retain local WAL/sidecars.
- Missing alias fails at import resolution before the loader. A nonexistent
  selected override yields MODULE_NOT_FOUND, missing env grant names the
  denied variable, and a present selected file without FFI grant yields a
  permission cause. Preserve each actual diagnostic and exit. The loader's
  headline alone cannot distinguish these. No auto-grant, global native
  dependency, new command or runtime fix is justified by the observed gap.
- doctest.rs 472–585 emits compile-string assertions for bare lykn/lisp
  fences. A following expected-output block can cause eval, so avoid one
  for the native program. Keep the complete program in the ordinary compile
  population without skips or fragments. Actual scoped lykn run execution
  is a separate mandatory proof. doctest.rs 707–725 and 809–824 select
  config-parent target/lykn/test/doctest, regardless of an accepted out-dir
  spelling. Preserve a copy after success to a new evidence directory.
  Source check includes docs and citation checks must identify the committed
  candidate. Book's normal renderer and tool tests remain separate gates.

### Decision and handoff

The bounded edits are source guides 14 and 15 and the three mapped Book
lessons. Guide 14 needs to distinguish authored ESM/no Node executable from
managed npm native compatibility; guide 15 and the CLI lesson need the full
executable local recipe. Why-Deno and production should link it and state the
trust and deployment limits. Preserve unrelated plugin instruction. A symlink,
broad ancestor FFI grant, hypothetical doctor/install command, hidden program,
or a compile-only claim of native execution would fail the contract.

Phase 2 is unstarted and withheld pending CDC review and committed checkpoint.
Initial Book render command proposed for CDC's independent absence check before
execution is `make build-mdbook PUBLISH_CONTENT=target/p12-a02/s02/cc01/book01 > target/p12-a02/s02/cc01/render01.log 2>&1`.
Both destinations must be absent. Each rerun uses a fresh literal path and log.
No missing intake input was found. Warm macOS ARM64 observations cannot establish
cold installation, other platforms, hosted service behavior or production
portability. All ten acceptance rows remain open.

## CDC pre-edit checkpoint — 2026-12-17

Coordinating CDC independently read the complete intake/readback above and
compared it with the issued manifest, source run/config/docs dispatch, actual
loader/API/package metadata, complete mapped Book context and tested readiness.
The readback correctly separates raw add from nonempty-overlay runtime config,
actual selected native-file/read/env grants, library readonly/fileMustExist from
native OS trust, diagnostic causes from generic loader headlines, and compile
fences from real scoped native execution. All10 row obligations, unique concrete
outputs, complete-program teaching, guidance-only scope and actual delivery
remain intact. No consequential missing reading or design decision was found.
Receipts remain author attestation, not independent comprehension/runtime proof.

CDC directly queried both actual HEADs and full porcelain status after the
author's stable stop: source538b90af405aacf077c5442bc3ebb92ad1c7fb8c and
Book37cf4340380adfa5a78416467f90a446bdf2b6c8, both clean, indexes empty.
No dependent source/Book edit/build/test/Git operation occurred in CC phase1.
This checkpoint is committed before explicit internal phase2 release. All10
technical/Book/remote/closure rows stay open until their actual proof.

CDC also independently observed proposed initial book01/render01.log absent.
This early observation is not a substitute for the exact fresh-path check
immediately before the later renderer call: CC must propose that concrete
command at render readiness and wait internally for renewed CDC absence check.
Permission to perform ordinary implementation will be conveyed after this
checkpoint commit; no further Operator confirmation is required.

## Phase 2 — author evidence

CDC committed pre-edit checkpoint 47462804e0f2d0de3d58dba8f80257c4a22fa5fb
before releasing implementation. The subsequent canonical cc-prompt-iteration01.md
at 1669dd86 records the scaffold clarification. I read it and
command_host/native/new.rs:301–350 before dependent controls. The actual
source-checkout scaffold wrote testing/testing-slash imports in its local
overlay. Exact owned bytes are retained in scaffold-overlay.json and
overlay-scaffold-local.json, and the original raw scaffold config in
scaffold-project.json. Only the owned disposable raw fixture overlay was
removed. Its effective config was absent during raw runs. The manual parent
config in cc01/project.json remained unchanged. One numbered setup follow-up,
zero semantic candidate repairs. The original issued prompt remains intact.

### Native runtime observations

All paths below are under SOURCE target/p12-a02/s02/cc01. Runtime is macOS
ARM64, Deno 2.9.6, with the retained warm
/Users/oubiwann/lab/lykn/mycelium/workbench/turso-smoke-cache DENO_DIR.
PATH was the source bin, retained Deno runtime, ~/.cargo/bin and system
directories, excluding Node/npm executables. Native selected file was
inspected with file and ls and is a 16,719,728-byte Mach-O ARM64 shared
library. The loader and package metadata are preserved in each fixture's
node_modules/.deno tree. Logs contain stdout and stderr.

- scaffold01/02/03.log exited 0. The first exploratory native-setup scaffold
  was inspected and left intact. native-raw and native-overlay were then
  scaffolded separately. The raw owning config received nodeModulesDir:auto;
  add01.log records actual lykn add npm:@tursodatabase/database@0.8.4 exit 0.
  Both exact import keys are present in native-raw/project.json. No symlink
  was created manually. Native raw deno.lock and node_modules are retained.
- raw-no-ffi.log exited 1 with the selected file's NotCapable ffi cause.
  raw-smoke.log exited 0 with exact row and read-only reopen, and raw-frozen.log
  exited 0 in a fresh process. Both ran with explicit deny-net/run/write.
  The library created native-raw/target/native01.db and its WAL despite
  deny-write, demonstrating the native trust boundary. raw-absent.log exited
  1 for the absent database. ls confirmed no missing01.db or sidecars.
- overlay-add.log exited 0. The nonempty native-overlay/project.local.json
  overrides the self-import. overlay-wrong-ffi.log exited 1 with NotCapable
  for the actual target/lykn/node_modules file. The generated
  target/lykn/project.effective.json rebases the self-import and omits
  workspace. Both raw and effective locks and native layouts are retained.
  overlay-smoke.log and overlay-frozen.log exited 0 with exact target-file
  FFI permission and target/lykn/node_modules read scope.
- missing-map.log exited 1 at import resolution before loading the package.
  raw-no-env.log exited 1 naming NAPI_RS_NATIVE_LIBRARY_PATH.
  raw-missing-native.log and raw-missing-native02.log exited 1 on read
  permission during Deno's lookup of a path outside the allowed module root.
  raw-missing-native03.log exited 1 with MODULE_NOT_FOUND for the absent
  override inside the permitted module root. These earlier attempts remain
  intact. Only the native-library-path override was set for these controls.
  Ordinary runs set none of the three loader variables.

The complete program in the guide and Book was compared byte-for-byte with
the source fixture's packages/native-example/mod.lykn within the bare fence
using diff. Smoke creates the table, performs parameterized upsert, checks
the exact row, closes in finally and opens readonly/fileMustExist. Verify
performs no schema or seed operation. The compiler warns about the nested
assert-person binding. Actual runtime assertions execute and pass. No production
portability or cold-cache claim follows from these runs.

### Source and Book gates

fresh.log passed make fresh-artifacts. check.log failed at the citation gate
on the tutorial-only inline path. I rephrased the path into its file and
directory components, retaining full executable paths in the shell examples.
check02.log passed citations, Clippy and formatting but hit OS error 1 in the
macro cache. Source pass0.rs:22–30 and embedded.rs:17–27 use XDG_CACHE_HOME
for Lykn cache. I copied the existing Lykn and standard Deno caches into the
owned cc01 home and used XDG_CACHE_HOME and DENO_DIR explicitly. The direct
check-probe01.log succeeded. check03.log then failed the actual Rust loopback
test because the sandbox denied 127.0.0.1 binding. A narrowly escalated
unchanged make check with the same owned caches passed in check04.log.
Rust CLI 267/267, Deno suite 1765 passed with 98 steps, docs 487 passed and
15 skipped by existing policy. No new exclusion was added. The successful
check includes the changed source guide's compile fence.

Source commit 523c74e02bd8b51cbd23c776d37d605bb25f4a11 contains the two
named guides. cited.log passed make check-cited-paths at that commit.
Book tools01.log passed make test-build, 15/15. fences01.log passed all
three changed lessons with 6 compile blocks, 0 skipped. Why-Deno and production
have no Lisp blocks. After success the actual config-parent generated
target/lykn/test/doctest was copied to Book cc01/fences01. The bare native
fence compiles only, while the separate native controls execute the program.

CDC independently checked each proposed renderer destination absent immediately
before execution. render01.log failed because sandbox DNS blocked download
of the existing Creative Commons badge; partial book01 remains intact.
The narrowly network-escalated normal make build-mdbook with book02 passed
in render02.log. HTML and Lykn.epub were generated. The renderer reported
the existing mdbook-mermaid 0.5.0/0.5.4 version warning. Inspected all three
rendered HTML passages and their navigation links, the corresponding EPUB
entries and nav/toc presence. unzip -t passed. No renderer configuration or
asset was changed.

### Native command record

The following command lines use the source bin/lykn executable, which was also
first on PATH. The common environment was PATH consisting of source bin,
 /private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime,
 /Users/oubiwann/.cargo/bin, /usr/bin, /bin, /usr/sbin and /sbin, and
DENO_DIR as recorded above. Each redirection is relative to the indicated
fixture. Output is retained in the named log. No loader variables were set
except the explicit override in the missing-native controls.

In native-raw, the add exited 0.

```sh
lykn add npm:@tursodatabase/database@0.8.4 > ../add01.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI packages/native-example/mod.lykn -- smoke target/native01.db > ../raw-no-ffi.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- smoke target/native01.db > ../raw-smoke.log 2>&1
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- verify target/native01.db > ../raw-frozen.log 2>&1
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- verify target/missing01.db > ../raw-absent.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- verify target/native01.db > ../raw-no-env.log 2>&1
```

The first missing-native attempt set NAPI_RS_NATIVE_LIBRARY_PATH to the
absolute native-raw/missing-native.node path and used the raw-smoke grants,
with verify target/native01.db and raw-missing-native.log. The second added
./missing-native.node to the read list and wrote raw-missing-native02.log.
Both exited 1 on read probing. The successful diagnostic distinction used the
following override inside the allowed module root, exit 1.

```sh
NAPI_RS_NATIVE_LIBRARY_PATH=/private/tmp/lykn-p12-a02-source/target/p12-a02/s02/cc01/native-raw/node_modules/missing-native.node lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- verify target/native01.db > ../raw-missing-native03.log 2>&1
```

In native-overlay, add exited 0 and the three runtime observations exited
1, 0 and 0 respectively.

```sh
lykn add npm:@tursodatabase/database@0.8.4 > ../overlay-add.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./target/lykn/node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- smoke target/overlay01.db > ../overlay-wrong-ffi.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./target/lykn/node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./target/lykn/node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- smoke target/overlay01.db > ../overlay-smoke.log 2>&1
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./target/lykn/node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./target/lykn/node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- verify target/overlay01.db > ../overlay-frozen.log 2>&1
```

In missing-map the following exited 1.

```sh
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write packages/native-example/mod.lykn -- verify target/missing-map.db > ../missing-map.log 2>&1
```

### Gate commands and preservation

All source commands ran from /private/tmp/lykn-p12-a02-source with the source
bin and Deno 2.9.6 first on PATH. fresh.log and the first two check attempts
used the default cache locations. check03, check04, the Book fence run and
cited.log used XDG_CACHE_HOME at the owned cc01/xdg-cache and DENO_DIR at
cc01/deno-cache. check04 alone required loopback access outside the sandbox.

```sh
make fresh-artifacts > target/p12-a02/s02/cc01/fresh.log 2>&1
make check > target/p12-a02/s02/cc01/check.log 2>&1
make check > target/p12-a02/s02/cc01/check02.log 2>&1
make check > target/p12-a02/s02/cc01/check03.log 2>&1
make check > target/p12-a02/s02/cc01/check04.log 2>&1
make check-cited-paths > target/p12-a02/s02/cc01/cited.log 2>&1
bin/lykn test --docs /private/tmp/lykn-p12-a02-book/src/part6/chapter28/1-why-deno.md --docs /private/tmp/lykn-p12-a02-book/src/part6/chapter30/4-lykn-cli.md --docs /private/tmp/lykn-p12-a02-book/src/part8/chapter37/8-production.md --fence lisp > /private/tmp/lykn-p12-a02-book/target/p12-a02/s02/cc01/fences01.log 2>&1
cp -R target/lykn/test/doctest /private/tmp/lykn-p12-a02-book/target/p12-a02/s02/cc01/fences01
```

The copy followed the successful fence run and an absence check. The actual
generated directory was selected by the source config parent. No output
directory override was assumed. Book commands ran from
/private/tmp/lykn-p12-a02-book with the retained book tools and Deno on PATH.

```sh
make test-build BOOK_TOOL_TARGET_DIR=target/p12-a02/s02/cc01/book-tools01 > target/p12-a02/s02/cc01/tools01.log 2>&1
make build-mdbook PUBLISH_CONTENT=target/p12-a02/s02/cc01/book01 > target/p12-a02/s02/cc01/render01.log 2>&1
make build-mdbook PUBLISH_CONTENT=target/p12-a02/s02/cc01/book02 > target/p12-a02/s02/cc01/render02.log 2>&1
```

CDC checked each renderer destination and log absent at execution. The first
failed on sandbox DNS; the second used narrowly escalated network access and
passed. Both outputs remain. Book's first local commit attempt could not
create the external shared Git index lock under the sandbox. A narrowly
escalated explicit-path add/commit succeeded. Source and Book full porcelain
status and cached diff were empty at the final readback. Both commit messages
have the required contiguous coauthor trailers. No push or planning Git
operation was performed by CC.

## Author yield

Source 523c74e02bd8b51cbd23c776d37d605bb25f4a11 and Book
2c51ecf7893daf45ea7085174c35ac10f75d9e75 are clean. All ten row dispositions
are in closing-report.md. Source and Book commands, builds and index operations
are stopped for CDC review. One numbered setup clarification, zero semantic
candidate refinements. No remote, publication or planning acceptance claimed.

## Follow-up 02 — focused pre-edit intake

Read cc-prompt-iteration02.md in full, current slice-plan, ledger and
cdc-verification, original cc-prompt and iteration01, and the complete
cc-evidence above. Read source guide14 in full, including all headings,
quick-reference and replacement tables. Read cc01 parent and raw/overlay
project configs, local overlay and generated effective config. Read the
original add, smoke, frozen, absent, missing-map, missing-env, three
missing-native and both FFI-denial logs. Read main.rs:718–740, 828–846,
1140–1198, add.rs:140–182, config.rs:630–737 and
dependency_add.rs:1–128, 192–231. Read Deno 2.9.6 help info and version,
and the official config discovery and Node compatibility documentation
https://docs.deno.com/runtime/fundamentals/configuration/ and
https://docs.deno.com/runtime/fundamentals/node/ . The original governing
skills and instructions were loaded in phase1. No additional affected Book
prose or code is required by this correction.

Guide14 ID05 heading still implies deno.json alone, while its body names
the Lykn owner and member. ID07 and ID28 bodies point to lykn add, while
ID28 heading says edit directly and Quick Reference rows 05/06/07/28
retain stale requirements. ID26 and the replacement table already
qualify local native layout, but must remain consistent with the corrected
quick reference. Keep authored ESM and no npm/Node executable rule.
Correct only affected headings and table entries, preserving other examples.

The original cc01/project.json is a Lykn configuration with manual mode.
There is no cc01/deno.json or deno.lock. Deno help info identifies
--config as explicit and deno.json as auto-detected. Deno's config docs
describe searching the current directory and parents for deno.json/jsonc.
Thus the original raw/overlay native runs stand at their actual setup,
but the parent project.json does not establish a Deno ambient conflict.
Do not reinterpret those results as the required ambient comparison.

The S01 test fixed_turso_uses_owner_auto_under_parent_manual creates a
real parent deno.json and lock sentinel, asserts owner auto, pins and
unchanged parent. Its explicit add alone does not exercise ambient info.
The new proof needs a fresh parent deno.json manual, fresh owner
project.json auto and no nearer deno.json or node_modules. Inspect the
scaffold's generated local overlay and preserve owned bytes before
establishing raw absence. Run ambient deno info on the real pinned npm
specifier with no --config from that owner and capture its actual cause
and parent config/lock state. Do not count DNS, parse or sandbox failure.
Then run the candidate add in the same owner. main.rs:1140–1198 selects
nearest project.json and upserts before cache preparation. add.rs:154–171
uses deno info --config that exact owner and its parent as cwd. Preserve
the ambient parent's bytes/lock state and inspect actual owner pins, lock
and native file. No symlink, forced Deno mode or implicit grant is needed.

For runtime main.rs:828–846 passes explicit config and runtime arguments.
config.rs:647–718 generates an effective config for a nonempty local
imports overlay, rebasing relative imports and removing workspace. The
corrected proof must execute the unchanged complete Book program from the
same owner after add, capture actual selected-file FFI denial, scoped
smoke, fresh frozen readonly verify and absent-DB no-create. A separate
nonempty overlay must select the inspected target/lykn native file, with
wrong raw-file denial and correct scoped/frozen success. Keep all cc01
outputs unchanged. Existing missing-map/env/binary logs retain their
original scope. No Rust, program, Book or policy change is justified.

Source HEAD 523c74e02bd8b51cbd23c776d37d605bb25f4a11 on
codex/p12-a02-source and Book HEAD 2c51ecf7893daf45ea7085174c35ac10f75d9e75
on codex/p12-a02-book were checked with full porcelain branch status and
cached diff. Both clean, both indexes empty. New cc02 source/Book homes
were absent. No source/Book edits, builds, tests or Git/index mutations in
this focused intake. Deno help and documentation were read only.
Follow-up02 is the first substantive review correction after setup01.
No missing intake input. Await the committed CDC checkpoint and release.

### CDC follow-up02 pre-edit checkpoint — 2026-12-17

CDC independently read the complete focused intake and compared both concrete
findings, current source/test/Deno discovery and unchanged Book/program scope.
The readback correctly rejects the old parent-project inference, requires a
genuine manual parent deno.json and actual ambient preparation cause before
candidate add, preserves parent bytes and proves runtime on that resulting
auto owner. It also identifies every contradictory heading/reference row.
No missing consequential input or contract change was found.

CDC directly checked full porcelain and HEAD in both task homes after CC's
stable stop: source523c74e02bd8b51cbd23c776d37d605bb25f4a11 and
Book2c51ecf7893daf45ea7085174c35ac10f75d9e75, both clean/indexes empty.
This focused checkpoint is committed before internal follow-up02 edit/control
release. Original initial candidate/report and cc01 facts remain preserved.
No acceptance or retroactive conflict proof is supplied by the readback.

## Follow-up 02 — corrected candidate

CDC committed checkpoint 9d6e91ce142c35083bb7a9b0c81de778e4f826dd before
release. Source changes only guide14 headings and quick-reference entries.
The original 523c74e0/2c51ecf7 pair remains preserved. Its cc01 parent was
project.json, which Deno does not discover as ambient config. The native
runs were valid for that setup and did not prove the claimed conflict.
This is follow-up02, the first substantive candidate correction after
setup clarification01.

### Genuine ambient conflict and coupled native proof

New source target/p12-a02/s02/cc02 contains all outputs. The native Deno
cache is an owned copy of the retained warm Turso cache. The owned xdg-cache
and deno-cache were copied from cc01 for the affected documentation checks.
Deno 2.9.6 on macOS ARM64, source bin first on PATH, no Node/npm executable.
The parent deno.json contains {"nodeModulesDir":"manual"} and has SHA256
2e5a477a3f4f1088caccabfa7140a8102025a97efeffe2b895f7e7dc307ad71f.
No parent deno.lock existed after ambient info, add or runtime. Parent config
compared byte-identical to parent-after-ambient.json. No nearer deno.json,
node_modules or local overlay existed in native-raw before the ambient
control. Scaffold overlay and original config bytes are retained; only the
owned scaffold overlay was removed. The owner set nodeModulesDir:auto.

From native-raw, ambient-info.log exited 1 with the explicit manual-mode
npm entrypoint error. This was genuine Deno discovery without --config.
add.log then exited 0 from that same owner, with exact bare/slash pins,
owner deno.lock and native node_modules. The actual native file was Mach-O
ARM64, 16,719,728 bytes. The raw lock SHA256 is
3d5756415c891ec3123eeaa8ec63fae5232b08cac658a9f920b02667dfdb941d.
No symlink, forced mode, lifecycle flag or implicit grant was added.

raw-no-ffi.log exited 1 with NotCapable for the selected file. raw-smoke.log
and raw-frozen.log exited 0 with the exact row and read-only reopen. The
complete actual Book program was extracted verbatim into the owned fixture.
raw-absent.log exited 1 and no missing01.db or sidecar exists. The native
database and WAL remain despite Deno deny-write. overlay-add.log exited 0
for a separate owner under the same ambient parent. The preserved scaffold
overlay was replaced with a nonempty self-import. The generated effective
config rebases it and removes workspace. overlay-wrong-ffi.log exited 1
with the selected target/lykn native file's NotCapable cause. overlay-smoke.log
and overlay-frozen.log exited 0 with the exact target file grant. Raw and
effective locks are separately retained and had the same SHA256 above.
The overlay database and WAL remain. Existing missing-map/env/binary
observations remain scoped to cc01.

### Follow-up command record

Commands use the same source bin, Deno 2.9.6 and system PATH as above.
XDG_CACHE_HOME is SOURCE target/p12-a02/s02/cc02/xdg-cache. DENO_DIR is
cc02/native-deno-cache for native commands and cc02/deno-cache for gates.
The following native commands ran from native-raw with combined output
relative to that directory.

```sh
deno info npm:@tursodatabase/database@0.8.4 > ../ambient-info.log 2>&1
lykn add npm:@tursodatabase/database@0.8.4 > ../add.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI packages/native-example/mod.lykn -- smoke target/native01.db > ../raw-no-ffi.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- smoke target/native01.db > ../raw-smoke.log 2>&1
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- verify target/native01.db > ../raw-frozen.log 2>&1
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- verify target/missing01.db > ../raw-absent.log 2>&1
```

Ambient info, no-FFI and absent exit 1. Add, smoke and frozen exit 0.
For native-overlay the actual commands follow.

```sh
lykn add npm:@tursodatabase/database@0.8.4 > ../overlay-add.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./target/lykn/node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- smoke target/overlay01.db > ../overlay-wrong-ffi.log 2>&1
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write --allow-read=./target/lykn/node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./target/lykn/node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- smoke target/overlay01.db > ../overlay-smoke.log 2>&1
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write --allow-read=./target/lykn/node_modules --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI --allow-ffi=./target/lykn/node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node packages/native-example/mod.lykn -- verify target/overlay01.db > ../overlay-frozen.log 2>&1
```

Overlay add exits 0, wrong FFI exits 1, smoke and frozen exit 0.
From source root the following succeeded. The successful docs command selected
the source config parent, and the generated test directory was absent at the
copy destination. The Book remained unchanged.

```sh
make fresh-artifacts > target/p12-a02/s02/cc02/fresh.log 2>&1
bin/lykn test --docs docs/guides/14-no-node-boundary.md --fence lykn > target/p12-a02/s02/cc02/guide-fences01.log 2>&1
cp -R target/lykn/test/doctest target/p12-a02/s02/cc02/guide-fences01
bin/lykn test --docs /private/tmp/lykn-p12-a02-book/src/part6/chapter28/1-why-deno.md --docs /private/tmp/lykn-p12-a02-book/src/part6/chapter30/4-lykn-cli.md --docs /private/tmp/lykn-p12-a02-book/src/part8/chapter37/8-production.md --fence lisp > /private/tmp/lykn-p12-a02-book/target/p12-a02/s02/cc02/fences01.log 2>&1
cp -R target/lykn/test/doctest /private/tmp/lykn-p12-a02-book/target/p12-a02/s02/cc02/fences01
make check-cited-paths > target/p12-a02/s02/cc02/cited.log 2>&1
```

Guide14 14/14, 0 skipped. Book 6/6, 0 skipped. Citation gate passed after
the new source commit. Diff from 523c74e0 is only six prose/table lines
changed and no fences or executable source changed. The full check04 and
normal Book formats remain evidence at their original actual candidates.
No Book commit or new rendering was warranted. New-source exact hosted CI,
delivery and independent composition remain outstanding with CDC.

## Follow-up03 focused intake — stable checkpoint requested

Read cc-prompt-iteration03.md in full and cdc-verification.md's remaining-navigation finding. Read both complete Book lessons, chapter30's complete Native npm addons with lykn add section, and the Book Makefile and book.toml. Inspected the actual cdc01/book01 HTML and EPUB source and destination entries. No product edits, builds, tests or Git mutations performed for this intake.

Source HEAD 124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb and Book HEAD 2c51ecf7893daf45ea7085174c35ac10f75d9e75 are clean on codex/p12-a02-source and codex/p12-a02-book respectively. Both cached name lists were empty. Neither cc03 output directory existed.

The Book HTML why-Deno and production links resolve to 4-lykn-cli.html#native-npm-addons-with-lykn-add, whose heading has the matching id. In the preserved EPUB, OEBPS/part6/chapter28/1-why-deno.html and OEBPS/part8/chapter37/8-production.html retain .md fragment hrefs. OEBPS/part6/chapter30/4-lykn-cli.html exists and its native heading has no id. Successful rendering and ZIP integrity cannot establish those links work.

Replace the two links with plain references to Chapter 30's CLI lesson and its Native npm addons with lykn add section. Keep the trust and readonly context in the surrounding prose. The section explains the raw/effective configuration and exact native FFI scope, and its verifier uses readonly and fileMustExist. Do not change its program or commands. Makefile build-mdbook invokes mdbook build -d PUBLISH_CONTENT, while book.toml configures HTML and EPUB with the EPUB image preprocessor. Preserve the original formats and perform the requested normal new render after the parent's immediate absence check. Inspect both references and target section plus navigation in the new formats. Re-run the three affected Book lesson fences with actual source host, six baseline passes and zero skips. Copy actual successful staging to absent cc03/fences01. No source commit or repeated native/full-source gate is warranted for these two prose references. Parent retains exact new Book CI and delivery gates. No visual reader verdict is claimed.

Third numbered follow-up, within the five-follow-up limit. Original rendered links remain preserved as the observed defect. Awaiting committed independent intake checkpoint and explicit internal implementation release.

## Follow-up04 focused intake — stable checkpoint requested

Read cc-prompt-iteration04.md and preserved03 in full, the prior navigation readback and full artifacts/epub-reference-probe.md. Read both complete affected lessons and chapter30's complete native section, Book Makefile/book.toml, actual rendered original references and destination, and relevant mdbook-epub 0.5.4 generator/filter source. No product edits, builds, tests or Git mutations performed during this intake. The earlier03 plain-only proposal was never released or implemented.

Source124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb and Book2c51ecf7893daf45ea7085174c35ac10f75d9e75 remain clean on their named branches, with empty cached name lists. Neither cc03 directory exists. Original parent cdc01/book01 HTML has the rewritten .html fragment links and target id, while its EPUB retains .md fragment links and lacks the heading id.

The probe's actual HTML and EPUB show bare .html chapter links resolve in both origins. Bare .md links remain .md in EPUB, which packages the .html chapter. The owning generator.rs:179 uses with_extension("html"), and :239–246 passes parser events through filters to push_html. filters/asset_link.rs:36–47 handles images and HTML and passes other events unchanged. The actual probe EPUB has both .html links and the native heading in OEBPS/part6/chapter30/4-lykn-cli.html. No fragment is needed.

Implement only the two Book references with ../chapter30/4-lykn-cli.html and ../../part6/chapter30/4-lykn-cli.html, with prose naming Chapter30's CLI lesson and Native npm addons with lykn add. This preserves the link to the concrete recipe and surrounding trust, readonly and deployment qualifiers. The tracked chapter remains .md. Do not add source HTML or change publisher tools, native code, commands or source guides. The original03 direction was premature and04 supersedes only that direction.

After checkpoint and release run the affected Book fence selector with actual source124 host, six passes and zero skips, and snapshot actual successful generated staging to new cc04/fences01. Reuse source16/16 and native13/13 at their actual source pin and Book tools15/15 at unchanged tools. Propose the exact normal renderer command for a fresh independent absence check immediately before execution, then inspect actual HTML/EPUB href destinations, heading and navigation. No visual verdict. Preserve all prior logs and artifacts. Commit only two Book files with both trailers and no source commit. Parent owns planning Git and delivery. Await committed checkpoint and internal implementation release.

## Follow-up04 author yield — current proposed pair

After CDC's committed intake checkpoint 650757fa and internal release, changed only Book src/part6/chapter28/1-why-deno.md and src/part8/chapter37/8-production.md. Both references point to the rendered CLI chapter .html without fragments and name the native section in prose. The source chapter remains Markdown. No source edits, source commit, native rerun or publisher change occurred.

From source root, with the retained source/Deno tool PATH and cc01 XDG_CACHE_HOME and DENO_DIR, the following passed.

```sh
bin/lykn test --docs /private/tmp/lykn-p12-a02-book/src/part6/chapter28/1-why-deno.md --docs /private/tmp/lykn-p12-a02-book/src/part6/chapter30/4-lykn-cli.md --docs /private/tmp/lykn-p12-a02-book/src/part8/chapter37/8-production.md --fence lisp > /private/tmp/lykn-p12-a02-book/target/p12-a02/s02/cc04/fences01.log 2>&1
cp -R target/lykn/test/doctest /private/tmp/lykn-p12-a02-book/target/p12-a02/s02/cc04/fences01
```

The actual source-host selection generated six tests, all passed with zero skipped. The successful config-parent generated staging was copied to the previously absent fences01 directory. The existing assert-person warning remains unchanged.

After CDC's immediate independent absence check for both destination and log, from Book root with retained Book tools and Deno on PATH, the narrowly network-escalated normal build passed.

```sh
make build-mdbook PUBLISH_CONTENT=target/p12-a02/s02/cc04/book01 > target/p12-a02/s02/cc04/render01.log 2>&1
```

HTML and EPUB were produced. The existing mdbook-mermaid version warning remains. Actual HTML and EPUB both contain ../chapter30/4-lykn-cli.html from why-Deno and ../../part6/chapter30/4-lykn-cli.html from production. The HTML relative destinations exist, and the EPUB contains OEBPS/part6/chapter30/4-lykn-cli.html with the native heading. Both references name the section. HTML prev/next links and adjacent chapter files were inspected for the three affected chapters. EPUB nav.xhtml and toc.ncx contain the affected chapters and their adjacent chapters. ZIP integrity passed. This inspection covers the two references and affected navigation, without a visual reader verdict.

Book commit a83053c500fed491f9fe17c513179dd235c55ac9 contains exactly the two named files and contiguous Codex and Billo AI trailers. Source remains 124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb. Both full porcelain states and cached name lists were empty at yield. Source native13/13, source guide16/16 and prior full check retain their original pins and scope. Book tools15/15 remain at unchanged tool source. Earlier rendered artifacts, including the defective EPUB, remain intact. Follow-up03 was intake-only and never implemented. No cc03 execution or source/Book push occurred. Parent owns exact CI, delivery, independent composition, Pages, EPUB and planning closure. All product commands have stopped.
