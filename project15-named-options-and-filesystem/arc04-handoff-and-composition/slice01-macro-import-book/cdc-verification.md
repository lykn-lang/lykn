# Book S01 independent CDC review — initial candidate

Independent Sol 6.1 High CDC review of Luna 6 High Book CC under
collaboration-framework 3.2.0. No source or Git edits were made. Root owns
the correction/integration sequence. Book read/build lease is released
with this report; there are no running gates.

## Exact inputs and verdict

Book source `53f5adf6e2ef15358b2d25ea44a9610e4e55caf3`, tree
`0f304eac3d98b0b482b172260fe92acbd50c7bcd`, compared with published baseline
`56ccd982b6496b936205dbc4351da780d147253c`, in the dedicated
`codex/book-named-options-fs` checkout. HEAD/tree and clean source status
were checked before and after gates; the six declared Book hashes match.

Compiler input remains accepted Arc01 `ee3ee6e4`. Snapshot
`/private/tmp/p15-arc01-book-bin/lykn` matches SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
No mutable native task binary was accessed. Public compilation uses an
independent `git archive` of `packages/lang` at the same immutable source.

**HOLD BM-01 for the narrow related architecture correction below.
ACCEPT BM-02's exact-candidate execution and render evidence.**
The six changed lessons' new explicit-export/alias tutorial is correct and
usable. The slice is not fully accepted until the related contradictory
checker description is corrected and independently inspected at its new pin.
No broader Book rewrite, compiler repair, deployment or project closure is
authorized by this finding.

## Finding: checker path omits macro preparation

`src/part7/chapter33/1-architecture.md`, Consumer table and following
paragraph, still says `lykn check` uses only reader/classifier/analysis and
that compiler, linter and formatter share the same reader and classifier.
The formatter's route is reader-only even in that table. More directly
relevant here, accepted source `compile.rs:check_strict` uses the same
`prepare_source` as compilation: configured macro imports/expansion,
resolution and validation precede classification and analysis. The new
macro tutorial and adjacent three-phases lesson now describe that path,
making this related architecture passage contradictory.

This is a pre-existing stale passage exposed by the bounded lesson audit,
not an introduced compiler defect. CC's initial evidence says it was reviewed
and needed no change; that disposition is not supported. Independently,
pinned `lykn check main.lykn` exits 0 and `lykn check private.lykn` exits 1
with the actual imported macro export diagnostic. The proposed append-only
`artifacts/architecture-proposed.patch` correctly explains shared source
preparation and separates the formatter. Root may issue that bounded fix;
the proposal itself is not committed candidate evidence.

## Independent tutorial and negative controls

Read all six changed lessons and related module and compiler chapters,
including architecture, classifier, pattern analysis and parallel compiler
passages. Retain broader existing Book/source drift for full composition;
this review does not claim the whole Book was repaired.

In owned `/private/tmp/p15-book-cdc-53f5adf`, a Lykn-authored extractor reads
the actual two `lisp,skip` tutorial fences and writes the two literal files.
Their hashes independently match CC's extraction:

- `measure.lykn`: `9ad157b43d686d55061e5e9fa8dcacc0b99d5393533e006c90000b393a6a792d`;
- `main.lykn`: `a604c7bb4141e55ea0b60d2b4a524e8fd4147b8e556cdf1bf123a0dddc8af00c`.

Pinned native `lykn compile main.lykn -o main.js` exits 0 and emits exactly
`console.log(41 + 1);` plus its normal final newline. The actual user-facing
`lykn run main.lykn` exits 0 and prints `42`. Private `secret` import exits
1 with the expected not-exported diagnostic. An overlong alias import exits
1 with `import-macros: invalid binding form`.

The independent public observer is authored in Lykn and compiled by the
pinned snapshot. It uses the immutable public package's read/expand/compile
with actual filePath and strict Source. It emits the same call, whose real
Deno execution exits 0 and prints `42`; private and malformed imports both
reject. No runtime namespace/import appears in the generated tutorial call.
No handwritten JS helper or manually repaired generated output was used.

## Affected fences and Book gates

Scratch config supplies the existing astring mapping and immutable archived
public package. Existing owned dependency inputs are reused; new XDG/output
paths are reviewer-owned. No source-local config or external symlink was
created in the Book. The commands do not rely on the mutable native task.

Pinned `lykn test --docs <chapter16> --docs <chapter33> --fence lisp` with
cached-only/no-prompt Deno arguments exits 0: **8 generated test files,
20 executable blocks, 3 explicitly skipped contextual fences; 20 passed,
0 failed**. The two tutorial fences are separately executed as literal
multi-file programs above, rather than counting skipped fences as tested.
This is an affected-chapter gate, not a whole-Book fence claim.

`CARGO_NET_OFFLINE=true make test-build` exits 0: formatting and Clippy pass,
15 Book-tool protocol tests pass, zero fail, and zero doc-tests run.

