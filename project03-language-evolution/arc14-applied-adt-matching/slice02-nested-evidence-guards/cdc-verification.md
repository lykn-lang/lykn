# Independent Slice 02 verification

The assigned Sol 6.1/high CDC accepted the reviewed technical proof at
compiler `09e7f233` and Book `92919b4`. The observer used the exact
release binary `c4af77a8` and real staged Public expander `204babdb`.
No compiler or Book source was edited in the review lane.

The separate 27-source pre-correction candidate run reproduced 270
actual observations. Further controls exposed the named opaque failed
guard's stale native proof and then over-invalidation of a protected
native scalar. The final candidate passed 24 targeted native outcomes.
That included six frozen-Option positive gates, six ordinary stale
rejections, and twelve stale nested-reference rejections. Four real
staged Public/browser nested negatives also passed. The final generic,
monomorphic and product literal controls still reject. The depth-32
native check completed on the same generated input.

The technical acceptance preserves the guarded-direct-formal proof
limit in the [verification receipt](artifacts/verification-receipt.md).
Iteration 03 ended with the 98 KiB budget gate still open.

## Iteration 04 cap closure

Independent Sol 6.1/high CDC reviewed clean compiler
`36da0b1496e1ffd2024b519e9530421993cda201`. The complete change from
`09e7f233` affects the threshold in `scripts/bundle-size.js` and its
documentation. The bundle inputs, lockfile, configuration, historical
baseline selection and Book `92919b4` retain their verified identities.
Earlier reports retain attribution for the coordinator's full compiler,
package, Book and in-app browser checks.

The independent `make bundle-size-check` used Deno 2.7.7 and locked
esbuild 0.27.4. It exited 0 with the DD-37 baseline at 27,906 gzip bytes
and the candidate at 100,530. The approved 110,592-byte cap leaves
10,062 bytes of headroom. [Independent gate log](artifacts/cdc-size.log)

The close report accounts for all seven ledger rows and eleven durable
supporting artifacts. The independent review reconciled the earlier
technical evidence, the budget amendment, and the current gate. The
review accepts the private Slice 02 close. The arc records the temporary
cap, queued audit and inherited proof limits. Slice 03 retains its
planned scope and separate approval gate.
