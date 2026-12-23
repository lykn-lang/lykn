# Arc14 composition replay

Luna 6 High CC replayed the integrated compiler at
`5b895dcd23c02cd6c585ded44525483c4b51ed63` in
`lang/.worktrees/p03-a14-s03`. The release CLI SHA-256 is
`9d53769778359a035f2554e0e8c9899ed32a06430e4ef86fd5e3b523a22af1e4`.
The classic bundle SHA-256 is
`d6f6e2224ab13c4775c635209088af909a4b37106c6a9acdad70440a3799171e`.

The retained S03 matrix ran 23 sources with both ordinary and frozen-outer-v2
profiles through native check, checked and stripped emission, strict Public,
browser compiler API and the classic bundle. The corrected
`typed-match/verify-matrix.lykn` verified 276 unique observations per stage,
with zero failures. The 46 classic observations are shared between stages.
Build and dist observation JSON matched byte for byte. All 60 successfully
generated Public/browser files matched across stages.

The six additional nested-result cases ran through the same routes and
profiles. Both stages passed 72 unique observations, sharing 12 classic
observations. Direct and prebuilt nested results printed 7; mutable child
writes and the wrong instance were rejected; the dynamic read printed
`changed`. The nested build and dist observation JSON also matched byte
for byte. The matrix includes guard effects, owner and payload conflicts,
coverage and local evidence limits, and both normal match-result arms.

The [evidence archive](replay.tar.gz) contains inputs, compiled helpers,
generated files, observations and logs. Compile the Lykn helpers with the
pinned CLI and run the matrix and nested replay drivers with the respective
build and dist project configurations as described in the S03
`composition/matrix/README.md` and `closure/README.md`. The classic
driver uses the pinned bundle concatenated with the compiled classic
helper. The added `matrix/parity.lykn` compares the saved build-generated
Public/browser files against the dist files.

The browser compiler API ran under Deno in this replay. This does not
constitute a new interactive browser or deployment check. The original
Slice 02 packet remains unavailable, so this replay establishes the
retained cases and added controls only.
