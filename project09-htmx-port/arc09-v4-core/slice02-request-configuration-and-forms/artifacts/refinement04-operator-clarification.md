# Refinement04 operator protocol clarification

2026-12-17. CDC disposition accepted by distinct CRC's
[exact independent review](refinement04-independent-review.md), SHA-256
`8216c2929d0e081c593d03a8a39a68bb9ebc15b9ba36e7a7847bdd6fcd8910c3`.
Read this with the unchanged [CC return/table](refinement04-cc-return.md)
and archive SHA2a7f92d0ae1ddc10ae2ad25893513221c588f88ecf82199bf2e9b9b02b376558.
It corrects packet expectations, without changing frozen source or any predicate.

## Governing execution order and actual acknowledgements

Use modes `upstream-esm`, `upstream-classic`, `candidate-esm`, `candidate-classic`
in that order. For EACH mode use one verified fresh process: exact served-asset
and zero-ingress guard, its complete default41-row table, then the same mode's
`prefix-meta`, `no-inheritance`, `append-order` profile pages, then archive and
stop the owned process. Only then start the next mode's process. Each profile
uses a fresh tab/runId and actual baseline; record prior global cutoff and
require the previous page settled. Do not run all four default packets first
or reset state between profiles. Default controls are not repeated on profiles.

Default setup rows6 (real File preparation) and37 (process twice) have no ACK.
Default row41's detached comparison DOES post a real ACK on success. Require
the actual200/matched acknowledgement and corresponding raw receipt; its
earlier painted `DETACHED SOURCE CHECK ACK` is insufficient.

Prefix-meta's one named action starts TWO real ACK paths:

1. Normal `prefix-meta-button` action ACK after its one actual GET, terminal
   request phases and cleanup. Require HTTP200, matched true, its exact runId
   and actual server sequence/cutoff.
2. Automatic `programmatic-detached-source-click` ACK after reading actual
   server counts, clicking the retained actual detached source, and reading
   unchanged counts again. No extra operator action or application request.
   Require HTTP200/matched true and the same runId, with the ordinary action
   ACK successfully handled first. Preserve both distinct source IDs, sequence
   records and before/after counters. Stop on either failure/missing receipt.

These callbacks have timer-registration order but no awaited first-ACK barrier;
the helper's250ms delay does not prove completion. Source alone cannot establish
the required server order. The native profile must demonstrate it; no retry,
suppression, inferred pass, state reset or fixture edit is permitted during a
run. If actual ordering fails, preserve the failure for a bounded review return.

| Scope | ACKs expected | Application entries/completions expected |
| --- | ---: | ---: |
| Default41 rows |39 |30 |
| Prefix-meta profile |2 |1 |
| No-inheritance profile |1 |1 |
| Append-order profile |1 |1 |
| Whole mode's process |43 |33 |

These are source-derived planned counts, not observed results. The expected
default finally-request count31 includes before-request cancellation; neither
config cancellation nor no-fetch guest/invalid paths adds a finally event.
Record actual phase data and explain any mismatch; totals cannot replace the
case-specific assertions or justify a pass. Profile deltas start at actual
recorded cutoffs, not assumed zero. All failures stop the affected mode and
preserve exact raw/primary records before orderly server stop.

## Readiness disposition

CRC independently checked all159 inventory entries and reviewed the actual
source/emission/case map. With this clarification recorded, the exact candidate
may proceed to its eight-path source commit, canonical full `make check` once,
actual build/dist/staged consumer/prescribed Deno classic and final served guard.
Earlier protocol evidence applies only to byte-identical reader/checker logic;
new literal maps and browser setup remain unrun until their actual native cells.
No extra broad protocol campaign is required. Root alone operates IAB after
final served readiness. This is not RF acceptance, a native pass, integration,
publication, or a new implementation refinement. Pass4/5 remains the current
returned correction; all8 RFs remain open.
