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
