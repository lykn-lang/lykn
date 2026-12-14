# CC proposed closure — guard-aware native usefulness

Date: 2026-12-14. This is the implementation contributor's proposed closure for
`cc-prompt.md`, refined by preserved `cc-prompt-iteration01.md` and
`cc-prompt-iteration02.md`. The intake/readback and chronological gate evidence
are in [`artifacts/cc-execution.md`](artifacts/cc-execution.md) and
[`artifacts/gate-log.md`](artifacts/gate-log.md).
CDC owns the final independent verdict, ledger update, and planning close.

## Delivered state

- Source: `/private/tmp/lykn-p03-a01-s23-source`, branch
  `codex/p03-a01-s23-guard-usefulness`, commit
  `115eb9a4f0bc14f697a977c67bf594ec0d8e7d44`, clean at handoff. The sole
  committed source file is `crates/lykn-lang/src/analysis/match_check.rs`.
  Usefulness checks every current row against prior unguarded rows only, then
  adds the current row only when unguarded. Diagnostic shape, coverage, and
  runtime lowering remain unchanged.
- Book: `/private/tmp/lykn-p03-a01-s23-book`, branch
  `codex/p03-a01-s23-guard-book`, commit
  `28643306cee56cd3151fd4149928359ecc6abdbf`, clean. The sole committed file is
  `src/part2/chapter10/4-guards.md` (§4). It teaches a false Lunch guard and
  fallback, a fully defined guarded-only `Filled` negative, and a genuinely
  subsumed guarded Apple clause; retains explicit `@lykn/consl` imports and
  links the pinned local-package instructions.
- Source and Book commits are separate, exact-path commits with required
  contiguous co-author trailers. No integration, push, release, or publication
  occurred. Source mutation ownership was handed back to CDC after its commit.

## GU-01…GU-04 evidence

| Row | CC result and evidence | Independent evidence |
| --- | --- | --- |
| GU-01 — guarded prior rows do not cause false unreachability | Focused pre-change Rust red: 3 selected, 1 passed, 2 failed on the false guarded→unguarded and guarded→guarded→fallback warnings. Post-change `cargo +1.97.0 test -p lykn-lang --offline analysis::match_check::tests`: exit 0, 19 passed, 0 failed/ignored, 1281 filtered. | CDC reviewed the source loop/tests and independently ran full `make check`; exact candidate commit and final source hashes are in `cdc-verification.md`. |
| GU-02 — genuine warnings, errors, and runtime progression remain | Candidate CLI replayed all five frozen Project11 controls; exact fixture hashes, warning/error distinctions, and Deno outputs are in `gate-log.md`. Old/current generated JS `cmp` was exit 0 for guard-fallback and duplicate. | CDC independently replayed all five, manually inspected generated JS, and verified guard-fallback/duplicate old-versus-current output preservation; see `cdc-verification.md`. |
| GU-03 — §4 teaches delivered behavior with paired evidence | Final source examples were compiled/run against the real local `@lykn/consl` package. mdBook configured build exited 0; served §4 at the exact URL below returned HTTP 200. | CDC independently matched all three complete authored source snippets to native inputs; focused lisp runner 3 generated / 0 skipped / 3 passed (compile-string assertions only); native outputs were exactly `fallback for tomato\n` and `first gala\n`; negative check and compile exited 1 with missing `(Filled _)`. Root observed the live rendered page in-app. See `cdc-verification.md`. |
| GU-04 — required gates, independent review, and scoped state | Full candidate `make check` exited 0 on the unchanged source tree, with isolated absolute caches and real Deno 2.9.6; complete output is at source `target/cc-evidence/make-check.log`. Build, Clippy, fmt, syntax (21 files), lint (231 files), 262 CLI tests, 1300 language tests, Deno 1711/76 steps, and docs 485 all passed. | CDC independently reran the canonical gate on commit `115eb9a4…`, exit 0; raw log `artifacts/cdc-make-check-115eb9a4.log`. Both task worktrees were clean after their respective commits. |

## Exact Book and native evidence

CDC's independent Book proof is recorded in `cdc-verification.md`. Its exact
final fence command was:

```text
bin/lykn test --docs /private/tmp/lykn-p03-a01-s23-book/src/part2/chapter10/4-guards.md --fence lisp
```

It exited 0 with 1 generated file, 3 blocks, 0 skipped, 3 passed, and 0 failed.
The reviewer inspected the generated module and confirmed all three assertions
are compile-string checks (`typeof lykn(source) === "string"`); native CLI and
Deno executions, not those fences, establish output and diagnostics.

On the final exact Book programs, CDC used the real candidate `bin/lykn compile`
and `bin/lykn check`, plus real Deno 2.9.6 with the repository project map and
cached-only/no-network runtime. Lunch compiled without an unreachable warning
(the existing unused binding warning remained) and printed `fallback for
tomato`; Apple retained the exact `10:3` warning/suggestion and printed `first
gala`; the guarded-only negative rejected on `6:1` with missing `(Filled _)`.
The complete native commands, environment, module hash, and outputs are in
`cdc-verification.md`.

