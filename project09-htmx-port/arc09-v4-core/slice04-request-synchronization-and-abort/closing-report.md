# S04 closing report — author-proposed completion

S04 has author-proposed all eight S4 rows done, pending whole-slice CRC acceptance and CDC close. This report does not close a row or claim slice, release, or Arc09 acceptance. Source and docs are committed on `codex/project09-arc09-core`. No source propagation, push, or release occurred.

## Candidate and exact current boundary

- Product runtime stays frozen at `8edc648ff7e5cd96415bf9278939ee06696bd52c`.
- Queue/resource and timing fixture code is committed at `82edfaa62f83ed2628c7acfd32b8ab8ba98d2bdc`.
- The two source-doc replacements and CRC-cleared wording are committed at `2ab251bfe6dae0bb24b2401edfd5d96bd8cf1b76` (tree `63458c19e69209ab53d9730fe287a49d91c9ceff`). That commit changes only `lib/htmx/README.md` and `lib/htmx/UPSTREAM.md`. Their hashes are README `c71f8693b5d586523421a664f1075b42f784500023699c82dc5cea0e07bf1bb6` and UPSTREAM `f78123193e2966d901040c0cd6f05d24b2f18dd322a75285af24328093d01994`.
- The exact82 candidate passed `make check` with exit0 (1784 tests, 486 documentation examples, 15 skipped). Locks and compiler were unchanged. The docs-updated exact candidate `2ab251bfe6dae0bb24b2401edfd5d96bd8cf1b76` also passed `make check` with exit0: 1784 tests/94 steps/0 failures, 486 docs/0 failures/15 skips, citation/build/source-lint gates all exit0. The tree stayed `63458c19e69209ab53d9730fe287a49d91c9ceff`, worktree clean, locks unchanged and compiler SHA `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5` unchanged. Retained evidence is `artifacts/final-source-gate.md` and `artifacts/make-2ab2-evidence.tar.gz` (SHA256 `5a2320f66c1a388196b93813594111f1e83aa5d00fc148f3324c92ac76dbc51c`). Raw stdout SHA256 is `51e2f0d1efeca1041a94083e3fd0eb06354202902c7a4216310c5d5ca08facae`. Raw stderr SHA256 is `93f4516068c44aa9120d29f1ebcaa6cf491e3a19d106d57fa47fbf03cbef60a9`.
- Each of the 15 timing profiles passed in all four modes, each mode passed distinct CRC review, and all owned servers stopped with exit130 and inventories unchanged. The canonical `artifacts/timing-four-mode-checkpoint.md` records the primary/native roots, source-derived reader reconciliation, exact hashes and evidence limits. This report does not replace those records.
- Timing mode primaries and all four distinct CRC passes are inventoried in `artifacts/timing-four-mode-checkpoint.md` and its retained evidence archives.
- The offline staged inventory has 17 physical entries, including a hidden build stamp. Its `README.md` is the repository root README, not `lib/htmx/README.md`. `lib/htmx/UPSTREAM.md` is source documentation. Do not infer artifact integrity from the stamp or say these source docs were included in that staged package.

## Evidence map by requirement row

| Row | Author's proposed evidence | Independent acceptance still required |
| --- | --- | --- |
| S4-RF01 — production queue strategies and stale continuation | Real production queue factory units and seven native queue profiles in all four modes. Distinct reconciliation is recorded in `artifacts/queue-and-esm-complete-checkpoint.md`. The four timing modes add 15 actual profiles each. | Whole-slice CRC assessment of the retained production source/emission/oracles and CDC close. |
| S4-RF02 — shared/inherited owner and literal abort-listener lifecycle | Queue owner/resource and actual abort/cleanup cases were exercised. Q7 observed one filtered B abort-listener record per ordinary issuance. Structural single-allocation/source-marker evidence and reattached-A dispatch not aborting B are separate. | This is not pairwise browser function-reference equality. Reprocess/force remains S05. Shared-selector variants remain S10. Preserve upstream retained array entries versus candidate cleanup behavior as mode-qualified. |
| S4-RF03 — admission, confirmation, and drop | All 15 timing profiles passed in four modes, including issue/drop, async guest, config-null, native accept/dismiss. The docs distinguish skipping fallback from resolving the callback promise. Cancelling plus a callback skips fallback, while an uncancelled `dropRequest` still resolves false as the guest/native fallback runs. | Whole-slice CRC and CDC close. No broad guest/security claim. |
| S4-RF04 — timeout/default/parser/handle | Four-mode timing profiles cover null/default, explicit number, zero, parser-rejected strings, milliseconds and cleared seconds. Source docs distinguish `request.timeout` from the retained native `requestTimeout` handle. | No exact-500ms, all-input parser, or public `timeout()` API claim. Full source/native reconciliation remains part of CRC. |
| S4-RF05 — independent resources | Queue profiles cover overlapping shared indicators/controls, replacement ownership, and release. Source docs describe owner-held resources and `keepIndicators` boundary. | Do not expose private `rc`/`dc` counters as public API. Full whole-row/owner review remains open. |
| S4-RF06 — abort, Fetch, body errors, finally | Real timed-out held requests, actual native error/signal observations, late-response behavior, and a real response-body read failure were included in the bounded queue/timing evidence. Source docs distinguish a pre-response Fetch rejection from a post-header body-read failure. | No TCP disconnect inference, universal error normalization/name, or complete network-failure coverage. Final CRC remains open. |
| S4-RF07 — docs, package, regressions, final gate | Four prior ESM/classic regression groups, cold-consumer/package evidence, original finite response consumer, CRC-reviewed docs, and exact `2ab251b` make check are retained in the checkpoint and gate archive. | Whole-slice CRC and CDC close. Retain exact package/readme boundary and no release/integration claim. |
| S4-RF08 — complete independent accounting | The 101-declaration ownership projection and named S05–S10/S09/SSE owners are retained in the queue checkpoint and plan. No new structural/API owner was identified by this docs work. | Distinct CRC must complete the whole-slice evidence/accounting review before CDC closure/retrospective and Arc bubble-up. |

