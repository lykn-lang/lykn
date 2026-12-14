# Retained source edges for full core reconciliation

Source-only findings, 2026-12-14. These remain ordinary core obligations,
not waived behavior or native failures. Current inspected product is exact
4e5dee9c4c78dfa5f0a6136670dc9a52b289adc5; reference is upstream
fa978b24e75fb03c137bf2cdae4fef0e711cf8a1. All arc acceptance rows remain open.

## SE-01: raw fragment line-terminator predicate

Owner: existing arc ledger FC-04, Slice08 navigation/native link behavior;
FC-07 must reconcile the retained result at full arc close. Root explicitly
requested a real later owner rather than silently waiving this edge.

Pinned src/htmx.js shouldCancel2489–2509 uses /^#.+/ on the raw href and
cancels a wrapping link's default if that expression does not match. Current
lib/htmx/runtime.lykn is-native-cancel instead classifies null/empty/bare hash
and the first character. Ordinary fragments agree; a raw hash followed by a
line terminator can make the predicates differ because the regexp dot does
not match that character. This is a static predicate distinction only: no
browser discrepancy, navigation outcome or exploit proof has been observed.

At Slice08, use the actual pinned/current native anchor and raw attribute in
the real browser, record actual defaultPrevented/navigation and request state,
then reconcile through source-aligned behavior and independent evidence. Keep
the present ordinary S04 native controls moving; their existence does not
establish exhaustive raw-fragment policy equivalence.

## SE-02: absent target on a directly invoked listener

Owner: existing arc ledger FC-05, Slice09 actual internal/direct-listener-call
boundary; FC-07 retains explicit resolution. Distinct Luna source review found
this edge while checking the installed ordinary listener path.

Pinned addEventListener skips target matching when evt.target is falsy;
the current handler rejects a specified target if the Event target is not an
Element, including null. A normal actual DOM dispatch supplies a target, so
the reviewed assigned installed-listener cases do not observe this distinction.
Direct invocation of an exposed canonical listener is a separate potential
caller, not a native user event claim.

Reconcile that actual caller boundary in Slice09 with the genuine product
record/function and real native Event construction if required by the internal
contract. Do not fake an Event or mutate its readonly target to manufacture
native behavior. The existing reviewer-report.md records the source assessment;
no S04 native pass or complete internal-API equivalence follows from it.
