# Reader review candidate 1

Starting from private LI-01 `3f20af81`, both Luna 6 High contributors
froze the seven source files listed in `source-1.sha256`. The list
digest is `b88b3d5a2743c99d5c5de0166be744d9eb9b823349741dd55d20e6d7e0b8eb01`.
Separate Sol 6.1 High CDC prepared a mixed reader cohort before execution.

* Native `InterfaceGraph::from_json` reads both versions internally.
  The validation path checks wire object positions explicitly since
  general Rust struct deserialization can also accept positional arrays.
  The focused run passed nine tests including three v1 controls. Strict
  Clippy and formatting passed.
* Public `readTypeInterfacesText` checks original JSON tokens and duplicate
  keys. `readTypeInterfaces` accepts inert data, including the result
  of parsing JSON when no lexical claims are needed. Five focused tests
  and lint passed. `resolveExport` takes a specifier from the current
  module. `moduleExport` addresses a target module by ID.
* The [browser decision](browser-entry.md) keeps these APIs internal.
  No new compiler option, CLI route or package export is activated here.

## Reproduction

On the private tree run `make bundle-size-check`, `make fresh-artifacts`,
`bin/lykn dist`, `bin/lykn build --browser`, `make check` and
`make test-publishing`. Use Deno 2.7.7 for both browser commands and
2.9.6 for ordinary gates. Run the six lisp fences in Book `4f85bf6`
Chapter 16.6 with `bin/lykn test --docs`. Recheck all 14 product hashes
and seven source pins. Use the same CLI to compile the retained Lykn
probes. The staged reader probe uses `project.json` then
`target/lykn/dist/project.json`. Each runs the first PT-04 example
through text and object inputs and checks the mutable ABI, case and
field. Compare the exact results across products.

Compare native check of `reading.lykn` alone and with
`--type-interfaces reading.json`, and compile of `receipt.lykn` against
LI-01. Require exits 0, 1 and 1. The Public and browser probes require
the same positive local control and two rejections each. Diagnostics
must match the older compiler byte for byte.

## Retained setup observations

The first isolated size trial copied the config without its lock.
Cached-only resolution stopped. Repeated with the lock and frozen
resolution. An early release build while tests were under construction
found a mismatched delimiter in the Rust fixture. The corrected release
build and all six versioned native tests passed. Both events preceded
the seven-file review pin. Neither is a completed independent review.
