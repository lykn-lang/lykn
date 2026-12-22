# Proposed one-file host API test alignment

Explicit Operator approval is required at the preserved Autonomous Mode cap.
No edit, retry or numbered round is issued here. Base must remain clean
548ed71f4a01397b60f571ee149e630e7ad18c0e, tree
826ebb44da7b23632de0685918973bc3211a09f8. Retain original Sol6.1/high CDC,
Luna6/high CC and distinct Luna6/high CRC. No cap reset or silent repair.

Canonical make check exited2 on that tree. The JS/Lykn suite reported1788
passed (94 steps),1 failed. Existing host test line11 expects four init keys,
while actual production source1390–1396 and emitted failure show the intended
six in order: HCON,attributeValue,htmxProp,triggerHtmxEvent,parseTriggerSpecs,
onTrigger. Independent finding9f74d59b70d2b7a1941d24823446d258c59fbdd592a16ca9291ba45b1780d699
confirms a stale test expectation, not a runtime discrepancy.

## Exact prospective source scope

Only test/surface/htmx-v4-host_test.lykn may change. In its existing first test,
append parseTriggerSpecs and onTrigger to the exact ordered expected key array.
Add the two adjacent is-equal/typeof assertions requiring api:parseTriggerSpecs
and api:onTrigger to have literal type string function, using the existing
pattern. Preserve all four existing internal checks, public method checks,
registration/duplicate assertions, title and second interval test. No subset
matching or optional fields. No new test case, mock, event or implementation.

No runtime, docs, fixture, protocol, package/config/lock or generated-output
edit. Retain the failed source/emission/logs before editing. Run actual changed
Lykn check and warnings-as-failure lint, normal build as needed, then genuine
focused wrapper from source root: lykn test test/surface/htmx-v4-host_test.lykn.
Pinned real CLI help confirms positional patterns. Do not silently add Deno
permission grants. Inspect saved normal emission, commit only this test with
required trailers, and obtain independent no-fix source/result review.

CDC then runs complete canonical make check on the new clean tree with actual
raw streams, exits and denominators. The old failed gate remains unchanged.
Its dependency/citation/build/clippy/format/source lint/Rust stages passed;
test-suite failed, so following test-docs did not run. No gate bypass or
relabeling. A further substantive failure stops for disposition.

By independent exact-byte review, carry accepted native matrices, server/
protocol/static graphs, docs and package/cold-consumer evidence. Verify all
code/fixtures/docs/config/locks/package payloads unchanged; only this test and
normal emission may differ. No native replay/package restage is needed solely
for the test expectation, while full Make must pass on the changed tree.

Then finish whole-owner/report/retrospective S05 close and continue Arc09.
S06 source waits canonical S05 close. No integration, push, sync, rebase or
other arc. The numbered prompt repeats the repository tooling policy verbatim.
No Python execution or substitute scripting is authorized.
