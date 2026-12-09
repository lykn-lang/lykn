# Arc02 S01 CC return

**State:** returned for independent CDC review; not accepted. All nine ledger
rows remain open.

Planning evidence return commit: `6a5731e3fc1474246e83d1cb969712d67a3733d8`.

## Candidate and validation

- Source candidate: `eba21f654ebf20e468fe8864b1fc4faa743363f1`.
- Narrow Clippy repair and current source HEAD:
  `3586d7ae89dc00a24d23dcb4622601775940c992`.
- Source branch: `codex/cli-plugins-packages`; clean at handoff.
- Release ref preserved: `release/0.6.x` at
  `82f1b65b92529979afd6c624183912ca31453927`.
- Focused tests: CLI library 102 passed; `plugins_package_dist` 6 passed.
- Canonical `make check`: first run failed at two Clippy lints; after the
  narrow repair the captured run exited 0. Full totals: JS/Lykn 1,578 across
  67 steps; docs 482; Rust test binaries passed, including 102 library, 207
  main and 6 package-dist tests. No warnings were observed in the successful
  run.
- Committed-HEAD `make check-cited-paths`: exit 0, 64 documents / 601
  historical citations.
- Detailed commands, initial failure, correction readback, run limits and
  nine-row attestation: [execution notes](artifacts/execution-notes.md).

## Open review finding

CDC's post-return read-only check found the copied example's `.js` staging
template export cannot build: actual `lykn build` exits 1 with missing
`./mod.js`. This leaves the `.js`-template portion of S01-02 and the
independent follow-along criterion S01-06 open. CC has made no repair; issue a
numbered correction before any source change. This report does not claim the
example positively completes that path.

CDC's subsequent review also reports that inherited `rewrite_imports` alters
an unrelated literal between source and staged runs:
`marker from 'sentinel/nothing.js'` becomes
`marker from '@lykn/sentinel/nothing.js'`. This leaves S01-04/05 open pending
the planned numbered iteration02. CDC reports candidate-range `git diff
--check` also identifies trailing whitespace in `greeting.txt`; no source
hygiene edit was made outside a correction.

CDC also reproduced the same mapping gap for a root bare alias:
`tool-library: ./target/lykn/build/plugin-fixture/mod.js` source-runs and dist
both exit 0, but staged execution exits 1 because the alias is missing from
the generated import map. This remains within the same planned correction.
CDC separately verified a declared binary asset byte-identical between build
and dist with `cmp` and `SHA256`, supplementing CC's text-asset test.

## Ownership and disposition

CC returns source/index ownership to CDC at `3586d7ae`. Planning evidence was
committed in the four-path return listed above. No S02 work, publication,
push, merge, release action or other external action was performed. CDC
independently determines acceptance and records the retrospective; this CC
attestation is not self-acceptance.