All eight S4 RF are author-proposed-done pending distinct whole-slice CRC acceptance and CDC close. All ten Arc09 composition rows remain OPEN. The 101 declarations are a static source projection, not 101 executed tests. The previous finite-SSE fixture is a finite original-vendor consumer, not persistent Lykn SSE. The selected extension API remains a four-field cut. The wider APIs, trigger/config/style/history/security/Arc04 boundaries retain their recorded owners.

## Bubble-up to the arc

**Component delivery.** S04 delivered a usable component at the bounded
scope exercised here: the source queue/resource/request-finally path, the
selected confirmation and timeout/error path, and real native fixtures across
all four runtime/delivery modes. Prior request, response and package regression
groups also remain available as bounded evidence. That is useful component
delivery, not full Arc09 composition. S04 remains OPEN until whole-slice CRC
acceptance and CDC's close.

**Plan impact.** No new slice or structural
owner emerged. The established later owners remain relevant: S05 owns
reprocess/force behavior with the retained abort marker, S09 owns the
unmatched-selector warning, malformed Boolean/object timeout inputs, broader
guest/security/API and diagnostic scope, S10 owns shared-selector variants,
and Arc04 owns persistent SSE. Keep these cross-references. Do not pull them
into S04 or imply they are complete.

**Evidence and scope retained.** The source projection of 101
declarations is not 101 executed tests, and the existing 1846/88/128/23/internal
15/public15 ownership counts do not disappear. Keep the exact bounded test
denominators, initial failures and corrected attempts in their existing
artifacts. Keep the physical staged17-entry count distinct from the package
README source: it contains the repository root README, not
`lib/htmx/README.md`. `UPSTREAM.md` remains source documentation. The
source82 full gate does not stand for a later docs tree. The passing exact
`2ab251b` gate is the docs-updated result, with raw hashes retained above.

## Existing evidence inventory

- `artifacts/queue-and-esm-complete-checkpoint.md`: four-mode queue matrix, four prior ESM regressions, 17-entry physical package inventory, exact82 check and specific evidence limits.
- `artifacts/sync-121-upstream-esm-checkpoint.md`: initial queue graph, complete first-mode source/raw cutoffs and applicable hashes.
- `artifacts/sync-121-author.md`, `artifacts/sync-121-final-crc.md`, and `artifacts/sync-918-backend-crc.md`: queue fixture corrections and independent source/backend evidence.
- `artifacts/delivery-and-classic-checkpoint.md`, `artifacts/response-classic-checkpoint.md`, and `artifacts/controls-classic-checkpoint.md`: prior IIFE/package and bounded classic regression evidence with distinct limits.
- `artifacts/timing-four-mode-checkpoint.md` and its timing evidence archives: current timing actions, primaries, guards and stopped-root evidence. CDC owns canonical artifact disposition.
- The retained `final-source-gate.md` receipt and `make-2ab2-evidence.tar.gz` archive record the exact-tree gate and raw evidence. `make check` at `2ab251b` exited0 with 1784 tests/94 steps, 486 docs and 15 skips. This is author evidence for RF07, pending independent whole-slice CRC acceptance.
- `artifacts/phasea-checkpoint.md`, `artifacts/phaseb-production-author.md`, and `artifacts/phaseb-production-crc.md`: source-only review history and its boundaries. Do not upgrade them into native acceptance.

The complete run evidence remains in its existing raw archives and reports. This summary does not replace their denominators, failure history, or mode-specific distinctions.
