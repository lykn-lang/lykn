# S02b independent observations

Base: clean 6f6a68bb. First native repair only; later LS-04/05/06 stay open.
CC's initial array red and nested-do restoration failure are retained in its
[record](cc-execution.md). Candidate a08fe1c0 passed 69 module tests and lead full
2,453 Rust / 70 groups, 1,973 suite / 121 steps, 501 docs, pinned 114,686 and a
clean 500-entry packet.
It is superseded, not accepted, because stronger scope controls regress.

CDC independently reproduced missing trusted membership after let without
source edits/Cargo. Fixtures target/p21-cdc/s02b/trusted-{shadow,other}.lykn use
higher-order Parcel and appended MutableControlMarker. Selecting native profile
frozen-outer-v2 on that marker matches analyze_mutable (Parcel remains mutable).
Baseline CLI 134c6364 accepts both. Shadow CLI 094c262a rejects shadow with unproved
generic subject/fallback diagnostic, but accepts distinct-other: exits 0/1 and 0/0.
The fixtures have no TDZ. Frozen-owner applied_observation masks this regression.

Lead added mutable do/object and ordered-return witnesses. Ordered grouped bind
also retained unsafe `40tea`, while post-scope positives overrejected. Correction 1
is explicitly authorized: complete lexical/temporary trust state, shared ordered /
normal do restoration, all grouped sites (including scalar siblings/scalar-only),
and real effect preservation. Mixed/scalar group positives must give 42; inverse
outer tea / inner 2 must reject. No wider machinery or later signature/result work.

Same-name initializer remains analysis/TDZ control only; runtime ReferenceError
must survive. Guide 06 ID-12 reconciliation stays LS-06. New correction is under
review; no row closes from the superseded green gate.

## Correction 1 rejected; correction 2 independently verified

Candidate `92d061f6` passed 73 module tests and the lead's full gate but is
superseded. CDC independently reproduced the frozen-formal regression with
`target/p21-cdc/s02b/frozen-effect.lykn`: baseline CLI `134c6364` accepts;
the earlier candidates reject the outer match as unproved after a shadowed
scope performs an opaque effect. Distinct-name and let controls remain
accepted. The scalar/function-only restoration policy lost a frozen
application that the existing invalidation policy preserves.

The stronger frozen-shell control exposed unsound admission too:
`target/p21-lead/wrappers/child.lykn`, using profile `frozen-outer-v2` and
owner `Crate`, rejects on baseline with the selected-match evidence
diagnostic. Candidate 92 instead compiles; its stripped output prints
`changed`. CDC independently reproduced both observations. Discarding a hidden
wrapper had also discarded the provenance needed to reject its mutated child.
Scalar and untouched controls require 11 and 7.

Correction 2, authorized in [iteration 2](../cc-prompt-iteration02.md), applies
`clear_invalidated_facts` to saved outer flow, restores executed flow, unions
invalidated paths from both flows, then overlays only hidden names. Normal and
ordered do exits share this rule. Let and temporary-return saves retain lexical
trust. Source review found no separate stability policy or whole-flow revival
at do exit. Existing binding-site traversal excludes keys/discards and captures
all grouped siblings affected by the ordered pass.

Frozen source SHA-256:
`c893cb007336d4396ea924362f9977757235e1804ff8f09a9cd55ecaf9f628df`.
Fresh lead CLI SHA-256:
`14b964ff081e251a298ab3abd28b30d49ccf33600de959b9ecb395c6d0dcd280`.
CDC confirmed both before replay. CC's 75/75 module receipt and correction
test failures remain in [its record](cc-execution.md).

CDC's independently authored Lykn harness at
`target/p21-cdc/s02b/verify.lykn` passed **62/62** native checked/stripped
observations; JSON receipts and log are alongside it. Coverage includes
array/object/nested/rest shadows with intended construction diagnostics;
key/alias/discard exclusions; outer restoration; mixed/scalar grouped inverses;
mutable higher-order trust; ordered returns; four frozen effect controls;
frozen-shell child diagnostic and 11/7 positives; and three mutable
opaque/discard negatives with the intended unproved-subject diagnostic.
Positive compiled outputs actually executed with Deno. This is a focused
native claim, not new Public/browser coverage.

CDC tooling failures remain visible: an early profile compile used unsupported
`-o`, followed by an attempted run of its absent output. Compilation through
stdout then produced the witness. The expanded replay initially expected a
construction diagnostic for mutable negatives, but all six correctly rejected
with the unproved-subject diagnostic. Failed JSON/log are retained as
`receipts-strict-diagnostic-failed.json` and
`verify-strict-diagnostic-failed.log`; the corrected harness asserts that exact
diagnostic. Scratch harness compilation emitted unused-binding warnings.
CDC made no product edits.

## Accepted first increment

Lead committed `4d6dcb27cd58d5c72781bbd1d221b54d56f67768` after its full gate:
2,459 Rust tests / 70 groups, 1,973 suite / 121 steps, 501 docs, post-HEAD
66-document citation and hash checks, and verified packet replay. See
[lead receipt](../../artifacts/s02b-native-lexical.md) for denominators and
retained differences. Browser size remains 114,686 gzip.

LS-01 through LS-03 are met for this bounded native repair. LS-04 through
LS-06, including teaching and Guide 06 ID-12, remain open. S02b and S02 remain
open. No further product work is authorized by this acceptance.
