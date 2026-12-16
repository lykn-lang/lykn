# Issued Slice02 CC prompt — v4 feasibility, iteration01

**Issued 2026-12-16.** The Operator authorized the rest of Arc01 after the
independently accepted Slice01 handoff. This preserves the S02 v2 prompt and
assigns bounded real-substrate feasibility, not full htmx translation.
Predecessor: historical `cc-prompt.md`; current rows: HF-01–HF-04.

## Current assignment and authority

The Operator instructed: “Let’s push the Slice01 close and handoff, then kick
off the next slice and continue, uninterrupted, for the rest of the arc in the
same Autonomous Mode with Sol 6.1/high and Luna 6/high.” Slice01 was separately
published at c00cb84a99b5d433c4bb2d08bf6265320c67737e. No further push,
source integration, publication or Arc09 execution is authorized.

- CDC/canonical index owner: `/root/htmx_v4_cdc`, requested GPT-6.1 Sol/high.
- CC/owned scratch implementer: `/root/htmx_v4_cdc/v4_feasibility_cc`, explicitly
  dispatched GPT-6 Luna/high.
- Independent CRC/reviewer scratch: `/root/htmx_v4_cdc/v4_feasibility_crc`,
  explicitly dispatched GPT-6 Luna/high; no implementation repair authority.
- Browser operator: `/root`, exclusively using fresh in-app-browser tabs.
  CDC CUA returned `browsers:[]` and `Browser is not available: iab`; no final
  run was opened. Send exact starting URL, button order, expected fields,
  candidate hash/receipt paths, timeouts/stops and resets to CDC for transport.

Use an owned `/private/tmp` compiler archive/fixture root. Shared source is
immutable. Canonical planning is branch `planning`, worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, observed clean at
e33412c797a80830f272e918cade0e40f590a868 before issue. Preserve unrelated
history. CDC imports reviewed evidence and commits explicit Project09 paths;
CC/CRC do not mutate the canonical index. If a mutable source Git checkout is
needed, use a dedicated non-default scratch task branch. The immutable exact
compiler archive requires no product changes or integration. Record actual
tool/model reports without inventing backend identity. Five refinement passes
remain the existing cap. Return frozen evidence to CRC through CDC.

## Objective and ownership

Perform the four open v4 rows HF-01–HF-04 in the current ledger. Use the
exact v4.0.2 upstream release and a separate Lykn marker-package feasibility
fixture. The unmodified upstream browser assets establish actual htmx behavior.
Marker exports establish compiler/module/graph behavior only; do not implement
a fake htmx extension host or claim that marker SSE is the v4 SSE host. Actual
Arc09 core and Arc04 SSE implementation remain future work; Arc05 repeats
acceptance on the assembled package.

CC owns `/private/tmp/lykn-p09-v4-s02-cc.20261216` (create only if absent or
confirm its existing ownership); CRC owns a separate reviewer folder. Use only
this assigned scratch and the in-app browser for native HTTP/browser
observations. Capture real server requests, responses, DOM and event receipts,
actual tool/compiler identity, command, exit and generated paths. Preserve
failures and leave unsupported HF rows open. No source product edits, package
install, external consumer identity, publication, push or release.

## Bounded required reading and intake

Before implementation, inspect live worktree/branch/status and read this
prompt in full, then:

- **Required full:** current S02 `slice-plan.md` and `ledger.md`; Slice01 v4
  release manifest, contract matrix and feasibility handoff.
- **Required sections only:** within
  `../slice01-upstream-contract/closing-report.md`, read the current
  accepted iteration03 close/readback and HC disposition; within
  `../slice01-upstream-contract/crc-verification.md`, read the latest accepted review's candidate identity,
  affected-finding verdict and HC walk. Do not treat rejected iteration01/02
  reviews as current authority; those are preserved provenance only. If there
  is no accepted iteration03 S01 close/CRC verdict at issuance, stop and return
  to CDC rather than use a superseded verdict. Historical v2 S02 prompt/close/
  CRC are reference-only: consult only their HF lineage summaries and actual
  asset/tool/path or failure facts explicitly retained in the current matrix.
  Do not expand intake into unrelated plans, failed reviews or archives.
- **Required sections:** Project09 current decision, compatibility boundary,
  package/engineering direction, roadmap and downstream ownership; Arc01's real
  lib/htmx build/dist gate; source-home philosophy and Lykn module/host/CLI
  guidance; current lib/htmx README/package metadata.
- **Required source sections:** core request/header/finalization and hx-sync
  replace source paths; complete SSE parser, releaseOn/hx:release, reconnect and
  cleanup paths; typed request/event fields; full relevant unit header cases;
  complete SSE release cases; functions/closures ID-16–19; async/concurrency
  ID-19, ID-20, ID-23 and ID-27; actual `js:bind` compilation cases in
  `test/surface/js-interop_test.lykn`; error-handling ID-11 and the surface
  forms guide's `try / catch / finally` section; old S02 consumer `deno.json`
  shape and staged fixture config. Read the full applicable sections, not just
  matches.
