# Arc02 S01 author closing report

2026-12-17. Implementation CC OpenAI gpt-6-luna high. This is the author's
proposed-done handoff for the owning-project increment. Independent acceptance
and delivery observations belong to CDC, recorded in `cdc-verification.md`.
Planning publication remains pending at this handoff. S02 and Arc03 are outside
this report.

## Paired commits and scope

| Repository | Author commit and branch | Delivered candidate |
| --- | --- | --- |
| Source `/private/tmp/lykn-p12-a02-source` | `af8057260c8dbb2b0f25f8afe4a9661509b7d791` on `codex/p12-a02-source` | CDC rebased to `c0b5acde06d0bdd0a6bfb96aa1e382e60e7960ae` on release base `2f15f7cb3345cebacde99f05312463bc775d14de`; range-diff unchanged |
| Book `/private/tmp/lykn-p12-a02-book` | `e7d0d4e96920dd716c784f7ba34e91473154d06b` on `codex/p12-a02-book` | Same commit |

Both author commits used explicit paths and the contiguous Codex and Billo AI
coauthor trailers. Both trees and indexes were clean at yield. Original author
commits survive under `codex/p12-a02-recovery-s01-author` in each repository.
Source changed `crates/lykn-cli/src/add.rs`, `crates/lykn-cli/src/main.rs`,
`crates/lykn-cli/tests/dependency_add.rs`, `docs/guides/10-project-structure.md`
and `docs/guides/15-lykn-cli.md`. Book changed only
`src/part6/chapter30/4-lykn-cli.md` and `5-project-structure.md`.

The already found raw `project.json` now supplies native config and cwd to
latest metadata eval, info/cache and best-effort kind eval. Existing ordering,
exact pins, overlay boundaries, Deno lock and nodeModulesDir behavior remain.
The lessons show an actual library consumer, nested invocation and partial
failure. No new dependency, forced auto, grants, lifecycle policy or rollback
was introduced.

## Ten-row author walk

| Row | Author assessment and evidence |
| --- | --- |
| A01 | Proposed satisfied. Real Turso0.8.4 succeeds under owner auto with conflicting parent manual, exact pair and owner preparation. Reverse owner manual still refuses. See `artifacts/cc-evidence.md` and `focused-network-02.log`. |
| A02 | Proposed satisfied. All three routes share the raw native path and root cwd. Actual no-version astring under invalid ambient config resolved1.9.0; actual JSR testing0.5.2 returned MacroModule. Native argument and kind-failure unit tests supplement the real routes. |
| A03 | Proposed satisfied. Real nested Unicode/space invocation uses the nearest owning project, preserving parent/member config and lock bytes. No global cwd mutation. |
| A04 | Proposed satisfied. Exact repeat, malformed/no-project/nonexistent package, written-pin cache failure, raw overlay sentinel and default/custom/disabled locks exercised. No new grants or lifecycle policy. Valid compact-JSON splice corruption remains separately received by P08 AD-SP01/D-2612-ACSP. |
| A05 | Proposed satisfied. Author fresh artifacts, focused7/7, full `make check` 1763 corpus/94 steps and486 docs, publishing and committed citation gates passed. CDC repeated the full checks on the rebased source. Failed author attempts remain documented. |
| A06 | Proposed satisfied. Both source guides and both chapter30 lessons cover root/member ownership and failure/lock state; existing plugin teaching preserved. |
| A07 | Proposed satisfied on corrected evidence. Actual Book consumer prints42, nested/repeat and genuine missing-package controls succeeded as expected. Fence5/5, tools15/15, HTML/EPUB and navigation inspected. The first renderer destination was reused contrary to the binding rule; historical formats and logs survive, and CDC released a fresh corrected render. No visual/human acceptance claimed. |
| A08 | Author intake, implementation and paired return complete. CDC technical review/reproduction is in `cdc-verification.md`. CDC retrospective and final planning delivery remain separately owned; no independent acceptance is claimed by this report. |
| A09 | CDC reports FF delivery and exact readback to source release and Book main. Source CI run50004838050 initially failed an unchanged kernel-only shared-output test; five sibling jobs passed, and all7 add controls inside the failed publishing job also passed. Three local parallel replays did not reproduce it; unchanged failed-job retry attempt2 succeeded. Book run50004851966 build/deploy/rolling succeeded. See CDC delivery receipts for exact scope. |
| A10 | **Open.** Canonical planning publication and exact remote readback remain CDC-owned. S02 waits for this endpoint. |

## Supporting evidence

`artifacts/baseline-and-residual.md` retains the baseline, exact compact JSON
witness, source cause and P08 receiving boundary. `artifacts/cc-evidence.md`
contains the pre-edit intake/readback, checkpoint, commands, actual failures,
corrections and author proof. `cdc-verification.md` records independent review,
rebase, reproduced gates and subsequent delivery evidence. The slice ledger
and plan retain the original acceptance criteria.

Author source outputs under `target/p12-a02/s01/cc01/` include `fresh.log`,
`focused.log`, `focused-network.log`, `focused-network-02.log`, `check.log`,
`check-02.log`, `check-03.log`, `publishing-tests.log`, `cited.log`,
`jsr-kind.log` and `jsr-probe/`. The first focused run encountered sandbox DNS
denial, the second exposed an incorrect expected diagnostic, and the third
passed. The first full check hit the stale compiler guard; a real release
recompile resolved it. No guard or snapshot was bypassed.

Author Book outputs under the same relative `cc01/` include `fences.log`,
`fences-02.log`, `fences-03.log`, `tools.log`, `render.log`, `render-02.log`,
`render-03.log`, complete `book-initial/`, `book/`, `book-03/` formats,
`cli.epub.html`, `structure.epub.html`, `example-new.log`, `example-repeat.log`,
`example-run.log`, `example-failure.log`, `example-member-run.log` and
`book-example/` with add logs and actual project. The first fence command had
the wrong cwd; corrected runs passed. The native docs route used its
config-parent doctest path despite `--out-dir`. The first two literal render
commands reused `book/`, with the first complete render moved to `book-initial/`.
This was a preservation-process violation. Both original formats and logs
remain, and `book-03/` was checked absent before the corrected render. The
existing Mermaid version warning remains visible.

CDC reproduction outputs are in each tree's `target/p12-a02/s01/cdc-rebased01/`.
They include full source and package logs, serialized Book fences and generated
copies, tool and render logs, actual consumer and failure controls, and JSR
kind evidence. The raw source CI failure job154139645552 is retained by CDC.
Book rolling asset894684852 was updated at 07:55:07Z with SHA256
`c5c35826e979d012e4d363609efe143ec83e6e98dfbfb1eb82a7e54fb4b57554`.
See CDC's record for independent limits and remote readback.

## Bubble-up

The valid compact JSON witness remains an independent text-splice defect.
P08 AD-SP01/D-2612-ACSP has a concrete prepared receiving/reentry record and
remains open. The one-line input is accepted before the rewrite corrupts it.
The unrelated-settings and parent/member preservation controls remain binding.
No universal add-editor, cold-cache, cross-platform or native-onboarding claim
follows from this slice. CDC owns the CI failure observation and any further
receiving action. No semantic refinement was needed for this author return.
