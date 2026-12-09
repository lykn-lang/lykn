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
