# CDC verification — Slice02

2026-12-08. CDC /root/cdc_arc01, requested gpt-6.1-sol/high, independently
reviews CC /root/cdc_arc01/cc_arc01, requested gpt-6-luna/high. Requested
settings are not an assertion of unreported backend identity. Two contributors;
CDC authored no product repair.

## Initial review — not accepted

CC returned source fddcc20f3928438a9efbfffaa7b8bdd90ec8794a and planning
9c199b6b1a16c125a82eceea2762c506900a1ab8, clean on the assigned branches.
The first review found literal backslash-n between coauthors in both messages.
Root supervision explicitly authorized latest-local-message-only correction.
Static -F files repaired the two messages without changing either tree:

| Original | Corrected identity | Identical tree |
|---|---|---|
| source fddcc20f3928438a9efbfffaa7b8bdd90ec8794a | 37c472b2b35e854f6c73a8df420c0e12222b1a8d | 921f9aa2905e87a2bbf90f7cb9b517836a65eb28 |
| planning9c199b6b1a16c125a82eceea2762c506900a1ab8 | f8298fba769cca7dc9728cc03d4b028b2f36631f | 790b5eeca4f3b2d785a6d0baa4156a8262454626 |

No older history, product file or external ref changed. Original CC return
identities remain historical observations; corrected messages have both real
contiguous trailers. This metadata operation does not make CDC the product doer.

CDC independently executed207 binary,7 project-provider,4 executable-provider,
16 permission and1 scaffold tests, all zero failed/ignored/filtered, exit0.
Unchanged make check ran with narrow known network access and exited0: Rust
workspace (including99 CLI-library and1217 language-library tests), JS/Lykn1578
over67 steps, docs482, build/dependency/lint/format/source checks and citations
64 documents/601 historical refs. Its actual output remains under source
target/lykn/cdc-s02-check.log. The full gate ran before the source message-only
amendment; identical tree/input applicability is verified above. CDC reran
make check-cited-paths after amendment at37c472b2, exit0,64/601. No full-gate
repeat was needed solely for a message change.

Actual source/helper/tests/fixture/docs and return/readback were inspected.
Provider-owned build/import/overlay/lock, consumer cwd/context/tail, source edit,
failed build/deletion, public exports and explicit permissions pass. Three
remaining groups prevent acceptance despite the green suite:

1. **F01, correctness-grade: invalid public keys evade static validation.**
   parse_entry only checks entrypoint is a string, while the existing pure
   format predicate is delayed until provider inspection. A static consumer
   at target/lykn/cdc-s02-static-invalid registers entrypoint:"" and a missing
   provider. Actual plugin list prints bad-entrypoint as valid and exits0.
   The issued schema requires `.` or a clean `./...` public key and shared
   malformed-registration diagnostics. Validate that consumer string in
   discovery; do not inspect a provider merely to reject a malformed key.
2. **F02, correctness-grade: failed fixture retention was omitted.** New
   plugins_project::Harness holds bare TempDir with no panic-preserving Drop.
   TempDir removes its owned tree during unwinding. This contradicts the issued
   preserve-owned-failed-fixtures requirement and the accepted S01 pattern.
   Add preservation for future failures; do not reconstruct deleted historical
   fixture trees. Existing failure observations remain in the CC notes.
3. **F03, correctness-grade: complete the promised controls/portability.**
   The invalid-runtime/cross-kind case lists valid-tool but never invokes it;
   its current lack of env grants would make the context-reading probe fail.
   Supply explicit fixture grants and positively run that valid provider beside
   invalid entries. The plan also explicitly calls for a provider-authored
   permission request that is not automatically granted; the current read
   deny/allow/deny fixture lacks that request. Add it to the same real Deno
   control. Finally, the new path unit hardcodes Unix rendered separators in a
   platform-neutral test: compare the native expected joined path instead.
   No Windows runtime result is claimed or newly required.

## Nine-row coverage

| Row | Review status |
|---|---|
| S02-01 | open: F01 and F03 leave static malformed-key/valid-unrelated proof incomplete. |
| S02-02 | open pending corrected candidate: exact named/string/source/JS/kernel exports and failure controls reproduced. |
| S02-03 | open pending corrected candidate: own host/cwd preparation, refresh and no-stale failure/deletion reproduced. |
| S02-04 | open pending corrected candidate: real broken consumer control and independent tool reproduced. |
| S02-05 | open pending corrected candidate: own imports/overlay/lock and consumer context/tail reproduced. |
| S02-06 | open: explicit grant controls reproduced; provider-request negative witness remains F03. |
| S02-07 | open pending corrected candidate: docs/scaffold recipe inspected and live scaffold flow reproduced. |
| S02-08 | open: full/focused gates independently green, but new fixes need mandatory current-candidate gates. |
| S02-09 | open: scope/intake/nine-row handback inspected; metadata corrected, F02 preservation still required. |

