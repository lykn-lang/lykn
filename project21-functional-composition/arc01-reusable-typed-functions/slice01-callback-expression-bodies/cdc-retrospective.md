# CDC retrospective — S01

Author: OpenAI Sol 6.1 High CDC. Scope: the initial callback-emitter assignment,
CC proposed-done, independent focused review and the lead's final full/citation
gate on clean source `f388e1494be9c30079b9d1a3f6e1eda2deccc0ed`. All five
slice rows are closed. This is process analysis, separate from acceptance.

The useful outcome is small and concrete: native callbacks now return object
values and object-led expression values in checked and stripped modes. The
same-writer design preserved lowering state while fixing both silent undefined
and parse failures. Independent native contexts/fold runs and the lead's
four-route replay support that outcome. The remaining arc typing/design work
was kept outside the repair.

## What helped

The lead's warning about consumable writer state turned the design away from
detached lookahead or double emission before implementation. The emitted-start
rule covered member, conditional and default starts without an expanding list
of S-expression cases. Exact returned-value oracles distinguished the silent
one-field defect from syntax-only success. Independent checked/stripped and
cross-route observations retained original failures and named intended deltas.

Live review caught avoidable fixture problems before final acceptance: an
external native-test include, vacuous self-equality, printer-dependent parity,
and the distinction between a returned closure and its invoked result. The
final source has semantic tests and no new helper framework or normalizer rule.

## Difficulties and limits

CDC's initial prompt/reading manifest was longer than this two-line emitter
change required. It resolved the engineering boundary but added intake latency.
The lead supplied later-slice guidance to make subsequent prompts narrower.
No comparative timing or model effectiveness claim follows from this one slice.

CC edited the implementation before tests despite the requested order. The
old binary and independent baseline runs preserved falsifiability; no source
reversion was needed. The first broad Rust run unnecessarily selected 1,490
tests before handling subprocess sandbox permissions. The lead's correctly
enabled control and CDC's focused escalated runs resolved that substrate.

The returned-closure fixture mistake appeared in both Rust and Lykn drafts.
CDC caught the remaining Lykn case after the lead had begun a provisional full
gate, so that gate required a stable rerun. This was a test-authoring/review
miss, not a production repair regression. Earlier message coordination could
have obtained a firmer source freeze before the expensive gate began.

## Recommendations and follow-through

For S02, CDC should use the lead's stored-signature design as the authoritative
bounded design attachment, with a short prompt spine and exact current-source
sections. Keep all ledger/reading and independent-proof obligations; reduce
repeated prose rather than omit constraints. The lead has already requested
this approach; S02 is not opened yet.

Before future multi-stage fixture checks, write down what each named binding
holds after every application: factory, returned callable or result. Assert the
intended call count/value before copying the pattern into a second test route.
This is a local test-review recommendation, not a new product contract.

Use focused tests with established process access first, then signal explicit
source/test freeze before the lead starts full gates. In-flight review comments
should be consolidated as initial-assignment feedback; preserve actual failures
and any post-freeze exception with the lead's authorization and rerun scope.

No framework policy change, additional agent role or new investigation is
proposed. Watch whether these local adjustments prevent redundant fixtures and
post-freeze test edits in S02; record the observed result at its close.
