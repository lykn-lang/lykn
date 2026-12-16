# Prepared Slice02 CC prompt — v4 feasibility

**Prepared, unissued and unexecuted.** CDC must issue after CRC approves this
candidate. Do not begin until issuance; this prompt preserves the S02 v2 prompt
and does not authorize external actions. It assigns a bounded real-substrate
feasibility proof, not full htmx translation.

## Objective and ownership

Perform the four open v4 rows HF-01–HF-04 in the current draft ledger. Use the
exact v4.0.2 upstream release and a separate Lykn marker-package feasibility
fixture. The unmodified upstream browser assets establish actual htmx behavior.
Marker exports establish compiler/module/graph behavior only; do not implement
a fake htmx extension host or claim that marker SSE is the v4 SSE host. Actual
Arc09 core and Arc04 SSE implementation remain future work; Arc05 repeats
acceptance on the assembled package.

Use only a CDC-issued scratch and the in-app browser for native HTTP/browser
observations. Capture real server requests, responses, DOM and event receipts,
actual tool/compiler identity, command, exit and generated paths. Preserve
failures and leave unsupported HF rows open. No source product edits, package
install, external consumer identity, publication, push or release.

## Bounded required reading and intake

Before implementation, inspect live worktree/branch/status and read:

- **Required full:** current AGENTS.md; this issued Slice02 plan and ledger;
  Slice01 v4 release manifest, contract matrix, feasibility handoff and
  the appended iteration02 correction-close section in
  `../slice01-upstream-contract/closing-report.md`; current Slice01
  `../slice01-upstream-contract/crc-verification.md` sections “Completion-pass
  additional findings and corrections,” “Updated verdict and row accounting,”
  and “Factual qualification before canonical import.”
- **Historical reference only:** original S02 v2 `cc-prompt.md`,
  `closing-report.md`, and `crc-verification.md` at
  `../slice02-reference-and-feasibility/`. Read only their HF-01–04 result
  summaries, actual asset/tool/path observations, and recorded failure/gap
  boundaries needed for the lineage column; do not treat v2 evidence as v4
  acceptance, and do not expand this intake into other v2 plans or archives.
- **Required sections:** Project09 decision/current state, compatibility
  boundary, package/engineering direction, roadmap and downstream ownership;
  Arc01's real lib/htmx build/dist gate; source-home Lykn philosophy,
  Lykn skill guidance for modules/host interop/CLI, current lib/htmx README and
  package metadata.
- **Required source bodies:** exact core header/request/finalization and
  hx-sync replace paths named by the handoff; complete hx-sse parser,
  releaseOn/hx:release, reconnect and cleanup paths; typed request/event fields;
  complete test/tests/ext/hx-sse.js:1639–1765, history skip/case bodies, unit
  header/swap/ajax cases; versioned request/header/sync/SSE references. Reading
  is not runtime proof.
- **Required data:** verify exact upstream commit, registry metadata/tar digest,
  selected dist hashes, exact Lykn source commit/worktree and clean state,
  configured Rust pin and actual available tool versions before commands.
  Recheck machine index counts only where the task relies on them: 126 tracked
  test files partitioned as 88 runner, 27 manual, 3 support, 8 other; 1,846
  lexical starts; two declared skips and eight separate runtime skip sites.

Record intake coverage and source-cited readback before running dependent
commands. If the compiler, browser, Deno or other required substrate is missing,
do not install or substitute; retain exact failure and owner/re-entry.

## Exact upstream controls

Use unmodified release assets and independently record SHA-256 at use time:

- Classic core: dist/htmx.js,
  2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3.
  Its top-level classic script declaration supplies the browser global.
- ESM core: dist/htmx.esm.js,
  de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83.
  It has a default export and guarded window.htmx adapter; its earlier
  document-based initialization is not a cold DOM-free import proof.
- SSE: dist/ext/hx-sse.js,
  e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39.
  It registers sse on the actual htmx host; classic load order is core then
  extension.

