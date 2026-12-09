# S02 CC return — local Lykn project provider

**Disposition:** proposed done by CC; all nine ledger rows remain open for CDC
independent review. This is not slice acceptance.

## Candidate and scope

- Current corrected source: `c8251a68d1cec21aa2d99bf375db35a0e5437252` on
  `codex/cli-plugins-local`; clean at return. Its parent is the message-only
  amended initial candidate `37c472b2`, whose original ID was
  `fddcc20f3928438a9efbfffaa7b8bdd90ec8794a`. Release ref remains
  `82f1b65b92529979afd6c624183912ca31453927`.
- Exactly nine authorized source paths are in the candidate: README, CLI main
  and plugin modules, new `plugins_project.rs`, three assigned `.lykn`
  fixtures, CLI guide and Lykn repository skill. No dependency/compiler API,
  public SDK, consumer output, or unassigned path was added.
- Planning return commit is recorded in the final handback. The planning source
  tree has only the permitted S02 notes/report/ledger/slice-plan changes.

## Validation

Focused suites all exited 0: CLI binary 207; project-provider integration 7;
executable-provider integration 4; run-permissions integration 16; scaffold
runway integration 1. Each had zero failed, ignored or filtered tests.

The unchanged `make check` exited 0. It passed check-deps, release build,
Clippy, formatting, syntax, lint (188 files, no findings), Rust workspace
tests, 1578 JS/Lykn tests over 67 steps, 482 docs tests, and the 64-document /
601-historical-citation check. There were no warnings or skipped checks. The
actual captured gate log is ignored at `target/lykn/s02/make-check.log` in the
source worktree. Earlier citation wording and Clippy failures were corrected;
the sandboxed cache-only attempt had four existing npm-cache DNS failures and
the authorized narrow-network gate passed. The execution notes preserve this
history.

After the source commit, `make check-cited-paths` exited 0 at the committed
HEAD: 64 documents and 601 historical citations accepted. No full gate was
rerun after CDC requested stopping further gate/capture runs.

## Nine-row walk

| Row | CC disposition | Status |
|---|---|---|
| S02-01 | Attested: shared registration validation, static help/list, invalid runtime flags, core/cross-kind collision and unrelated-command integration cases. | Open for CDC |
| S02-02 | Attested: exact named/string exports, source and JS forms, default control, missing identity/export and traversal tests. | Open for CDC |
| S02-03 | Attested: actual host/provider-cwd build, source edit refresh and failed-build stale-output control. | Open for CDC |
| S02-04 | Attested: broken consumer build fails while independent provider invocation succeeds; consumer state remains unchanged. | Open for CDC |
| S02-05 | Attested: provider config/import/overlay/lock ownership, poison controls, consumer cwd/context/tail and nested invocation. | Open for CDC |
| S02-06 | Attested: scoped permission deny/allow/deny, no-prompt, exit 17, runtime flag validation and existing permission regressions. | Open for CDC |
| S02-07 | Attested: README, guide and skill updates, executable scaffold recipe and passing docs population. | Open for CDC |
| S02-08 | Attested: all focused suites, full canonical gate and committed-HEAD citation check pass; prior failures are recorded. | Open for CDC |
| S02-09 | Attested: exact candidate, intake/readback, path inventory, evidence artifact and this complete row walk. Independent reproduction and retrospective remain. | Open for CDC |

Evidence detail and exact command outcomes are in
[execution-notes.md](artifacts/execution-notes.md); row pointers are in
[ledger.md](ledger.md). No structural plan change or bubble-up was needed.

## Ownership handback

CC returns both the source/index and allowed S02 planning mutation ownership to
CDC for independent review. No source merge, push, publication, release, or
later slice was performed. CDC owns acceptance and any preserved correction
iteration.

## CDC initial review — 2026-12-08, not accepted

[CDC verification](cdc-verification.md) independently reproduces the reported
functional gates but records F01–F03 before acceptance. Source/planning messages
were corrected with equal trees: fddcc20f→37c472b2 and9c199b6b→f8298fba; original
reported IDs above remain historical. No product content changed in that
metadata operation. The next preserved assignment is cc-prompt-iteration01.md,
first correction of five. This addendum does not alter CC's original attestation.

## Correction 01 — proposed done, CDC review pending

The preserved correction addressed all three findings without changing the
schema or expanding scope:

- F01: public key format is checked in metadata discovery; actual list and
  malformed selection cases reject indexed empty, bare-private and traversal
  keys beside a valid unrelated entry and never touch missing provider roots.
- F02: the project integration Harness owns `Option<TempDir>` and preserves its
  own directory on panic, following the accepted executable Harness pattern.
- F03: a valid unrelated provider now executes with only fixture-declared env
  grants; a provider-configured default read permission request remains denied
  until the consumer explicitly grants scoped read. Native path expectation uses
  `Path::join`; parser unit coverage rejects bare and named permission-set flags.

Corrected source commit: `c8251a68d1cec21aa2d99bf375db35a0e5437252`, changing
only `plugins.rs` and `plugins_project.rs`. The five focused suites passed with
counts 207/8/4/16/1 and zero failures/ignored/filtered. The required escalated
`make check` passed once, with 1578 JS/Lykn tests / 67 steps, 482 docs tests,
Rust workspace checks, citations 64/601, no warning lines or skipped checks;
captured output is the ignored source file
`target/lykn/s02/make-check-correction01.log`. Committed-HEAD citations passed
64/601. The corrected message was written with real LF separators and verified
using `git interpret-trailers --parse`; both required trailers are contiguous.

The source tree is clean; release remains unchanged. Current intake, F01–F03
readback, prior failure history, command counts, captured log pointer, and the
all-nine-row attested/open delta are in
[execution-notes.md](artifacts/execution-notes.md). This return does not accept
the slice. CDC retains independent review and acceptance; all ledger rows stay
open.

## CDC final closure

CDC /root/cdc_arc01 independently accepts sourcec8251a68 after one correction.
Current focused207/8/4/16/1, canonical make check (JS1578/67, docs482, Rust
workspace) and committed-HEAD citations64/601 passed, with no warning lines.
Actual source/return and F01–F03 were inspected and independently reproduced;
see cdc-verification.md for source identity, original failures, direct CLI
reproduction, exact row walk and logs. All nine rows are done and the CDC
retrospective is complete. S03/platform and fresh arc composition remain open;
no later arc, release, merge, push or remote action follows from this closure.