- **Required data:** exact upstream and registry pins; selected control asset
  hashes; named local Lykn source worktree/branch/commit/status and Rust pin;
  actual compiler/Deno identities before any future commands. Retain prior CRC
  identity/corpus/v2 proofs only with their exact input pin and applicability;
  do not call retained evidence fresh. Recheck the sorted skip query and semantic
  source-seam mapping where the contract relies on them.

The deterministic skip index is exactly
`LC_ALL=C rg --no-heading -n '\bthis\.skip\s*\(' test/tests | LC_ALL=C sort`
from the frozen upstream root. It is a normalized, path-sorted result, not a
claim of byte identity to unspecified `rg` traversal order. The 45-name seam
map explicitly assigns `__buildIdentifier` to source `src/htmx.js:420,432–439`
and complete `test/tests/unit/headers.js:111–131`; its public/browser oracle is
`HX-Source` and `HX-Target`, never private API exposure.

The four pre-existing `candidate-build.stderr`, `candidate-build.stdout`,
`candidate-dist.stderr` and `candidate-dist.stdout` files belong to the
unrelated desktop `codex/lykn-9-exported-adt-bindings` checkout at
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-11-source-module-imports/lang`,
not the clean release/0.6.x compiler source. Their contents are not evidence;
do not inspect, edit or clean them.

Record exact intake coverage, source-cited readback and query provenance before
dependent work. Runtime, in-app browser, compiler, build, dist and normal locked
Cargo retrieval are now authorized within this scope. No npm install or
toolchain replacement. Missing substrate stays an open HF owner/re-entry;
do not substitute or weaken a criterion.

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

## HF-02 native Lykn interop specimens

The marker package does not discharge HF-02. In the source-workspace
`@fixture/htmx-fixture` member, add only `fixture/native-interop.lykn` and
`fixture/server.lykn`. The latter serves `/` and the actual compiled
`GET /interop/native-interop.js`, plus these native routes:
`POST /interop/references`, `GET /interop/held`, `GET /interop/held-seen`,
`POST /interop/held-seen`, `GET /interop/utf8`, `POST /interop/ack-first`,
`GET /interop/receipts`. Use one real same-origin server and browser, actual
browser-native objects and request receipts. Every explicit wait/ack has a
10-second limit; timeout records a bounded inconclusive result, stops that
specimen and leaves HF-02 open. Record route/request IDs, input values, event
trace, error, read bytes, ack/write order, lock state and server receipts.
Full stimuli and source witnesses are in the linked handoff's “HF-02 native
interop specimens” section; follow them without inventing new semantics:

1. **References and mutation.** Construct native `Headers` (`X-Interop:
   initial`) and `FormData` (`probe=initial`). A typed Lykn function takes both
   as `:any`, saves and mutates the same references to `changed`, and returns
   both. Verify returned/original identity, then POST those same objects to
   `/interop/references`; the server must record `X-Interop=changed` and parsed
   `probe=changed`. A clone, stale ref, missed mutation or initial server value
   fails. Dispose of references/controls after recording.
2. **Bound callback/receiver.** Create real wrapper `#interop-wrapper` and
   child `#interop-child`. Register exactly one Lykn `fn` using the source-proven
   `(js:bind el:addEventListener el)` shape. One child click records one call,
   currentTarget wrapper and target child. Remove with the same handler value;
   the next click does not call it. Wrong receiver, lost identity or duplicate
   call fails. `fn` is an arrow; never assert dynamic surface `this`. Remove
   listener and nodes. Source precedent `test/surface/js-interop_test.lykn:21–28`
   proves only the binding syntax.
3. **Pending fetch abort/finally.** `GET /interop/held` records handler entry
   but does not return response headers or a `Response`. Lykn awaits
   `/interop/held-seen` confirmation, then calls a real `AbortController.abort()`
   with no reason. The still-pending fetch promise itself must reject with
   `AbortError`, then its `finally` trace runs once, then the caller records
   after-`await`, in exactly that order. Only after this trace does the client
   POST `/interop/held-seen` to release the server gate; `/interop/receipts`
   separately records request entry and the server's late response attempt.
   A body-read-only abort, EOF substitution, wrong trace or double/missing
   finalizer fails. Always release the gate in `finally`.
4. **Async generator, decoder and reader lock.** `/interop/utf8` writes and
   flushes only byte `C3`, withholding `A9` until Lykn's actual first reader read
   is observed and `/interop/ack-first` posts its ack. A Lykn async generator/
   `for-await` consumer must observe first chunk `[C3]`; then server ack precedes
   its second `[A9]` write. Native streaming `TextDecoder.decode(chunk,
   {stream:true})` must yield `""`, then exactly `é` (U+00E9); final
   `decoder.decode()` is `""`, no U+FFFD. In `finally`, release the real reader
   lock and observe `response.body.locked === false`. Record byte arrays,
   server flush/ack order, decoded code points and lock before/after. Wrong
   byte/order, early EOF, coalesced first-read evidence, dropped yield,
   replacement character or leaked lock fails or remains explicitly
   inconclusive; never simulate the boundary.

