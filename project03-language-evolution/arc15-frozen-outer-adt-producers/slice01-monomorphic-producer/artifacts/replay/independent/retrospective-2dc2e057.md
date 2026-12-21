# F1.1 independent review retrospective

This records the rejected 2dc2e057 checkpoint; final closure remains open.

Independent source review added useful pressure after a green prepared matrix.
The first 25 sources covered ordinary alias/shadow examples and all 250 route
checks passed. Reading the new permanent-fact storage suggested two smaller
lexical witnesses. Those reproduced both false rejection of an ordinary outer
object and loss of a required static rejection on a frozen outer object. Keep
both directions: testing only that known writes reject would miss the ordinary
object regression, and testing only writable shadows would miss lost evidence.

The defect illustrates a narrow design distinction. Writable-owner match
evidence may expire after escape; an actual frozen producer's outer capability
does not. But making that fact persistent through a shared raw-name map loses
lexical identity. Reuse authenticated binding identity and scope lifetime,
and check those two properties together. No change to shallow freeze semantics
or to the approved F1.1 boundary is required by the counterexamples.

Immutable copies of the executable and complete stage prevented concurrent
make-check builds from changing this experiment. Before/after fingerprints
matched all 164 files, so the failure cannot be attributed to mutable staging.
Preserve that practice for subsequent candidates and retain the failed pin's
raw evidence instead of overwriting it with the correction.

Same-process byte equality was a poor contamination criterion because generated
names can legitimately advance. The corrected protocol executes the actual
default/selected/default sequence and every default after rejected options.
Fresh processes separately prove deterministic default bytes and baseline
compatibility. The c11 self-control and candidate comparisons passed.

The strict/sloppy probes stayed on the real substrate: one real emitted writer,
actual ESM strict execution and actual Function-constructor sloppy execution.
Identical redefinition/prototype operations were positive controls, while
changed descriptor/prototype operations supplied the negative witnesses.
This avoided treating every successful reflective operation as evidence that
freezing failed.
