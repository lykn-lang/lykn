# Independent S03a research review

2026-12-20. CDC `/root/imm_cdc`, assigned Sol 6.1/high. **No material
blocker to the recommendation and paired private Book draft. Ready for
operator decision; no new default, ABI transition or S04 approval.**

Reviewed planning `84037f277eef38f6ddad411e4814ef09c550dbeb`, scoped to
this slice and the accepted S03/arc context; Book branch
`codex/p11-parametric-types-book` at
`719e5333223d941cbe5abcf1f49c22e3005cff6b`. Runtime is the real clean
release source state `c2fdff160fb5e300373de03630dc3b5181bb5b9a`, binary,
Deno and cache identified in [the independent preflight](artifacts/independent/replay.md).
CC authored the initial compatibility/alternatives research; Arbiter
integrated controls, recommendation and Book. CDC authored the separate
counterexample preflight and independently reviewed their integrated work.
No production repair was implemented by the verifier.

## IM-01 · representation and writes

Reproduced. Retain the independent preflight's six inputs, 24 check/compile
outcomes and 18 executions: runtime/compiler pins, inputs and dependencies
are unchanged and the integrated source matches that evidence. Freshly
replayed Arbiter's [20 inputs](artifacts/probe.lykn): 80 check/compile
outcomes and 60 ESM executions all exit zero. The resulting observations
are byte-identical to [the committed JSON](artifacts/observations.json).
Caught TypeErrors are expected outcomes, not skipped failures.

Freshly ran the four real suites named in [controls](artifacts/controls.md):
`public-adt-exports`, `public-adt-subject-evidence`, `qualified-adt-guards`,
`qualified-adt-pattern`; **29 passed, 0 failed**, including strict Public
and browser compiler exports. Inspected the actual export descriptor test
and Rust/Public emitter source. Qualified namespaces/singletons and owner/
tag metadata differ from writable payload slots and legacy-only values.
Checked and stripped behavior is reported separately and correctly.

## IM-02 · shallow guarantee and counterexamples

Reproduced. Fresh controls include field-only locking versus freezing,
reflection/deletion/extension, alias writes, object snapshots, Map internal
state, owner-losing `assoc`, valid reconstruction, bad values retained by
freezing, and an accessor installed on a real case before freezing.
The accessor returns 17 then 23 while frozen. The independent preflight
adds a genuinely imported writer, nested array and frozen Date controls.
Do not sum these overlapping populations as unique scenarios.

The recommendation correctly requires construction provenance, keeps static
and runtime claims distinct, and preserves conservative nested/opaque-effect
invalidation. Neither owner membership nor `Object:is-frozen` proves valid,
stable data fields on an arbitrary foreign value. No purity or covariance
follows. Constructor replacement changes identity and may share references.

## IM-03 · compatibility and migration

Reproduced the exact pinned `git grep -nE` selectors in
[migration](artifacts/migration.md#expanded-census): **41 lang matching
lines and 25 Book-parent matching lines**. Inspected the hits, the relevant
JS descriptor/alias/guard tests, accessor setup, and Chapter 14
`src/part3/chapter14/4-interop-spectrum.md:36`. Chapter 14 really overwrites
a qualified Reading before testing a later boundary; default freezing
would break that setup. Chapter 13's shipment is an ordinary object.
The census accurately discloses missed mutation forms and downstream users;
it establishes concrete breakpoints, not a complete consumer inventory.

The recommendation distinguishes field-only locking from nonextensibility,
records legacy/current/mixed producers, readonly declarations, versioned
producer capability, real installed clients, strict/sloppy behavior, both
compiler paths and measurement gates. Existing declaration source marks
brand/tag readonly while leaving payload slots writable. No new declaration
build, installed-client compatibility or benchmark result is claimed.
Receiving Project03 Arc04/06/10 and Project11 PA/PG criteria exist; naming
them is a handoff, not closure of their implementation obligations.

## IM-04 · Book source, execution and both renders

Read the complete 8d/8da lessons and the 8a/SUMMARY delta. The quantified
identity, contextual holes, rank-one versus rank-two contrast, exact callback
inputs, shared error slot, sequencing and fold explanations agree with the
accepted S03 design. Preview fences remain explicitly skipped. The four new
experiments teach current runtime behavior and separate primitive snapshots,
shared references, nominal reconstruction and foreign internal state.

Freshly ran the retained [reader](artifacts/read-fences.lykn) on the seven
pinned `8*-*.md` pages: **55 fences parsed**, nine runnable programs extracted.
Their bytes match the committed probes. All nine then executed in the three
real compiler routes in the replay above. This independently establishes
execution, beyond the doer-attested wrapper/doc check receipt.

Inspected the actual HTML and EPUB chapter documents, rank and diagnostic
examples, result blocks, diagrams and navigation destinations. A small
scratch Lykn comparison confirmed the full source of all five runnable
8d/8da fences is present, HTML-escaped, in both outputs. `unzip -tq` passed.
Rendered artifact SHA-256 values:

* HTML 8d: `64c8ace912232defd2bf9936a4de0655f85973e0535bc31160b5aa3f12f328c9`
* HTML 8da: `014c76db081cc5953db76370b6d70395cd3d549dd0b4276a512001ac2d844002`
* EPUB: `b4cd1c4c8843765fc59690a3f3aede188c3e92fbe81463f08d28bafd9007a55d`

This is rendered-content/archive inspection, not visual browser/device
pagination review. No viewer was used. The existing build-tool receipt is
doer-attested; CDC did not rerun the Rust tool tests or rebuild the book.
No unrelated whole-Book validation or publication is claimed.

## IM-05 · decision, scope and bubble-up

The independent-review component is complete. The explicit operator decision
remains pending: shallow frozen nominal cases versus locking only declared
fields, followed by a separately approved compatibility transition. The
existing ABI stays intact and S04 stays unopened. No feature implementation,
release version or publication is approved by this review.

Opening and reviewed ledgers both have five rows. IM-01–04 now have reproduced
research evidence; IM-05 must retain the pending decision gate. Before formal
slice closure, integrate this record and the retrospective, record the row
walk/status and arc bubble-up, and preserve that gate. No criterion may be
silently relabelled as an accepted language decision. The arc already places
S03a before S04; subsequent accepted decisions need their normal arc/receiving
updates before dependent work. The supporting-artifact inventory matches the
scoped planning diff and preserves original CC limitations and failed probes.

Nonblocking wording polish: 8d's “copies a customer” for `identity` could
say “returns the customer unchanged”, to avoid suggesting object cloning.
The neighboring reference experiment supplies the correct model.

At review cutoff, concurrent uncommitted Project11 routing/effects edits and
a subsequent controls note were being authored by Arbiter. This verdict is
strictly pinned to `84037f27`/`719e533`; it does not independently accept those
later edits. No canonical files, network, Python, mocks or commits were used.
