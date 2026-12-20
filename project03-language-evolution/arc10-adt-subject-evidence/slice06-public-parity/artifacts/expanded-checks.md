# Public comparison after the original census

The [original baseline](preflight.md) stays frozen. Add these three independently observable cases to the review.

1. [New challenges](challenge.json) include dictionary-key names, uninvoked captures, repeated compile calls, re-exposed singletons and macro placement. The [independent preflight](independent/preflight.md) records native decisions and real Public executions.
2. [Value macros](macro-values.json) exercise a macro that supplies only the value in either the initializer or the match. The initial draft missed all four genuine obligations. [The driver](macro-origin.lykn) uses a foreign object and complete match as passing comparisons. A preliminary quasiquoted keyword-object control reproduced the separate D-2612-QKEY limitation.
3. [Observation and guard controls](rows.json) distinguish loss of proof from an arm failing to cover an entire case. An unguarded safe field read is different from an unknown property read. A literal-true guard does not cover its row. An effectful guard can defeat the local proof before diagnostics. See the [native driver](row-evidence.lykn).

Compile [the page input builder](browser-population.lykn) and give it decisions.json, arrays.json, challenge.json, macro-values.json and the destination, in order. The 584-item result has SHA-256 `47be38ef6d1e464653ca2b73e2927b5ed3c0806734c217e7799b27b58a530f8d`. It contains 260 expected Public successes, 317 missing-sibling diagnostics and seven owner diagnostics. Compare the separate eight row controls with four successes and four missing-sibling diagnostics. Compare [accepted emissions](emission.lykn) byte for byte with the S05 baseline and retain the independent non-strict control.

## Cost of a shared binding

The [short repeated-join probe](shared-joins.lykn) uses the same previous binding in both alternatives of each choice. A draft recursively revisited the same initializer. At 12, 14 and 16 choices, the three observations were 13, 33 and 96 ms. Caching the resolved binding facts brought the same observations to 7, 8 and 8 ms in a later draft. Timings are illustrative local measurements, not performance guarantees. Separately verify that the origins of an open result remain available for invalidation.

The same choice chain can occur inside one lexical group. [Matching inside the group](let-joins.lykn) took [11, 12 and 11 ms](refchecks/let-nine.json) at depths 12, 14 and 16. [Returning the final binding](let-return-joins.lykn) took [16, 34 and 104 ms](refchecks/let-return-nine.json) on that very same draft. Check both paths and inspect the implementation for repeated traversal of completed bindings.

## Review challenges

The [independent draft review](independent/early-static-review.md) led to [eight further decisions](refchecks/extra.json) outside the page population. Run [the native comparison](provenance.lykn) with the absolute CLI path and a scratch copy of the refchecks directory. The captured JSON digest is `819c6033374b044cd2066e02a9720770887aec0cbe9535cf8110c0bddd7c3f78`.

* Ordinary functions named `block` and `not` supply neither sequencing evidence nor an escape exemption. A nested qualified singleton under a lowercase alias remains refutable. The native sample accepts it under the observation rule. A guarded foreign owner still conflicts with the subject, even with an unconditional fallback.
* When one alternative sends `x` away and returns a fresh value while its sibling returns `x`, either result is still proved. The native compiler reports the missing sibling for both the direct and nested choices. When the escaping path itself returns `x`, the proof no longer holds. Both same-path variants compile.
* The original draft compared an effect occurrence with a sliced argument array that could never be found in the source tree. Tracing the subject occurrence and following the corresponding incoming alternative instead restored four missing diagnostics in the 584-program replay without disturbing the other 580. This interim observation does not attest the final candidate.

Use [the review population builder](review-population.lykn) with the 584-program JSON, [row controls](rows.json), [review cases](refchecks/extra.json) and a fresh output path. It preserves order and adds a zero-based index because some suites use the same file name. SHA-256 `d628b820fb55e1b557b373fcadd070cf484c1d9e7eb7f8f01c13b64783df9789` covers 600 decisions. Expect 269 successes, 323 missing-case errors and eight owner errors on strict Public and the browser route.

## Final challenges

* A `let` before or after an inner function has its own scope. Its local name cannot shield a captured outer value. The [scope driver](scope-references.lykn) compares this with a parameter or declaration that really does shadow the outer name. [Eight native results](review/scope.json) include a quoted name and an ordinary object key.
* A later unsafe observation can prevent establishing the owner, even for an earlier foreign pattern. Only a literal boolean guard preserves this proof. The [observation driver](observation-order.lykn) and [five native results](review/observe.json) cover both cases plus the special prototype key. These observations do not remove the separate consistency check between qualified pattern owners.
* The [unproved chain](open-joins.lykn) isolates returning the same unknown result down both branches. The draft reached [10,774 ms at depth 12](review/v3-open.json) and stopped. Caching an absent proof for the completed binding reached [7 ms at depths 12 and 16](review/v4-open.json). The timings explain why successful-result caching alone was insufficient.

Give [the final input builder](final-browser-input.lykn) the 600-program JSON followed by the scope and observation results above and a destination. Digest `21d930c6b4982bca45f2b8a881866c1b11e18a13a4b90f17a5ff813db4809283` covers 613 decisions, comprising 278 successes, 327 missing-case errors and eight owner errors.

For the final 620 cases, [append the seven explicit transfer controls](accepted/abrupt/README.md) and compare with [the corrected delivery](accepted/extended-built.json).
