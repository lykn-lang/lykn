# S05 closing gate stopped — legacy init API assertion

Source is clean548ed71f4a01397b60f571ee149e630e7ad18c0e, tree
826ebb44da7b23632de0685918973bc3211a09f8. The planned two-document commit and
independent source review are complete. Package verification independently
passes at exact c7 payload identities, with only the expected fresh timestamp
stamp difference. Viewport36/52 and the earlier native matrices remain accepted.
No runtime, fixture, package/config or test source changed after that commit.

The required canonical make check actually completed exit2. Dependency and
committed citation checks, release build, Clippy, formatting, source syntax/
313-file lint and Rust tests/doctests passed. The JS/Lykn test-suite reported
1788 passed (94 steps),1 failed. Its existing host unit still expects four
internal API keys at test/surface/htmx-v4-host_test.lykn:11. Actual source and
real init output intentionally have the six documented fields. The test-suite
failure prevented the subsequent Make test-docs target. No full-gate pass or
whole-S05 close is claimed.

Original full stdout/stderr are retained at
/private/tmp/lykn-p09-s05-closing-gates26.huFdyvut/fullmake/make-check.stdout
and .stderr, SHA98cfd42564a56a373a1cf9ca63aad5e26c6eaa91e62cc741b9eeb0bcb5967bdb
and a1bed4f3fcf5076337f5659fc50310c7ce5574cd9cb8709bc6a45e6353d35812.
The completed process was session30863, with no cancellation/retry. Failed
source/emission snapshots are retained before any future wrapper can wipe its
normal test output. Source pre/post HEAD/tree match, status is empty and all
tool/lock/product/root-README/LICENSE checks pass unchanged.

[Independent diagnosis](closing-iteration26-api-test-finding-crc.md), SHA
9f74d59b70d2b7a1941d24823446d258c59fbdd592a16ca9291ba45b1780d699,
confirms the sole literal stale key-array expectation and exact intended
production order. This is a test oracle alignment, not a product mismatch.

The [frozen one-file proposal](closing-iteration26-host-api-test-proposal.md),
SHAb121f1fc5b9cbaaf300d060213f4d708e1f733e5ac5bbe6b0f4d3c55d229fabe,
awaits explicit Operator approval at the preserved cap. Only the existing host
unit's exact array expands to six and its two new callable checks are added.
All current assertions remain. A focused genuine test and complete canonical
Make must pass on the new clean head. Independent unchanged-input applicability
may carry accepted code/native/docs/package/protocol evidence without replay.
No test edit, retry, new numbered issue, cap reset, S06 source, integration,
push, remote sync, rebase or other arc is authorized by this handoff.

The package/failed-gate raw archive and full closing evidence bookkeeping are
being retained separately. Their preparation does not change this decision
boundary or permit closure. Whole-owner final acceptance, completed final
Make and the closing retrospective remain pending.
