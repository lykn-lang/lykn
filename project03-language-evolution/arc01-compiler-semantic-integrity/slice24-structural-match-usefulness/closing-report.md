# S24 CC proposed close — structural match usefulness

Date: 2026-12-14. Current assignment: `cc-prompt-iteration02.md` (refinement
02/5), with the preserved initial and iteration01 prompts. This is the CC
contributor's evidence-based proposed close, not the independent slice verdict.
CDC owns reproduction, final row verdict, ledger, retrospective and planning
close. Root owns the in-app page observation and higher-scale decisions.

## Delivered state and provenance

The source task worktree is `/private/tmp/lykn-p03-a01-s24-source`, branch
`codex/p03-a01-s24-structural-usefulness`, at corrected commit
`4725ad292fa201ba3919df007c2ee4cc6af0b1a4`. Its only product path is
`crates/lykn-lang/src/analysis/match_check.rs`. The Book task worktree is
`/private/tmp/lykn-p03-a01-s24-book`, branch
`codex/p03-a01-s24-structural-book`, at corrected commit
`6461a26dfd4dca82125de40a8637c9a8397e626d`. Its only product path is
`src/part2/chapter10/5-structural.md`. Both dedicated task worktrees were clean
at evidence-only iteration02 readback.

The original source and Book commits were respectively
`6bf5a08343d4aa9517c796fbc320337ebb17ba65` and
`56d29084e911f6e5f821d505c7be3f628ba8cd91`. Their messages had a blank line
between the two required co-author trailers. My earlier statement that those
trailers were contiguous was incorrect. CDC made the root-authorized
metadata-only corrections: source `4725ad2…` retains parent
`7a5db68775731931c081119860bc5557715a4cdc` and tree
`5fb43bbed3dfe48f2cb9f8b9d36a4baa4d4b0d0d`; Book `6461a26…` retains parent
`26267637b77ca84429738314f0c92c231f564b3f` and tree
`0692fd7641c34c54d8dc30c08d477cecfd1d94f6`. I inspected the corrected raw
messages; the trailer lines are now adjacent. The behavior evidence below was
run on the same product trees at the original hashes; it was not silently
relabeled as a fresh run on the metadata-corrected hashes.

The native change keeps each current row's usefulness query and admits a prior
row into the private reachability prefix only when it is unguarded and contains
no structural constraint recursively through constructor fields. The private
predicate borrows the existing deconstruction. Shared Maranget/exhaustiveness
coverage and runtime lowering remain unchanged. Object-to-object subsumption
is intentionally conservative: even identical structural predecessors are not
promised to prove a later structural row unreachable.

## SU row walk — CC-attested results

