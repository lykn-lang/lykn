# Guide 07 property access correction

The original frozen candidate was
`dc61b304f70a27e88dc298b8c00c15d26414b81f` with tree
`c98d40bb178cd4f04c0747076af39b9f8bfccb8e`. The sole subsequent
source change is `docs/guides/07-async-concurrency.md`, identified in
`guide07-correction-sha256.txt`.

The guide's `some-> opts :signal :aborted` compiled to calls on
`signal` and `aborted`. With ordinary property-shaped options the
original example failed at runtime with `TypeError: t__gensym0.signal
is not a function`. The corrected example uses
`(and opts:signal opts:signal:aborted)` and compiles to
`opts.signal && opts.signal.aborted`. It executes to `[2,3]` with a
non-aborted signal and `[4]` with no signal. Both actual source and
emitted output are included in the respective runtime logs.

The original full gate remains evidence for the original candidate.
Root owns the correction commit and the committed-candidate gates.
