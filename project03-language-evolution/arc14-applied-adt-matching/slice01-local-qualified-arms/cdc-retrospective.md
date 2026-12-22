# Slice 01 CDC retrospective

## Outcome and scope

Independent CDC context: Sol 6.1/high, assigned by the Operator through the
coordinator. This retrospective covers the private Slice 01 implementation,
review/correction cycle, paired Book lesson, and authorized temporary browser
budget amendment. It is a learning record, not implementation acceptance.

Slice 01 delivers local qualified applied arms, preserves explicit returns and
Public/browser tails, admits the native tail, and statically checks the selected
payload at the agreed local sinks. Book §§10.3/10.8 teach the same distinction
between zero, absence and a failed reading. The private close does not promote
source, approve Slice 02, publish packages, or close Arc14.

The exact accepted pair and final budget run belong in `cdc-verification.md`
and the [verification receipt](artifacts/verification-receipt.md). Earlier
findings remain in the [corrective checkpoint](artifacts/corrective-gates.md)
and the preserved initial and iteration02 prompts. This record uses that
bounded evidence and this review context's actual compiler/runtime checks;
it does not infer contributor effort, unread instructions or model limitations.

The final compiler is `b6f4a512d730f91c4ab7049bf8dfa5bf4c29aca9`, paired
with Book `08118b458ec1de3945dfab12214e896e5fba1a2c`. This context reran
the official pinned size gate after inspecting the threshold/docs-only diff:
99,803 gzip bytes, exit zero under the explicitly approved 100,352-byte cap.

## What helped

- The migration census identified accepted explicit-return and tail witnesses
  before enforcement. Keeping the actual `14` output as an oracle prevented
  repairs from replacing a working program with an easier example.
- Independent counterexamples ran through the real native, Public and browser
  compilers and Deno. They distinguished a static guarantee from a checked
  runtime assertion and exposed wrong output in stripped native emission.
- Book review executed the exact lesson. This caught both a missing parenthesis
  that moved calls into a function and a proposed parameter-only repair that
  still violated the return annotation. The final five-line output was verified
  across the three compiler routes.
- Source, embedded, workspace and staged hashes made the reviewed candidate
  explicit. When the working source changed or a concurrent build removed the
  binary, the review reported that limit instead of extending a stale verdict.
- The size gate remained held while correctness repairs continued. The
  Operator made the temporary 98 KiB decision with an actual 99,803-byte result
  available; the implementation did not silently amend its own acceptance gate.

## Difficulties and interpretation

The first integrated suite was positive evidence, but it did not establish the
whole boundary. Additional independent specimens found arithmetic treated as
non-NaN numeric evidence, sparse invalidated argument vectors passing equality,
ordinary primitive-call checks escaping the new scope, raw-spelling treatment
of a shadowed match, and premature applied-result admission. These were
confirmed with real compilers, not inferred from the test count.

Call-boundary repair needed several distinct compositions: an earlier argument
could write a later argument; a later argument could mutate an already evaluated
value before callee entry; a selected-arm traversal used a second checking path;
and a previous safe call could mask a later unsafe use. Deferred untyped callers
needed a further conservative check. The common lesson is that the fact needed
at callee entry belongs to each call occurrence, after all sibling evaluation,
rather than to an annotation or a function with one known safe caller.

The original assignment already named occurrence identity, current payload
facts and invalidation. CDC's preparation still did not supply all these
worked compositions initially. The implementation also duplicated direct-call
checking across traversals. Those are plausible contributors to the corrections,
not proof that a longer prompt or any particular model would have avoided them.
The final shared Public boundary checker closed the separately reproduced arm
path; this supports a local repair conclusion, not a general process claim.

The Book's original compile-fail checks established rejection without checking
which diagnostic caused it. Likewise, a positive compile alone missed the
misplaced calls. Exact runtime output and the intended negative reason supplied
discriminating evidence that the generic fence pass could not provide alone.

## Recommendations and follow-through

1. For the next approved slice, CDC should supply a compact boundary matrix
   spanning both argument orders, an inner arm, aliases, one safe then unsafe
   caller, and deferred forwarding. Keep the implementation's existing real
   witnesses and add only cases that distinguish a new guarantee. A later
   review should check whether the same omitted composition recurs; this is
   not a claim of demonstrated efficiency improvement.
2. Preserve the shared call-boundary checker and current-environment semantics.
   When a new syntax position is admitted, its owner should show that it reaches
   the same checking path and exercise one adversarial transfer through it.
   Nested/guard work remains subject to Slice 02 approval.
3. For runnable lessons, compare exact output and the intended negative reason,
   and execute the proposed repair itself. The final Book correction adopted
   this approach and produced the documented output; broader effectiveness is
   unmeasured.
4. Keep candidate identities and evidence strength explicit. Full-suite and
   package replay results from the coordinator must remain distinguishable
   from checks executed by this independent context. This practice already
   prevented stale staged output from being treated as current-source evidence.
5. The temporary budget needs its recorded follow-up audit before a longer-term
   cap is inferred. Root/Operator owns that routing. The approval here applies
   to Slice 01 and does not authorize future growth or another slice.

The prior recommendations to preserve the accepted return witnesses, separate
owner/application/current-field facts, and consolidate direct-call proof were
adopted and tested within this slice. No framework change or comparative trial
is enacted by this retrospective. At the next approved close, revisit whether
the boundary matrix and exact lesson oracles caught the anticipated failures.
