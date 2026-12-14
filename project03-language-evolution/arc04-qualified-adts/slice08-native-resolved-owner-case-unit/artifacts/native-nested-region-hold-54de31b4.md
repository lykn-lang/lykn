# Independent HOLD: iteration06 at54de31b4

**HOLD**, not acceptance, at `54de31b4bd6442c6fbba70f7d0f21a395893e0d9`,
tree `cb8e712f1aef68f7d54f89aaa320d8c47e508b0a`, sole parent published
`ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7`. Source/build lease was returned
clean immediately after the completed gate/pin check. Subsequent work used
only frozen scratch binaries and receipts. No task process remains running.

Exact two changed paths are analysis/lexical_owners.rs and lexical_regions.rs.
Commit trailers are correct and contiguous; whitespace checks pass. Initial
and final pins match and source is clean. The approved iteration06 contract is
planninge0fb35c6. Main source review inspected the whole new traversal and tests.

## Material scope-copy regression

The issued design explicitly says to avoid cloning a module scope per leaf.
The candidate clones the growing visible map for each classified module call's
head and each operand, before observe_expr sees an atom and immediately exits.
Raw operand loops do the same. This is work proportional to all currently
visible names for each read-only leaf; alternating module binds/reads therefore
produce aggregate quadratic work. One local type enables this pass even when
all later bindings are ordinary values.

Root provided a Lykn-generated6,401-expression input (one type plus3,200
bind/read pairs) and frozen native before/candidate measurements. Its source,
compiled Lykn measurement helper and raw five-pair receipts are preserved as
borrowed-scaling, explicitly attributed. Input SHA256:
`baec958c1596cd4b917b815d99de2b9d6bf67f7f47ab7ece72c875c49a54842f`.

After returning the source lease, this reviewer independently ran three
interleaved pairs via native `/usr/bin/time -p` against the same copied input.
All six `lykn check` calls exit0 and report6,401 expressions:

| Pair | Own released-base real/user seconds | Own held54 real/user seconds |
|---|---:|---:|
|1|0.07 /0.06|0.92 /0.66|
|2|0.14 /0.08|0.81 /0.67|
|3|0.08 /0.06|0.63 /0.62|

These coarse native timings are not a formal benchmark. They independently
confirm a large regression, including CPU time, consistent with the clear
per-leaf map-copy mechanism and root's finer five-pair measurements. Own base
binary is the releasedba2c copy SHA9214f987…883c; root's separately built base
has SHA b6218d9a…375e. Both are the same source pin, distinguished in receipts.
Held binary SHA is f73d587a…ba57. Narrow borrowed/read-only scope correction and
independent exact-pin samples are required before acceptance.

## Additional concrete semantic boundaries

Both were sent promptly to root and Luna. Their normal before/held native
routes were run from frozen binaries; private-fact consequences below are the
frozen-code trace, not a claimed invocation of an unavailable public query.
Correction must close them with actual private occurrence regression proofs.

1. **Ignored opaque class member becomes executable traversal.**
   ignored-class-member-probe compiles0 before and held and emits an empty
   class. Its member has a non-atom head, and actual emit_class_member returns
   without consuming it. Yet the new ClassMemberForm::Raw branch invokes
   observe_expr on that whole member, sees a computed call and captures its
   typed fn head at ClassMember0 /RawPath[2] /Child0. Respect the writer's Raw
   admission instead of treating ignored member data as an expression.
2. **Nested escaped-loop routing and a masked numeric-loop test.**
   Explicit kernel:for/kernel:for-of heads remain prefixed in retained function
   bodies. New loop special cases match plain heads only; fallback flat roles
   and binder projections do not supply escaped-loop initialization/body
   semantics. A fresh loop-only alias cannot flow from numeric initialization
   into its body; escaped for-of cannot correctly introduce its body barrier.
   The existing numeric-for test globally preinstalls the same LoopAlias owner,
   masking missing initializer flow. Use a fresh alias and recover/read the
   actual raw annotation, plus iterable-positive/body-shadow-negative proof.
   escaped-loop-owner-probe compiles0 in both versions and its emitted JS is
   byte-identical. Separate ordinary-escaped-loop-control executes `[3,40]`
   before and held; its JS is also byte-identical. Nominal probes are not run.

The interim Wrapper.inner, numeric-for ordinary alias overwrite and ignored
default-export extras were addressed in production/tests. Their presence is
not enough to discharge the additional concerns above. Scope snapshots and
selected raw clauses generally follow existing projections; the correction
must retain the source-vs-explicit-kernel callable distinction.

## Actual successful gate and replay, preserved without promotion

An explicit standard-workspace release CLI clean removed20files/12.5MiB.
The exact make check rebuilt the actual release binary in5.67s with owned
cache/TMP/XDG/npm paths and authorized narrow JSR network from the start.
No alternate CARGO_TARGET_DIR, timestamp hack, source edit or gate change.

Canonical **make check exits0**: Rust **1,989 passed** across52 summaries,
0 failed/ignored; JS/Lykn **1,661 passed /76 steps**; docs **482 passed**,15
skipped blocks; citation gate **64 documents /601 historical citations**;
build/Clippy/format/lint pass. Log SHA256:
`d26723e62f5db2a16d3df287db07dacbb174749408929d45ddf184584a7c37ba`.
The gate naturally completed before cancellation was needed. An attempted
process inventory was sandbox-denied; no kill or gate workaround was used.
Separate focused Cargo commands were not run after the HOLD/lease handback;
the canonical population includes all21 owner tests and earlier header/field
tests, but those passing tests do not refute the performance/role findings.

Frozen held executable SHA256 matches author candidate:
`f73d587afb7468ed823a48b1073ace1f8ff77f6dc6815b04def7e9d971c0ba57`.
All **30 prepared native routes** exit0. **24 JS/kernel plus4 DTS artifacts**
and **30 warning-line multisets** compare equal to the frozen released base.
All **eight ordinary checked/stripped runs** exit0 with unchanged outputs:
linked loop/catch42; class[2,40,40,3,41,40]; condition[3,42,40,42]; raw default42.
These remain successful functional controls, not private route acceptance.

Earlier detailed header/field/domain proof remains at the acceptedba2c/63
reviews and their preserved archives; current canonical reruns their actual
unit tests. No fresh full external header/field matrix is claimed for held54.
The eventual corrected immutable candidate must run the required focused and
canonical gates and requested broader controls independently.

## Evidence ownership and next review

Original frozen before archive remains unchanged (SHA554c7e88…23dec), as do
the first raw-arrow source/output and successful pre-extension layer. The
existing explicit-kernel sole-return-arrow writer boundary is preserved;
neither nominal owner probes nor that malformed output are runtime controls.
No source/Git/planning/release mutation was performed. Later local0.6.x plugin
advancement is irrelevant: frozenba2c and task54 pins are authoritative.
Only ignored build outputs and owned scratch were written. Bundle excludes
caches and native binaries. NO-03/04/05 do not advance on this held candidate.