These are native Fetch/Web Streams/compiler interop, not a second SSE parser.
Unsupported compiler/host behavior returns through CDC to its compiler/host
owner; a server/browser limitation retains an open HF-02 re-entry. No shared
release source may be changed by this assignment.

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
    CARGO_TARGET_DIR=/absolute/probe/target/lykn/compiler-c12e0da cargo +1.97.0 build --offline --manifest-path compiler-source/Cargo.toml --locked -p lykn-cli --bin lykn

The expected binary is
target/lykn/compiler-c12e0da/debug/lykn. Prefer the locked offline build. If
Cargo reports a missing cached dependency, record that result and, after this
S02 is issued, retry with
`CARGO_TARGET_DIR=/absolute/probe/target/lykn/compiler-c12e0da
cargo +1.97.0 build --manifest-path compiler-source/Cargo.toml --locked -p
lykn-cli --bin lykn`, allowing normal Cargo retrieval. Record binary SHA-256
and --version. Do not
install/switch toolchains. Missing toolchain/dependency returns the affected
row to CDC/Operator with the actual error and re-entry. The exact recipe is
also in the [v4 feasibility handoff](../slice01-upstream-contract/artifacts/v4-feasibility-handoff.md).

Use one disposable root `/absolute/probe`: exact compiler archive at
`compiler-source/`; `source-workspace/` with Lykn workspace members
`./lib/htmx` and `./fixture`; sibling `source-broken/`; and sibling
`consumer-good/` and `consumer-broken/`. `source-workspace/lib/htmx` is
`@fixture/htmx-feasibility`, with `mod.lykn`, `sse.lykn`, `helper.lykn`, real
`./helper.js` import, and proposed `. -> ./mod.js` / `./sse -> ./sse.js`
exports. `source-workspace/fixture` is the real `@fixture/htmx-fixture`
workspace member and contains `server.lykn` plus `native-interop.lykn`.
Marker exports remain separate, distinct markers only. Do not author generated
JS/descriptors, fake htmx/SSE, or alter source packages.

Run `lykn build` and `lykn dist` from `/absolute/probe/source-workspace`,
with expected outputs `target/lykn/build/htmx-feasibility/`,
`target/lykn/dist/htmx-feasibility/` and the built fixture under
`target/lykn/build/htmx-fixture/`. The broken package is generated in the
separate `source-broken/` workspace and then staged independently; if a source
build stage rejects it, preserve that actual phase rather than fabricate dist.

The fresh consumers are siblings of both source workspaces, never nested.
`consumer-good/deno.json` contains workspace
`["./target/packages/htmx-feasibility"]`; sources are `none.lykn`, `root.lykn`
and `root-sse.lykn`. `consumer-broken/deno.json` contains workspace
`["./target/packages/htmx-broken-sibling-control"]` and `main.lykn` imports
that independently generated broken package. Stage the unchanged real dist
under each exact target path. From the corresponding consumer root compile
each source to `target/lykn/<case>.js`; use that same cwd and `--config
./deno.json` for each Deno info/run/bundle command. Record the actual graph,
runtime markers, complete bundle bodies and broken missing-module/export phase.
All exact workspace paths, cwd, compile and Deno commands are in “Fresh sibling
consumers, exact cwd/config and commands” in the
[v4 feasibility handoff](../slice01-upstream-contract/artifacts/v4-feasibility-handoff.md).
No shell loops or non-Lykn processing scripts.

Separately propose cold ESM, browser ESM and classic activation, actual upstream
SSE registration/load-order, duplicate/repeat/instance boundaries and actual
generated declaration/notices. Attribute cold/browser.js/IIFE descriptions to
local Lykn `lib/htmx/README.md` in the named
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x` `release/0.6.x` source home at
commit `c12e0da7373079be16b7f06a6cf45687a486242c`, not upstream. This commit is
not contained in a current GitHub tracking ref. An external maintainer needs an
accessible immutable source artifact/ref or explicit CDC/Operator re-pin and
source comparison before compiler proof; no push/re-pin is authorized here.
The historical v2 scratch binary and Deno 2.9.6 outputs do not satisfy current
pins. The real Deno at `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` may be
selected after fresh version/hash verification; preserve actual cache/network
failures. Useful type quality remains Arc05-owned.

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
push, product source edit or release. Locked Cargo retrieval above is the
specific dependency exception; no npm/package install. Keep failures, warnings and unrun checks. No
external consumer identity. Do not claim actual Lykn htmx/SSE host behavior
from marker modules.

Record intake coverage, source-cited readback, exact file list and HF-01–04
walk. Stop unsupported rows with owner/re-entry. CRC independently reviews the
frozen exact output. CDC owns planning/index/import. Current assignment is
iteration01, issued above; preserve it once committed. Return intake/readback,
exact authored file list/hashes, command/exits/output logs, native server and
browser receipts, generated package graph/body evidence and proposed four-row
dispositions in an owned frozen scratch packet.
