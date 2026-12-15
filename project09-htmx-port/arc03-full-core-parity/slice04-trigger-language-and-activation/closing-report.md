# S04 closing report (draft; not a closure)

**Disposition: proposed review handoff only.** This report records the final
currently authorized evidence and the remaining acceptance work. It does not
close the slice or any ledger row. The assigned reviewer and CDC have not yet
issued full S04 acceptance. Timed S11 work remains gated on that acceptance.

## Candidate and scope

The final source candidate is `8015ca734ecbdfa50f33d17c2c05186b6cf95a9b` on
`codex/project09-arc03-core-parity-s04-verified`, in the assigned
`.worktrees/project09-arc03-core` source worktree. The earlier C/D pin
`8c2f557a01ec3eea1130afedd3440a1e08627427` was not used in a browser. The
one-line fixture-only follow-up at `8015` restores the original outer-then-other
DOM order for selector case1196. It does not change product runtime or package
inputs. The assigned `lib/htmx/README.md` was revised to state the implemented
ordinary trigger/filter/from/target/consume/changed/once/cache scope and to
leave timed delivery and other unimplemented policies explicit.

The final source worktree was clean at `8015`. Product runtime remains at its
S04 implementation snapshot; all generated build, dist and browser outputs are
compiler-produced and were not hand-edited. The exact final C/D fixture hashes,
full HTTP graph hashes, package contents, manifest consumer, no-import control,
and genuine classic IIFE are recorded in
[`artifacts/root-ui-receipts.md`](artifacts/root-ui-receipts.md) and
[`artifacts/reproduction.md`](artifacts/reproduction.md).

## Evidence disposition

Groups A and B have distinct independent bounded acceptance recorded in the
root receipt and reviewer report. Group C has a real, reproducible fixture
oracle mismatch; group D's bounded page passed. Earlier S04 packets supply
additional source-specific evidence, and exact final package and stock gates
passed. Those results do not substitute for the full source-to-assertion
review.

| Group | Recorded result | Proposed disposition |
| --- | --- | --- |
| Original A: once, form/default activation and trigger emission | 39/39 per upstream, ESM and classic; exact checks, response history and receiver reads agree. | Retain as independently accepted bounded evidence; TR rows remain open. |
| Original B: twelve filters | 152/152 per mode; rejected and accepted phases, actual event/configRequest and wire evidence agree. | Retain as independently accepted bounded evidence; TR rows remain open. |
| Original C: from, selectors, targets, consume and ownership | 122/126 per mode. The same four declaration721 initial-DOM rows fail in each mode; all other rows pass. | Preserve the raw failures. No oracle repair or replay is authorized in this record. CDC must decide their disposition. |
| Original D: `hx-disinherit.js:84` | 12/12 per mode for the original child-click topology and isolated text assertion. | Retain as bounded evidence; TR rows remain open. |
| Final source gates and package | Exact no-dist suite: 1,662 tests/76 steps, exit 0. Exact `make check`: same suite plus 482 documentation checks, build and lint, exit 0. Real staged package/manifest consumer, no-import control and genuine IIFE passed. | Applicable to exact `8015`; retain as gate evidence, not behavioral row acceptance. |
| Previously accepted same-byte case111 scope | Required original37 semantics and held-body/origin/release/completion behavior accepted under the recorded Operator decision. Raw ESM39/42 and classic40/42 remain failures with the early-XHR timing diagnostics preserved. | Keep the exact scoped acceptance and raw diagnostic failures distinct; do not claim 42/42. |

For C, the four failed IDs per mode are `TR04-source-assertion-target-721-`
followed by `body-target-negative-initial-dom`,
`owner-target-negative-initial-dom`, `wrong-child-target-negative-initial-dom`,
and `accepted-target-initial-dom`. The fixture expected `Not Called`; actual
and pinned-source initial text is `Requests: 0`. The three negative stages
remain at zero attempts and zero receiver count. The positive matching child
then yields one request and `Requests: 1`. This is an oracle mismatch, not
evidence of a product mismatch. The minimum proposed correction is four
fixture expectations from `Not Called` to `Requests: 0`; it is text-only here,
not applied, authorized, or rerun.

## Ledger proposal

The current evidence supports keeping all six status fields **open** pending
the final independent full-scope review and CDC disposition. This draft makes
no acceptance decision:

| Ledger row | Proposed status | Remaining acceptance question |
| --- | --- | --- |
| TR-01 | open | Confirm all parser/default/cache source assertions and preserve the S09 private-method boundary. |
| TR-02 | open | Reconcile all filter source assertions, error payloads, fallback behavior and exact DOM phases. |
| TR-03 | open | Reconcile from/target/consume lifecycle and all native cancellation evidence, including the raw721 oracle mismatch. |
| TR-04 | open | Reconcile changed/once histories, canonical state, cleanup/reprocess and wildcard cases against every source assertion. |
| TR-05 | open | Reconcile all 15 shared activation records, retained S09 value API boundary, and exact request-order evidence. |
| TR-06 | open | Complete literal 45+15 map, source-to-receipt assertion walk, affected S01–S03 applicability, exact gates and independent review. |

The per-record crosswalk is in `artifacts/reproduction.md`; root-owned
browser receipts remain in `artifacts/root-ui-receipts.md`; the independent
reviewer report remains in `artifacts/reviewer-report.md`. Crosswalk entries
marked bounded or partial must not be upgraded by aggregate counts. Exact
method calls not executed remain assigned to S09, and timed delivery remains
assigned to S11.

## Outstanding work before an actual close

1. CDC must disposition the four raw declaration721 fixture-oracle failures;
   this report grants no authority to edit or replay them.
2. The assigned independent reviewer must complete the literal 45+15
   assertion-level source-to-receipt review and state which rows, if any, meet
   their complete criteria. Preserve all earlier failures and adaptations.
3. Confirm current exact source gates, package and affected S01–S03 evidence
   remain applicable to the reviewed candidate. The recorded exact `8015`
   gates already pass; do not substitute earlier pins without documenting
   input identity.
4. Only after those decisions should the ledger status and slice plan be
   updated from `open` and S11's prerequisite reconsidered.

This report is deliberately a review handoff, not a claim of completion,
release readiness, integration authority, or permission to begin S11.