| Row | Specified behavior | CC evidence and proposed disposition |
| --- | --- | --- |
| **SU-01 — false warnings from structural predecessors** | A prior structural-containing row, including one nested in a later constructor field, cannot prove a fallback unreachable. | The initial real Rust regression run selected 21 tests: 19 passed and both new top-level/nested tests failed with false unreachable warnings. After the private predicate, that selection passed 21/21. Final focused run passed 24/24. Seven real structural programs retained their runtime results; the false fallback warnings disappeared for top-level and nested structural predecessors. CDC independently replayed these controls on the corrected source candidate. **CC evidence complete; CDC owns final row disposition.** |
| **SU-02 — genuine current-row warnings** | Current structural rows still warn after genuine unconditional coverage, with existing severity, message, suggestion and current-arm span. | Exact `Diagnostic` assertions cover a structural arm after `_` and after an unrestricted constructor row. An intermediate run selected 24 tests: 22 passed and 2 failed due to wrong expected span ends and an unrelated unused-`Envelope` warning; the test oracles were corrected, and final focused run passed 24/24. The seven-program replay retained wildcard-before-structural and nested-current warnings. Three S23 guard controls retained fallback/duplicate/guard-only behavior. CDC independently reproduced these controls. **CC evidence complete; CDC owns final row disposition.** |
| **SU-03 — acceptance, coverage and runtime unchanged** | Do not alter shared exhaustiveness or structural runtime checks; structural-only remains accepted and may still throw when no row matches. | All seven pinned programs passed candidate native `check` and `compile` (7/7); generated JS matched fresh 7a5 output 7/7. Real Deno 2.9.6 mapping: structural-wildcard `other`; structural-only exit 1, `match: no matching pattern`; structural-matching `7`; structural-null `other`; wildcard-before-structural `first`; nested-structural-prior `fallback`; nested-structural-current `first`. Six have successful stdout; the expected structural-only unmatched throw is separate. Guard fallback and duplicate remained accepted with `fallback`/`first`; guard-only retained its diagnostic and suggestion. CDC independently replayed the seven controls; nine accepted JS outputs compared byte-identically to fresh 7a5. **CC evidence complete; CDC owns final row disposition.** |
| **SU-04 — Book lesson and paired evidence** | Teach a complete source example with explicit fallback, genuine warning, nested patterns and the present structural-only enforcement limit. | Book §5 has four complete `lisp` fences: 4 passed, 0 skipped. Inspection showed compile-string assertions only. Separate real native runs used the actual local `@lykn/consl` package (`target/lykn/build/consl/mod.js`, SHA-256 `cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f`) and actual project import map: matching `7`; absent-key/null `other`; genuine warning with `first`; nested array `[ "Ada", "Grace" ]`; structural-only `check`/`compile` pass and missing-key/null runtime throws. Configured mdBook EPUB/HTML render passed after the existing badge fetch required normal network access. Root's actual in-app read passed for setup/navigation, table, nested output, genuine warning, inline throw action and structural-only limit. Root also reports `make test-build` on exact Book `6461a26…` passed formatting, locked Clippy and 15 real EPUB protocol tests. CDC independently compiled all seven native Book variants (7/7), saw five positive and two expected unmatched runtime results, and passed 4/4 compile-string fences with zero skipped. Root's in-app read is an agent observation, not human or edition-wide acceptance. **CC evidence complete; CDC owns final row disposition.** |
| **SU-05 — gates, provenance and scoped state** | Complete canonical gate, paired local commits, clean task worktrees, row walk and responsible handoff. | Focused tests: 24/24. CC canonical `make check` passed after formatting and retrying through normal host permissions: Rust 2073 passed across 53 result reports (0 failed, ignored or filtered; including CLI 262 and language 1305); JS/Lykn corpus 1730 passed across 76 steps; docs 485/485; final `All checks passed (build + lint + test)`. The first check stopped at rustfmt; the next sandboxed run had one real localhost test denied (261 passed, 1 failed); both attempts are disclosed in the gate log. Current exact-path commits have corrected contiguous trailers and identical pre-correction trees. CDC reports its fresh `make check` at corrected source `4725ad2…` passed with Rust 2073 across 53 result reports, Deno 1730 over 76 steps and docs 485. No source/Book integration, push, publication or hosted CI was performed. **CC evidence and CDC independent gate complete; CDC owns final verdict and ledger.** |

## Gates, limits and chronology

Full command and per-run evidence are summarized in
[`artifacts/gate-log.md`](artifacts/gate-log.md); intake and source-contract
readback are in [`artifacts/cc-execution.md`](artifacts/cc-execution.md). Raw
doer logs remain in ignored `target/s24-logs/` directories in the named source
and Book task worktrees. No mock, fake tool, or alternate implementation was
used.

The first `make check` attempt passed build and Clippy but failed the formatting
gate on two expected `SourceLoc` literals. After rustfmt, the next sandboxed
attempt failed when a real localhost listener was denied (CLI test result
261 passed, 1 failed). The unchanged canonical gate was retried with normal host
permissions and passed. The first raw formatting-attempt log was overwritten
when the same log path was reused for the sandboxed retry; this limitation is
explicitly recorded rather than reconstructed.

The final Book fence run proves its generated compile-string assertions only;
the imported module outputs and runtime negative are established by separate
native CLI/package executions. The first fence invocation failed because the
pinned Deno directory was absent from PATH; the corrected invocation passed.
The first configured mdBook attempt failed fetching the repository's existing
EPUB Creative Commons badge under sandboxed network access; the same configured
renderer build passed after normal network approval. Mermaid reported its
existing mdBook version compatibility warning while rendering completed.

