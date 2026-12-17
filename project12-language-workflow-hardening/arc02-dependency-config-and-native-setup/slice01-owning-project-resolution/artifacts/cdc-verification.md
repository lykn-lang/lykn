# S01 independent CDC verification

## Technical verdict — 2026-12-17

CDC OpenAI gpt-6.1-sol high independently accepts the bounded implementation
and paired teaching at source `c0b5acde06d0bdd0a6bfb96aa1e382e60e7960ae`,
Book `e7d0d4e96920dd716c784f7ba34e91473154d06b`. No blocking source or prose
finding. This is technical acceptance of A01–A07; A08 records/retrospective,
A09 remote delivery and A10 planning publication remain open at this checkpoint.
No S02 dispatch or final slice close is implied.

Source home `/private/tmp/lykn-p12-a02-source`, branch `codex/p12-a02-source`;
Book home `/private/tmp/lykn-p12-a02-book`, branch `codex/p12-a02-book`.
CC yielded both clean indexes and stopped all author processes before review.
Original author source `af8057260c8dbb2b0f25f8afe4a9661509b7d791` and Book
pin above are retained by each repository's `codex/p12-a02-recovery-s01-author`.
Source rebased cleanly onto live release `2f15f7cb3345cebacde99f05312463bc775d14de`;
`git range-diff c1b83f64..codex/p12-a02-recovery-s01-author github/release/0.6.x..HEAD`
returned `af805726 = c0b5acde`. The two P03 baseline commits affect iterator
lowering/tests, not this patch's CLI/doc paths. No CDC conflict repair occurred.
Both task trees remain clean. Author evidence remains under separate `cc01/`.

## Source review and actual reproduction

Read all changed source, test and guide diffs plus surrounding original contracts:
`add.rs` latest/cache/kind definitions and shared command/error handling,
`main.rs` owning-project lookup and `cmd_add`, raw/effective configuration,
all seven complete `dependency_add.rs` tests, and mapped source guide context.
All three preparation routes pass the same native config path to one
`Command` runner, insert `--config` after the subcommand and set child cwd to
the owner. No shell, global cwd mutation, lossy path conversion, forced auto,
grant, lifecycle flag or dependency was introduced. Latest failure precedes
upsert; fixed-pin cache failure retains the pair; kind failure remains Runtime.

CDC ran with Deno 2.9.6, macOS ARM64, explicit task-bin/Deno/Cargo/system PATH,
standard `/Users/oubiwann/Library/Caches/deno` and retained Turso cache
`/Users/oubiwann/lab/lykn/mycelium/workbench/turso-smoke-cache`. These are warm
cache/platform observations, not cold-cache or cross-platform guarantees.
Outputs below are new source `target/p12-a02/s01/cdc-rebased01/` paths:

| Actual command | Result and evidence |
| --- | --- |
| `make check` | Exit0, `check.log`; actual release recompile of all three crates and five fresh packages, all Rust suites including 7/7 genuine add controls and 1344 language library tests, 1763 corpus tests/94 steps,486 docs; canonical lint/build/citation gates included |
| `make test-publishing` | Exit0, `publishing.log`; actual dist/unit/snapshot and CLI integration population, including add tests, no snapshot acceptance |

The real focused controls cover conflicting parent manual/owner auto Turso0.8.4
without a symlink, clean/idempotent astring consumer42, nested/member paths with
spaces/Unicode and byte-preserved parent/member configs/locks, actual no-version
latest under invalid ambient config, owner manual refusal with written pins,
malformed/no-project/genuine missing package, raw overlay sentinel and Deno's
default/custom-relative/disabled lock selection. Native argv/cwd and failed-kind
unit controls supplement these real routes. Actual source call population is
three helper definitions and three `cmd_add` callers.

## Book and real project reproduction

Read both complete changed lessons (CLI and project structure), preserved plugin
teaching context and source guide changes. Inspected generated HTML passages,
EPUB chapter content and both HTML previous/next links and EPUB navigation.
No browser/ereader visual or human aesthetic acceptance is claimed.
New Book `target/p12-a02/s01/cdc-rebased01/` evidence:

| Actual command/check | Result |
| --- | --- |
| Candidate `lykn test --docs` both exact changed files, `--fence lisp` | Final serialized `fences-02.log`, exit0,5/5 selected blocks,0 skipped; project-structure lesson honestly contains0 Lisp fences |
| `make test-build BOOK_TOOL_TARGET_DIR=target/p12-a02/s01/cdc-rebased01/book-tools` | `tools.log`, exit0,fmt/clippy plus15/15 tool tests |
| `make build-mdbook PUBLISH_CONTENT=target/p12-a02/s01/cdc-rebased01/book` | `render.log`, exit0,normal HTML and EPUB; exact destination/log independently confirmed absent before execution; existing mermaid0.5.0/host0.5.4 warning retained |
| Actual `lykn new add-example`, nested `lykn add npm:astring@1.9.0`, repeat and complete lesson `main.lykn` via `lykn run --no-prompt` | `new.log`,`add.log`,`repeat.log`,`consumer.log`: all0,consumer42; `cmp` root manifest versus `project-before-repeat.json` returned0 |
| Fixed-pin nonexistent package in lesson | `missing.log`, genuine registry absence exit1, exact bare/slash pair retained in disposable `add-example/project.json` |
| Separate fresh `failed-latest`, same missing package without version | `missing-latest.log`, actual registry404 exit1; `cmp` manifest versus `project-before-latest.json` returned0 before later kind probe |
| Actual `lykn add jsr:@lykn/testing@0.5.2` with invalid parent `deno.json` | `jsr-kind-invalid-parent.log`, exit0, actual MacroModule result usable via import-macros; parent invalid input retained |

The first independent fence run `fences.log` also passed5/5, but overlapped the
package target's identical artifact refresh. It is retained and not used as
the final serialized evidence. CDC reran only that affected gate after package
completion into new `fences-02`/`fences-02.log`; no prior output was removed.

## Preservation and scope boundaries

CC initially repeated the literal renderer destination `cc01/book` in
`render.log` and `render-02.log`, contrary to the unique-command-path contract.
Before the second build CC moved the complete first formats to `book-initial`;
CDC independently verified all three actual EPUBs and logs remain. This is
historical command noncompliance, not a compliant original run or lost artifact.
After the concern, CDC checked the proposed `cc01/book-03`/`render-03.log` were
absent and released that exact new normal build; it passed and all earlier
formats survive. Current acceptance relies on corrected unique-path evidence,
not a waiver. Future concrete renderer commands require the internal new-path
and absence check. No historical render-loss exception is invoked for Arc02.

Valid compact JSON splicing remains explicitly outside this owning-context
repair, not unsupported input. Preserve the exact baseline witness/cause in
`baseline-and-residual.md`, D-2612-ACSP and P08 AD-SP01 receiving/reentry row.
Unrelated-settings preservation remains binding and actually tested. Wider
cache/lock maintenance, native onboarding S02, app/renderer and staging Arc03
are not acceptance claims here. No all-add-correctness or universal runtime proof.

## Delivery checkpoint

Fresh pre-integration fetch readback: lang main7f7da5ab, release2f15f7cb,
planning059c22f0; Bookmain8fa1a55d. Candidate pins unchanged after fetch.
Canonical planning reconciliation awaits the actual other-writer handoff;
this independent record is committed only in the owned isolated reconciliation
branch. Remote source/Book CI/publication and final planning receipts pending.