No scope, schema direction, architecture or arc structure change is needed.
Current assignment becomes cc-prompt-iteration01.md, first correction of five.
Retain this initial failed verdict and original source/evidence identities.

## Correction01 — independently accepted

CDC received source c8251a68d1cec21aa2d99bf375db35a0e5437252, tree
25f3729a2ccbb8582a879ed8d73df6ce5c7ff351, and planning return
7c46ecc83d1d63854b7f5f94ef992d81b9cc7b47. Both were clean at handback.
Actual source diff is limited to plugins.rs and plugins_project.rs. Both
source/planning messages have real contiguous LF trailers; release/0.6.x is
still82f1b65b92529979afd6c624183912ca31453927. CDC inspected the complete
correction diff and actual planning return, retaining the initial failed review.

F01 is resolved by reusing the pure export-format predicate in parse_entry,
before provider effects. CDC's original static fixture now gives list2 with
indexed registration0 format diagnostic and no listed bad-entrypoint;
selection also returns indexed2. An initial CDC launcher used an incorrect
relative binary path and exited127; retry used the absolute actual binary.
That command-path mistake was not a product failure. The new real CLI test
independently passes empty/bare/traversing keys with absent provider roots and
a structurally valid absent-provider registration that remains statically listed.

F02 is resolved by the small Option<TempDir> panic guard, inspected directly;
it takes/keeps only that harness's fixture and reports its path. Successful
ordinary fixtures clean normally. No forced-panic framework or reconstruction
of earlier removed failure trees was introduced.

F03 is resolved at the actual process boundary: the valid unrelated provider
executes beside invalid metadata using only explicit fixture env grants. The
provider's default read request still yields NotCapable without a consumer
grant, explicit consumer allow reads the distinctive contents, and explicit
deny blocks again. Parser controls reject bare/named permission-set flags.
The colon import-path unit retains its scheme distinction with a native joined
Path expectation; no new Windows runtime claim is made.

CDC independently reran the five focused routes on c8251a68:207 binary,
8 project-provider,4 executable-provider,16 permissions and1 scaffold, each
zero failed/ignored/filtered, exit0. Original output is in ignored source
target/lykn/cdc-s02-correction01-focused.log. Canonical make check then exited0
with known narrow network permission from outset, captured in
target/lykn/cdc-s02-correction01-check.log: Rust workspace including99 CLI-lib,
207 binary and1217 language-lib; JS/Lykn1578 tests/67 steps; docs482; all
build/dependency/lint/format/source gates green, no warning lines. CDC also
reran committed-HEAD citations64 documents/601 historical references, exit0.
No gate was weakened or repeated merely to export a green log.

| Row | Independent current-candidate conclusion |
|---|---|
| S02-01 | done: static indexed rejection, metadata-only missing providers, shared duplicate/core isolation and actual unrelated-provider success. |
| S02-02 | done: named/string/source/JS/kernel exports, opposing default and missing/unsafe identity/export controls; F01 format rejection repaired. |
| S02-03 | done: actual-host/provider-root preparation, helper edit refresh, build failure and deleted-source refusal with no stale execution. |
| S02-04 | done: actual broken declared consumer build fails while independent provider and catalogue remain usable; consumer state preserved. |
| S02-05 | done: provider alias versus consumer poison, overlay path ownership, lock controls, actual consumer cwd/context/host/native tail. |
| S02-06 | done: provider request is not grant, consumer allow/deny wins, normalized runtime flags and exit17/failure semantics plus16 permission regressions. |
| S02-07 | done: inspected full new public docs in initial review; unchanged docs/scaffold recipe independently reproduced again through current scaffold flow/docs482 gate. |
| S02-08 | done: current focused/full/committed-HEAD gates above, prior failures and actual populations preserved. |
| S02-09 | done: scoped identities/return/intake, ownership, corrected metadata and preservation guard inspected; CDC retrospective completed at closure. |

All nine S02 rows are independently accepted after one correction. Source
product implementation/repairs remain CC-authored. Lifecycle/platform and
fresh arc composition remain separate S03/Arc01 gates. No later arc or external
action is accepted or authorized by this slice closure.