The original red/green preceded completed required intake; the later expanded
run selected 24 tests with 22 passing and 2 failing due to wrong span
expectations and an unrelated-warning filter. Those were test-oracle failures,
not product failures. All chronology and corrections are retained in
`cc-execution.md` and `gate-log.md`. Root confirmed the live page read passed;
CC stopped its preview process at root's instruction. CDC's final independent
gate passed; final row disposition remains with CDC.

## Scope-as-specified versus delivered; bubble-up to Arc01

The specified increment was the private native usefulness-prefix admission
change, real regression and retained-warning controls, seven-program/runtime
parity, complete Book §5 treatment, canonical full gate and a paired local
evidence close. The delivered product scope is exactly the two allowed files
above. No `maranget.rs`, exhaustiveness, emitter, runtime, public API, dependency,
reader, membership, ABI, open-fallback enforcement, source traversal or other
match frontend was changed. All five SU rows remain visible and proposed
complete with doer evidence; CDC retains the authority to accept/reopen rows.

This contributes conservative warning usefulness for native structural
matches. The known precision limit is explicit: previous structural rows are
opaque to guaranteed reachability even where a more precise structural
subsumption relation might exist. Current structural rows continue to be
checked, and shared coverage/runtime behavior is preserved. No next slice or
promotion is opened by this report.

The held uniform local/open-fallback enforcement and caller migration remain
with their recorded Project11 owner, including designated source-position and
Book/human acceptance gates. Project03 Arc04 owns its public owner/case and
nominal/ABI direction; Project03 Arc06 owns imported/package work. This slice
does not claim or transfer those public/ABI obligations. Book edition and
human acceptance remain with the Book's designated edition/human owners. CDC
owns routing, final status and retrospective. Root's in-app page review is not
a substitute for those gates.

## Supporting artifact inventory

Supporting artifacts under this slice's `artifacts/` directory:

- [`baseline.md`](artifacts/baseline.md): fresh 7a5 baseline, seven programs,
  outputs, warning sites and scope evidence.
- [`fixtures/structural-matching.lykn`](artifacts/fixtures/structural-matching.lykn)
- [`fixtures/structural-null.lykn`](artifacts/fixtures/structural-null.lykn)
- [`fixtures/wildcard-before-structural.lykn`](artifacts/fixtures/wildcard-before-structural.lykn)
- [`fixtures/nested-structural-prior.lykn`](artifacts/fixtures/nested-structural-prior.lykn)
- [`fixtures/nested-structural-current.lykn`](artifacts/fixtures/nested-structural-current.lykn)
- [`cc-execution.md`](artifacts/cc-execution.md): intake/readback, actual
  chronology, task results and corrected commit provenance.
- [`gate-log.md`](artifacts/gate-log.md): exact CC gate outcomes, counts,
  limits, and locations of retained raw task-worktree logs.
- [`cdc-make-check-4725ad2.log`](artifacts/cdc-make-check-4725ad2.log): CDC's
  raw independent final source-gate receipt at the corrected source commit.

First-class records are separate: `cc-prompt.md`,
`cc-prompt-iteration01.md`, `cc-prompt-iteration02.md`, `slice-plan.md`, this
`closing-report.md`, and CDC-owned `cdc-verification.md`, ledger disposition
and `cdc-retrospective.md`. CDC retains their content and final status; the
review and retrospective are not represented as CC-authored artifacts.

## Handoff

Source mutation ownership was handed to CDC before its independent gate. The
corrected commits retain the task branches and exact trees; they are not
integrated. CDC's fresh `make check` at `4725ad2…` passed and its independent
reproduction is reported above. Final row verdict, ledger and retrospective
remain CDC-owned. This report supplies CC's evidence and proposed close only.

The subsequent [promotion receipt](artifacts/promotion-receipt.md) records the
compiler release, Book deployment, and planning publication.