Use the same real same-origin loopback server and in-app browser for upstream
behavior controls. Do not use EventSource: v4 uses Fetch/ReadableStream.

## Four sentinel actions

1. **Native request/context (HF-01).** A visible request to the real server
   mutates request context before encoding; the server records method, URL,
   headers/body and response. Confirm successful selected-fragment update and
   unchanged sibling node, request cancellation with no request/DOM change, and
   a genuine HTTP status/error. Record actual raw Response/body boundary and
   event order. Test the conditional header inventory from the handoff; not all
   headers are present on every request.

2. **Replace race/history (HF-01).** Hold request A open. Two enabled controls
   target one result and share the v4 hx-sync="#race:replace" element. Trigger
   B, observe the source-supported abort of A, return B, then release A and
   show A cannot overwrite. Separately use browser back/forward on two
   server-backed states; receipts must prove each history restore re-fetches
   and record its history/ordinary/request-type header distinction.

3. **Finite POST release (HF-01).** Configure sse.releaseOn:end explicitly.
   Keep source, target and indicator/control distinct. While one POST Fetch
   response remains open: first send an unnamed HTML data frame and observe a
   swap while indicator/control remain held and any shared queue remains
   blocked; then send a named event: hx:release with an empty data: field and
   the terminating blank line. Observe named dispatch, actual
   htmx:finally:request, indicator removal and control re-enable; if a shared
   queue is used, prove advancement before EOF. Send a second distinct unnamed
   HTML frame on that same response and observe its swap before transport EOF;
   only then end and inspect terminal cleanup. Core takeover skips ordinary
   after:request. This rejects named-event-only, release-at-EOF,
   release-on-first-swap and close-on-release mistakes.

4. **Persistent GET and cursor (HF-01).** Use persistent GET Fetch/
   ReadableStream, not EventSource. Show named event dispatch without swap,
   unnamed HTML swap, and controlled close/removal. In separate reconnection
   steps observe server Last-Event-ID for a normal ID, inherited ID, id-only
   update without dispatch, NUL-containing ID ignored while the prior cursor
   remains, and finally empty ID clearing stale reconnect header. Order NUL
   before empty reset. One genuine response can write the UTF-8 bytes for
   “café” split between C3 and A9; expect exactly “café”, but claim split-read
   decoder coverage only if the actual browser reader receives distinct
   chunks. If transport coalesces them, record that boundary as inconclusive.
   Keep waitUntil ordering and terminal cleanup separate.

## Current compiler and marker package recipe (HF-02–HF-04)

Compiler source home is /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x,
branch release/0.6.x, exact clean source candidate
c12e0da7373079be16b7f06a6cf45687a486242c. It has not yet produced a binary
for this slice. Record shared source HEAD/status, rustup show active-toolchain,
rustc --version and cargo --version; configured rust-toolchain.toml is 1.97.0.
From the disposable fixture workspace root, archive this exact source commit
into an owned compiler-source snapshot and build with an owned Cargo target:

    mkdir -p compiler-source
    git -C /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x archive --format=tar c12e0da7373079be16b7f06a6cf45687a486242c | tar -xf - -C compiler-source
    CARGO_TARGET_DIR=/absolute/fixture/workspace/target/lykn/compiler-c12e0da cargo +1.97.0 build --offline --manifest-path compiler-source/Cargo.toml --locked -p lykn-cli --bin lykn

The expected binary is
target/lykn/compiler-c12e0da/debug/lykn. Prefer the locked offline build. If
Cargo reports a missing cached dependency, record that result and, after this
S02 is issued, retry with
`CARGO_TARGET_DIR=/absolute/fixture/workspace/target/lykn/compiler-c12e0da
cargo +1.97.0 build --manifest-path compiler-source/Cargo.toml --locked -p
lykn-cli --bin lykn`, allowing normal Cargo retrieval. Record binary SHA-256
and --version. Do not
install/switch toolchains. Missing toolchain/dependency returns the affected
row to CDC/Operator with the actual error and re-entry. The exact recipe is
also in the [v4 feasibility handoff](../slice01-upstream-contract/artifacts/v4-feasibility-handoff.md).