The unchanged configured `mdbook build --dest-dir target/cc-book-build` passed
under the approved execution context after two preserved environment attempts:
without the toolchain directory the EPUB renderer was absent from PATH; with
PATH but sandboxed, its external badge fetch failed DNS. The successful retry
rendered both HTML and EPUB. `mdbook serve` used the real server on port 38123;
root's actual in-app observation confirmed the heading, setup link, fallback,
negative, warning, and final runtime result render clearly. This is an agent
reader observation, not designated human or edition-wide acceptance. Mermaid
reported it was built against 0.5.0 while mdBook was 0.5.4; rendering passed.

## Limits and remaining obligations

The original first Book output-fence attempt exited 1 with 3 generated blocks
and 0 skipped. It exposed the existing indirect-eval/import limitation and an
output-fence mismatch; the raw per-fence transcript is unavailable, so no
initial per-fence pass/fail count is claimed. The final Book preserves explicit
imports and uses prose for observed output, with real-package execution as
separate evidence. Project09 Arc08 S05 already owns the broader docs-runner
limitation; this slice made no tooling change.

The initial source `make check` attempts also remain in `gate-log.md`: a
relative-cache syntax failure and a sandbox-denied real loopback test. Neither
was fixed by changing source or weakening permissions. Absolute isolated caches
and the narrowly approved real loopback/full-gate execution produced the passing
canonical run; the cause of the first empty Deno response is not claimed.
`make test-docs` was not run separately because `make check` includes document
tests (485 passed).

Scope delivered is native usefulness in `analysis/match_check.rs` and Book
chapter10 §4. Structural matching, traversal gaps, other match frontends,
public analyzer parity, and broader Project11 or Project03 coverage were not
changed or accepted here. Their held/open obligations remain as the slice plan
states. All four rows are proposed complete by CC; final row status and slice
acceptance are for CDC's independent close.

## Supporting artifact inventory

The `artifacts/` directory contains:

- `cc-execution.md`: intake, required reading manifest, iteration readbacks,
  and source contract readback.
- `gate-log.md`: focused Rust red/green, frozen fixture replay, initial and
  final Make results, exact Book runner limitation, mdBook build attempts/final
  pass, served URL, and reader observation.
- `cdc-make-check-115eb9a4.log`: raw independent canonical source gate capture.

The first-class `cc-prompt.md` and two preserved iteration prompts record the
assignment history. `slice-plan.md` and `ledger.md` define owning scope and
GU-01…04; CDC owns ledger status changes. `cdc-verification.md` is the separate
independent reviewer record. Ignored task outputs remain under the respective
worktrees' `target/` directories; they are evidence inputs, not deliverables.

## Bubble-up to the arc

**Assigned capability and scope reconciliation.** This slice implements
guard-aware usefulness for the native `lykn check`/`lykn compile` path: only
prior unguarded rows establish subsumption, while every current row is still
checked. Guarded rows remain excluded from exhaustiveness coverage. The exact
two allowed product files were delivered: `crates/lykn-lang/src/analysis/match_check.rs`
and Book `src/part2/chapter10/4-guards.md`; all four GU-01…04 rows have evidence,
with no silent row drop. The specified source fix, regression oracles, native
false-guard runtime example, separate Book §4 treatment, and source/full-gate
requirements were delivered. The Book uses prose for observed outputs because
the existing docs runner evaluates imported code through indirect `eval`;
exact local-package runtime and diagnostic observations were proved separately.
This changes evidence presentation only, not the specified language or source
behavior. The broader Project11 candidate's structural component remains held.

**Inherited finding and owner.** The Book doctest limitation for imported
modules and expected-output fences is inherited, not new: Project09 Arc08 S05
records it in `closing-report.md` lines 62–66 and `artifacts/reproduction.md`
line 71. Project09 owns that tooling limitation; this slice opens no new
backlog item, tooling fix, or dependency. The initial relative-cache / empty
Deno response remains an observed gate failure with a successful absolute-cache
retry; its specific cause is not established and no compiler defect is
assigned from it.

**Remaining owners and open coverage.** Structural implementation belongs to
the Project03 semantic-analysis owner under the Project11 handoff; the broader
candidate's structural warning/open-fallback component remains held and is not
implemented or accepted here. Traversal, nested precision, Boolean-domain
behavior, payload typing, and nominal/module coverage remain in the Project03
semantic-analysis coverage. S09 owner/case/public preparation belongs to
Project03 Arc04. CI-04/05 and the existing ADT, Book, edition, and
human-acceptance obligations also remain open. CDC retains routing and status
decisions for these obligations; this report does not transfer them to this
slice or mark them complete.

## CDC closing disposition

All four rows were independently accepted at the recorded source/Book pins;
see [CDC verification](cdc-verification.md). The required
[CDC retrospective](cdc-retrospective.md) is complete. Planning close commit
is the commit containing this completed packet; source/Book integration,
publication, future scope and higher-scale/human gates remain pending.

The [promotion receipt](artifacts/promotion-receipt.md) records the subsequent
authorized compiler and Book publication.
