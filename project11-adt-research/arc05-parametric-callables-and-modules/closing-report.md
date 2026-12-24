# Arc05 · Generic callables and module interfaces

Closed privately on 2026-12-23. All seven [ledger criteria](ledger.md)
and Project11 AD-08 pass for the current graph on compiler `c69dbae3`
and Book `34fc767`. Luna 6 High CC and Sol 6.1 High CDC worked
independently. The [row review](cdc-verification.md) records the source,
companion, teaching and budget gates. The [packets](artifacts/acceptance/README.md)
include the original failures, replay commands and CDC verdict.

The [promoted release](../../project03-language-evolution/arc20-immutable-adt-default/promotion.md)
already provides generic callbacks and verified module composition.
The remaining gap was a missing fallback on unproved values. The local
correction separates three questions. Which family does this pattern
test? Do we know the subject belongs to it? Are its fields still safe
to use at the inferred types? A frozen outer case can survive sharing
while the last answer changes.

The final independent replay recorded zero mismatches across 378
observations. The full native library rerun passed 1,486 tests after
the sandbox denied Deno child processes on the first attempt.
The two independent Public sets passed 51 and 32 tests. These sets
overlap other checks. They are not a combined count of unique tests.
The coordinator verified both archive hashes, extracted the packets,
rebuilt the independent verifier and reproduced the verdict and all
16 reader outcomes. See the [review lessons](cdc-retrospective.md).

**Integration remains separate.** The compiler correction is three
linear commits ahead of `438fdc2a`, the Book one ahead of `d805d824`.
Fetch again before promotion. No changes to release, deployment or
package publication are implied by this close.

The next consumer is [Arc06](../arc06-option-result-and-propagation/arc-plan.md).
Keep the [ordinary try issue](../../backlog/discoveries.md) D-2612-TEXP
visible alongside its propagation design. General non-parametric
coverage and the distinct EPUB heading issue remain separate.