Use a separate source-Lykn fixture workspace root with lib/htmx and fixture/.
Create package @fixture/htmx-feasibility from Lykn source mod.lykn,
sse.lykn and helper.lykn, with the real helper imported as ./helper.js and
proposed exports . → ./mod.js and ./sse → ./sse.js. The three modules export
only distinct marker functions. A broken fixture imports a nonexistent
generated sibling from Lykn source. Do not author generated JavaScript or
package descriptors, fake htmx, or fake SSE. From this fixture workspace root
invoke the absolute pinned CLI separately:

    /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn build
    /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn dist

Inspect generated output under target/lykn/build/htmx-feasibility/ and
target/lykn/dist/htmx-feasibility/, including export paths and declaration/
notice presence. Current source lib/htmx/deno.json exposes only root ./mod.js;
the fixture is proposed feasibility shape, not an existing product feature.

Stage the generated package under the fresh consumer's
target/packages/htmx-feasibility/ and keep it present in every case. Consumer
sources are none.lykn, root.lykn, root-sse.lykn and broken.lykn. Compile each
source to:
- target/lykn/consumer/none.js
- target/lykn/consumer/root.js
- target/lykn/consumer/root-sse.js
- target/lykn/consumer/broken.js

Use the pinned binary at
/absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn with
explicit source and output arguments for each. The
consumer package configuration must point at the staged package. Record actual
Deno version and binary identity; do not install Deno. If available, invoke
deno info, deno run and deno bundle commands separately for none, root and
root-sse with the actual consumer configuration and compiled paths, using the
exact invocations in the [v4 feasibility handoff](../slice01-upstream-contract/artifacts/v4-feasibility-handoff.md).
Keep the package present for all three cases. Inspect
resolver graphs, runtime marker output and complete bundled bodies: none has no
package marker, root has root/helper markers, root-sse has root/SSE/helper
markers. Source-map names alone do not prove retention. The broken-sibling
resolver/run must fail; record actual phase, output and exit, without
predicting which stage will reject it. No shell loops or non-Lykn processing
scripts.

Separately propose cold ESM, browser ESM and classic activation, actual upstream
SSE registration/load-order, duplicate/repeat/instance boundaries and actual
generated declaration/notices. Attribute cold/browser.js/IIFE descriptions to
the current Lykn
[lib/htmx README at c12e0da](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/lib/htmx/README.md),
not upstream. The historical v2 scratch binary and Deno 2.9.6 outputs do not
satisfy current pins. Useful type quality remains Arc05-owned.

## Arc05 minimum cells

The later assembled package acceptance must include at least:
- current-source locked CLI build/dist identity and exact generated package;
- mutable request, real cancellation, real HTTP error and response swap;
- actual hx-sync replacement race and browser history re-fetch;
- finite POST early release, persistent GET named/unnamed, cursor and cleanup;
- cold ESM, browser ESM and classic activation plus supported registration;
- staged no-import/root/root+SSE graph and effect checks plus failing miswire;
- declarations, notices, update recipe and browser asset identities;
- all remaining full-parity, browser-matrix, docs/book, maintainer and Operator
  gates as open until separately accepted.

## Method and stop rules

Use surface Lykn for new helper/script/orchestration/validator/evidence/
JSON/command-construction logic. Native shell/CLI is for direct invocation and
simple filesystem lifecycle only. No Python execution or parity exception,
handwritten JS/Node, npm/package install, fake server/service/CLI/harness, mock
acceptance, browser/runtime permission broadening, unsafe flags, publication,
push, source edit or release. Keep failures, warnings and unrun checks. No
external consumer identity. Do not claim actual Lykn htmx/SSE host behavior
from marker modules.

Record intake coverage, source-cited readback, exact file list and HF-01–04
walk. Stop unsupported rows with owner/re-entry. CRC independently reviews the
frozen exact output. CDC owns planning/index/import. This prompt remains
prepared and unissued until CDC records actual assignment configuration.