Initial unchanged `mdbook build -d <owned>/render` exits 101: sandbox DNS
prevents fetching the Book's existing Creative Commons licence image.
The unchanged configured command is retried with authorized asset network
access and exits 0, producing actual HTML and EPUB. Both logs are retained.
The affected rendered HTML lessons were inspected, and the EPUB chapter
was extracted from the generated archive: both contain the exact producer,
consumer, generated call, result, privacy and browser boundary statements.
The EPUB inventory and output hashes are retained. No PDF or deployment
claim is made. The large complete rendered outputs remain in owned scratch;
the compact packet retains affected rendered lessons and EPUB excerpt/hash.

## CC observer correction and failure provenance

The original `public-check-original.txt` is handwritten JavaScript, contrary
to this project's research-tool authoring condition. It remains failure
provenance; it is not the accepted observer. CC's replacement
`public-driver.lykn` is valid Lykn source compiled by the pinned CLI. Its
recorded output matches the original observer after trimming the compiler's
normal emitted newline. That correction changes observer presentation,
not tutorial output or compiler behavior. Independent Lykn observer/runtime
execution supplies fresh evidence without relying on the disallowed helper.

The initial apparent fence evidence mismatch is resolved:
`fences-final.log` really is a failed missing-astring attempt and remains
unchanged. Original `fences-retry2.log` contains the successful 20/20 run.
`fence-receipt-provenance.md` identifies its exact original invocation and
tool result. The misleading filename is not acceptance; actual contents
and this independent repeated gate establish the result. Missing project
config, missing archived package and missing-astring setup attempts remain
visible in their separate retained logs.

CC also reports an initial direct public `--no-config` missing-astring
failure. Its exact original direct-observer tool receipt was requested for
recovery or explicit report-only disposition; do not silently equate a later
successful log or a separate fence failure with that original attempt.
This archival distinction does not invalidate the independently reproduced
BM-02 gates or justify rewriting historical logs.

Independent [compact receipts](artifacts/cdc-receipts-53f5adf.tar.gz), SHA-256
`d692daf55bf7c01c45d41314ed223562281bc8f761a0bfd204dbe293f8f2cf3e`,
retain exact Lykn extraction/observer/control sources, emitted tutorial,
positive/negative/check outcomes, successful fences/test-build, failed and
successful renders, affected rendered lessons, EPUB excerpt/inventory/hash,
and reviewed patch. Immutable public sources, dependency/materialization
caches and the full 302 MB render tree are excluded from the compact packet.

FS-06 and broader Arc04 obligations remain open. In particular, future
await/named-option/filesystem examples and the full relevant Book census,
human-facing review and final paired compiler/Book delivery are not closed
by this incremental macro lesson gate.

## Final correction disposition — 2026-12-19 UTC

**ACCEPT BM-01 and BM-02** at corrected Book source
`755ac9f7ef2983b043fd3525d7660831d4e7256e`, tree
`066414effe5bc59fbf48524ac0b15ce9a62fac80`. The initial review and its HOLD
above remain the historical disposition of `53f5adf6`; this section resolves
that finding at the new exact candidate rather than overwriting it.

The correction changes only the two architecture passages identified above:
the checker table now includes macro import/expansion in shared source
preparation, and the following paragraph distinguishes the reader-only
formatter. This matches accepted compiler source. No tutorial/API expansion
or unrelated lesson change was introduced. Exact HEAD/tree and clean source
status were checked before and after the replay. The same pinned compiler
SHA-256 `761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`
was verified; no mutable native task binary was used.

Independent owned scratch `/private/tmp/p15-book-cdc-755ac9f` re-extracted
the unchanged literal tutorial from the corrected Book, using the immutable
public package and existing dependency inputs. Native compile/run/check
succeed, the tutorial still prints `42`, native private check and malformed
compile reject, and public Source emits the exact same call, executes `42`
and rejects both negatives. The affected chapter gate again passes all
20 blocks (8 files, 3 contextual skips). `make test-build` again passes its
format/Clippy and 15 tests. Configured mdbook HTML and EPUB rendering exits
0; both actual rendered architecture chapters contain the correction.
No full-Book fence, PDF, deployment or future-contract acceptance is inferred.

The new [original public failure provenance](artifacts/original-public-failure-provenance.md)
explicitly labels that first `--no-config` failure as **report-only** and
states that no separate raw stderr file was captured. This is an honest
limitation, not a recovered raw receipt. Its command/error account and the
preserved original handwritten observer remain historical provenance; the
successful Lykn-authored and independent observers establish the result.
The successful fence receipt remains `fences-retry2.log`; the failed
`fences-final.log` is unchanged. These distinctions resolve the requested
recordkeeping disposition without recreating or relabeling failed attempts.

A reviewer setup attempt initially selected the new scratch working directory
before creating it, so the process did not start. Creating it from `/private/tmp`
resolved that setup error; its exact tool error is retained separately. No
source or generated product was altered to bypass a gate.

New [independent correction receipts](artifacts/cdc-receipts-755ac9f.tar.gz),
SHA-256 `9a1f0cbd3b13f2675c8727122a477a65cf4117f4198bca57ec8613b75f2678b2`,
are separate from the original candidate packet and retain the correction
diff, exact probes, gate logs, rendered correction excerpts and output hashes.
No source/Git mutation occurred. Book read/build lease is released and no
gates remain running. Broader Arc04/FS-06 and publication gates stay open.
