# S03 · Tooling and first-party consumers

Sol CDC accepted the local source tree `ddbaa45152e6869ac6ddb7bb4ea2a49ac42ee563`
at `97cf6271a36ffea30482fdaf080bd8a2ef2de11a`.
[Verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)
· [Runtime comparison](artifacts/runtime-comparison.md) · [Evidence](artifacts/tooling-evidence.tar.gz)

## What changed

- TC-01. Commit d7b8da60 corrects reader diagnostics and associated
  tests, including the Rust construction example and the public JS
  test imports. Commit 97cf6271 updates the remaining 67 files.
  Preserve role distinctions in future edits. The declaration,
  export reference, quoted payload and object key can all contain
  the same text. Multiple early substitutions crossed those boundaries.
  They were reverted and reviewed before the final run. Current docs
  and skills are the next slice.
- TC-02. CDC confirmed 15 source comparisons, formatted nested
  examples on four routes, bindings and 30 deeper diagnostic controls.
  [Correction 01](cc-prompt-iteration01.md) narrows nine checks to lists
  carrying reader origin. The regression changed wording or location
  for 72 of 81 native ordinary non-list probes. After repair all 135
  native, Public and browser comparisons matched S02.
- TC-03. The final Rust run completed 70 result groups with zero failures
  or ignored tests. The combined language gate passed 2,013 tests and
  121 steps. The lead compared eight examples and the filesystem
  consumer against release, including successful and failed JSON file
  operations. Both repositories still require S04.
- TC-04. CDC independently replayed 1,955 native unit and 93 integration
  tests, four Rust doctests and the combined language gate. The staged
  and committed diffs from 4f0a55e1 both hash to
  `11150a9a71f1e081196427e809e9a8db1b08b2bd76871a3a3b26d3d29cd7f59e`.

## Replay and limits

The evidence archive SHA-256 is
`9bcec1555fc10cf64d9f56a3652cbe9b04abdb436c837503309e7ad152c81ba6`.
Extract separately. Inspect rust-all-final.log and lykn-test-exact-final.log
in a22-s03-cc and the final logs in a22-s03-cdc. Early runs include a
blocked macro subprocess, temporary test projects inheriting the parent
config, a missing or stale CLI, the omitted Rust doctest field, two
compiler instances in one JS test, and stale positive and negative
fixtures. The lock and config changes from temporary projects were
excluded after verifying their source. Use external temporary storage
and rebuild the CLI and packages after editing sources. Retain the
ordinary import map. This scope did not promote or publish either repo.

## Follow-up on Book fence isolation

After the initial disposition, the reviewer found a stale negative
substring in the opt-in lisp fence test. [Follow-up 02](cc-prompt-iteration02.md)
updated only that assertion at ecebfc3f. Removing the second section
heading in isolation made the test fail at the corrected assertion.
CDC verified the combined source contained an actual newline and
independently reproduced the failure. All 59 doctest unit tests then
passed on the restored source. The archive includes both sources, the
generated text, the failed scratch observer and corrected replay logs.
The temporary compiled test executable is excluded. This adds evidence
to the original acceptance. S04 uses the refreshed compiler.
