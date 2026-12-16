# Prepared Slice02 feasibility handoff — v4.0.2

**State: corrected draft, unissued and unexecuted.** This is a static recipe
proposal, not runtime evidence, a source feature, a v4 port, or permission to
execute Slice02. It is tied to the pinned upstream commit
b3ad39a947fe6ee48dd5e9958959e24964dac430, matching registry tar digest
4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae, and the
clean Lykn source candidate release/0.6.x at
c12e0da7373079be16b7f06a6cf45687a486242c. Source/compiler and browser claims
remain separate.

## Evidence boundaries and exact oracle assets

The actual htmx behavior control is the unmodified upstream release browser
assets served from one real same-origin loopback Lykn server and exercised in
the in-app browser. The bounded Lykn feasibility fixture only demonstrates
compiler/module/export/graph feasibility with distinct marker exports. It must
not implement a fake htmx host, a fake SSE extension, or claim v4 behavior.
The current source-home lib/htmx is a v2/root-only development subset; actual
Arc09 core and Arc04 SSE host implementation remain future work. The proposed
fixture shape does not imply that the current source package supports SSE.

Use these exact upstream control assets, verify their bytes again before a
future run, and record the direct hash check:

| Mode | Frozen asset | SHA-256 | Actual registration behavior |
|---|---|---|---|
| Classic core | dist/htmx.js | 2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3 | Classic script declares top-level var htmx; in browser classic-script scope this is the global used by the next script. |
| ESM core | dist/htmx.esm.js | de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83 | Exports the default htmx object and assigns window.htmx only when window exists. |
| SSE extension | dist/ext/hx-sse.js | e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39 | Calls htmx.registerExtension('sse', …); classic load order is core then extension. |

These are pinned files within the 73-member registry tarball. The classic
script and ESM module are distinct paths. ESM initialization uses document
before its final guarded window adapter, so it is not cold-import proof without
a browser DOM. The selected SSE implementation uses Fetch and ReadableStream,
not EventSource.

## Shared setup and evidence rules

Use one real Lykn-authored loopback server and the in-app browser for upstream
network/browser controls. Keep the same endpoints and document structure for
the unmodified upstream control page and each later candidate comparison.
Record actual HTTP method, target, headers/body, status and response bytes;
server receipts; DOM nodes/identity; event order/details; and command arguments,
exits, tool/compiler identity and generated paths. Every claim identifies its
V4-* row, source asset/hash, visible stimulus and expected discriminator.
Mocks may be cited only as static upstream test provenance. No fake server,
fake CLI, fake browser, hand-written JavaScript, Python, test fetch mock or
simulated HTTP receipt is acceptance evidence.

Population names must not conflate inputs and outcomes: 88 configured runner
files, 1,846 lexical declarations (1,844 without declaration-level skip and
two it.skip declarations), eight separate this.skip runtime call sites (six
conditional, two unconditional), two trigger declaration loops with two
alternatives each, 27 manual files, 3 test/lib support files, 8 other tracked
test paths, 128 reference paths, 28 docs/extension pages, 2 navigation inputs,
17 source extension basenames, and 73 shipped registry files. These are
distinct static denominators, not pass counts. Keep the first two declaration
skips and all runtime skip reasons linked through the Slice01 matrix/index.

## Sentinel A — real request context, headers, response and target

V4-REQUEST-CONTEXT, V4-FORM-VALUES, V4-HTTP-HEADERS-STATUS, V4-DOM-SWAP and
V4-EVENTS. On the unmodified upstream classic page, a visible control submits a
real request to a loopback route. The route records method, URL/query, headers,
content type and decoded body; its response contains a selected fragment, a
separate sibling, and a receipt identifier. A real config-request listener
mutates the live request context before encoding. The server must observe the
changed value; retain the context/request reference and event order as actual
browser evidence. A successful response changes the selected target and keeps
the sibling node unchanged. Record the before-response raw Fetch Response
before body read and the later body-consumption point.

Record expected public request headers without assuming every header is present
on every route: ordinary request HX-Request=true; HX-Source as lowercased tag
plus optional #encodeURI(id); HX-Current-URL from location.href; Accept starts
text/html; HX-Boosted=true only for boosted input; HX-Target only when the
resolved target exists; HX-Request-Type is set just before before:request and
is full for body target or nonempty select, otherwise partial. An SSE request
appends text/event-stream to Accept; reconnect adds Last-Event-ID only for a
nonempty cursor. History restore separately carries
HX-History-Restore-Request=true, omits HX-Request, and classifies full restore
type. The actual server receipt controls each claim.

Use separate real routes for request cancellation (no server request, no DOM
change) and genuine HTTP error (actual status/body and error lifecycle). Do not
treat before:response cancellation as ordinary completion: source
src/htmx.js:596 returns before response.text() and ordinary after:request, then
the finally block awaits ctx.extensionPromise and dispatches
htmx:finally:request at :626–638. Capture actual event and indicator/disabled
cleanup effects; event-guide/type differences stay explicit. V4-HTTP-HEADERS-
STATUS also retains response-header normalization and precedence: the frozen
source matches HX-* case-insensitively and stores lowercase hyphenless ctx.hx
keys; Refresh/Redirect/Location can short-circuit, Retarget/Reswap/Reselect
override before swap, Push-Url/Replace-Url override local history settings,
Trigger dispatches events, and default no-swap is 204/304. 3xx header handling
is not inferred.

## Sentinel B — replace race and real history restore

V4-TRIGGERS, V4-HISTORY, V4-HTTP-HEADERS-STATUS and V4-DOM-SWAP. Use two
enabled controls under one shared queue element with v4 hx-sync="#race:replace"
and distinct trigger elements targeting the same result node. The server holds
response A open. Trigger B while A is held. Source src/htmx.js:548–559 admits
the replacement request with an abort callback; the versioned
reference/01-attributes/22-hx-sync.md describes replace as abort-running/start-
new. Return B first, record both receipts and actual abort signal/effect, then
allow the server to complete A. DOM must retain B and the old response must not
overwrite it. This is distinct from canceling the request with a before event.

For history, create two real server-backed states with a visible interaction,
then use native back and forward. The server log must show a resource refetch
for each restoration and its actual HX-History-Restore-Request, HX-Request and
HX-Request-Type values. Verify returned history-element/body content and URL.
History state or URL alone does not prove a resource refetch; v2 hx-trigger
queue behavior is not a substitute for v4 hx-sync.

## Sentinel C — Fetch/ReadableStream dispatch, cursor and early release

V4-SSE-TAKEOVER, V4-SSE-PARSER, V4-SSE-CURSOR and V4-SSE-ASYNC-CLEANUP. Keep
the finite POST and persistent GET paths separate, use the actual shipped
dist/ext/hx-sse.js, and record their distinct ownership and cleanup. Never use
EventSource for v4.

### Finite POST stimulus with a real release discriminator

Configure the ordinary POST element explicitly with sse.releaseOn:end. Its
source button, target node, indicator/disabled control and optional queued
control are distinct nodes. The server holds the response open through all of
these ordered frames:

1. Send an unnamed SSE data frame containing HTML that changes the first
   target value; terminate the frame with the blank line. Observe the swap while
   the request indicator and control remain held and the queued request has not
   started.
2. Send a named event frame with event: hx:release, an empty data: field and a
   terminating blank line. The named event dispatches; the release listener
   resolves the extension request ownership. Observe actual
   htmx:finally:request, indicator removal, control re-enable, and if a shared
   queue is used, its next request starting while the original transport is
   still open. Do not use after:request as the release signal.
3. Before EOF, send a second distinct unnamed HTML data frame on the same
   original response. Observe its separate swap while the original response is
   still open.
4. Only then end the transport. Observe terminal htmx:sse:close/cleanup and
   ensure the already-released request is not finalized a second time.

This sequence rejects a named ordinary event that does not release, release
only at EOF, accidental release on the first unnamed swap, and terminating the
stream as part of release. It follows source: hx-sse getConfig defaults ordinary
requests to releaseOn=end (:20–24); release occurs on the exact hx:release
event (:290–294); unnamed messages swap and continue (:306–313); the connection
reader/cleanup ends later (:326 onward). Core awaits the extension promise
before finally/queue continuation (src/htmx.js:596–638). The complete pinned
release tests at test/tests/ext/hx-sse.js:1639–1765 show default end holds
indicators, releaseOn:first is a distinct alternative, hx:release permits
continued streaming, and repeated releases are idempotent. These tests use
mock streams and are source provenance, not the future result.

### Persistent GET stream and independent cursor cases

A visible hx-sse:connect control creates a persistent GET Fetch/ReadableStream
connection. The server records each connection and actual Accept/Last-Event-ID.
On one response, a named message must dispatch without swapping and an unnamed
message must swap; keep the target distinct from source and use a controlled
close/removal to observe htmx:sse:close reason, abort and listener cleanup.

Probe cursor/reconnect cases separately in this order so NUL-ignore cannot be
mistaken for empty-ID reset: establish id:base; reconnect and observe
Last-Event-ID: base; send a message without id and prove base is inherited on
the next reconnect; send id:only-2 with no data and a terminating blank line,
then prove no message dispatch and next reconnect uses only-2; send an ID
containing NUL with a data message and prove the message is delivered while the
cursor remains only-2 on reconnect; lastly send an empty id: and prove the
stale Last-Event-ID is absent on reconnect. Source/parser cases are
src/ext/hx-sse.js:38–115,268–271 and test/tests/ext/hx-sse.js:96–279. Empty
ID clears, NUL-containing ID is ignored, id-only updates without dispatch, and
an event lacking id inherits. Server replay is server-owned; the mock replay
case at test/tests/ext/hx-sse.js:1440–1504 does not prove client deduplication.

For one additional parser boundary, write UTF-8 for “café” as two distinct
response byte writes split between C3 and A9 in that character, with separate
flush attempts and the normal SSE line terminator; expect rendered text “café”.
A browser/network stack may coalesce writes. Claim a split-read decoder test
only if the actual browser reader demonstrably receives two chunks; otherwise
retain the real response write and result but mark decoder-boundary evidence
inconclusive. Do not substitute a mocked decoder. Keep async waitUntil ordering
and removal/abort/close cleanup as separate future assertions. Source
src/ext/hx-sse.js:275–285 waits for registered message work before dispatch;
cleanup at :326–362 releases and removes connection listeners.

## Sentinel D — current compiler and marker-package feasibility

V4-API, V4-EXT-HOST and V4-PACKAGE-FORMS. This is an isolated module/package
feasibility specimen, not a fake or partial htmx implementation. The actual
behavior comparison stays on upstream browser assets in Sentinels A–C.
Use a small surface-Lykn source fixture with marker values in root, SSE-shaped
subpath, and a real imported helper. Its root-plus-subpath markers establish
module graph/output inclusion only. Do not define a fake htmx object, register
a fake htmx extension, or report these markers as the v4 port or SSE host.

### Clean compiler build and distinct fixture locations

Compiler source home is the existing
/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x checkout, branch
release/0.6.x, clean commit c12e0da7373079be16b7f06a6cf45687a486242c.
No current binary has been built from this pin. Its rust-toolchain.toml configures
Rust 1.97.0. A future assigned worker first records the source HEAD/status and
`rustup show active-toolchain`, `rustc --version`, `cargo --version`, and the
compiler version. They create an owned source snapshot from that exact commit
inside the disposable fixture workspace, leaving the shared release checkout
untouched. From the fixture workspace root, after issuance:

    mkdir -p compiler-source
    git -C /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x archive --format=tar c12e0da7373079be16b7f06a6cf45687a486242c | tar -xf - -C compiler-source
    CARGO_TARGET_DIR=/absolute/fixture/workspace/target/lykn/compiler-c12e0da cargo +1.97.0 build --offline --manifest-path compiler-source/Cargo.toml --locked -p lykn-cli --bin lykn

The expected debug binary is
target/lykn/compiler-c12e0da/debug/lykn; record its direct SHA-256 and
`--version` output. Prefer the locked offline build. If Cargo reports a missing
cached dependency, retain that exact result; after S02 issuance, the assigned
worker may retry with
`CARGO_TARGET_DIR=/absolute/fixture/workspace/target/lykn/compiler-c12e0da
cargo +1.97.0 build --manifest-path compiler-source/Cargo.toml --locked -p
lykn-cli --bin lykn`, allowing normal Cargo retrieval, and record the command
and result. Do not install or
switch toolchains to make it pass. If Rust 1.97.0, Cargo, locked dependencies or
the binary cannot be used, retain the actual failure and return the affected
V4-API/V4-PACKAGE-FORMS gate to CDC/Operator for toolchain provisioning or a
numbered re-entry. The prior v2 CLI 0.6.0 binary and Deno 2.9.6 pin are
historical observations, not current compiler evidence.

Create a separate disposable source-Lykn fixture workspace with:
- lib/htmx containing source-only module metadata, mod.lykn, sse.lykn and a
  real helper.lykn sibling imported using the established ./helper.js spelling;
- fixture/ containing three consumers and one broken-sibling consumer;
- package name @fixture/htmx-feasibility with proposed root . -> ./mod.js and
  ./sse -> ./sse.js exports.

The module bodies contain only distinct root, sse and helper marker functions.
The broken control imports a nonexistent generated sibling through Lykn source;
never handwrite generated JavaScript or the generated package descriptor. This
specimen tests source compiler, sibling import, package staging and resolver
behavior, not htmx runtime semantics or published package behavior.

From the fixture workspace root (not compiler-source), invoke the owned binary
at target/lykn/compiler-c12e0da/debug/lykn and run the actual project commands
individually, without loops:

    /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn build
    /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn dist

Expected outputs are under target/lykn/build/htmx-feasibility/ and
target/lykn/dist/htmx-feasibility/ relative to the fixture workspace. Inspect
the generated root/SSE exports and any generated declaration files by exact
path/content. Current release/0.6.x lib/htmx/deno.json is root-only; the
candidate fixture is a proposed isolated shape and any mismatch/failure stays
open. Never copy historical output and call it current.

### Fresh staged consumer, actual resolver and failure control

The third home is a fresh consumer under fixture/consumer. Stage the generated
package under target/packages/htmx-feasibility/ with direct filesystem copy;
keep that staged package present for no-import, root-only and root-plus-SSE
cases. The authored consumer package configuration points to that staged path.
Compile each source separately with the pinned binary, with outputs under
target/lykn/consumer/:

    /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn compile consumer/none.lykn -o target/lykn/consumer/none.js
    /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn compile consumer/root.lykn -o target/lykn/consumer/root.js
    /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn compile consumer/root-sse.lykn -o target/lykn/consumer/root-sse.js
    /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn compile consumer/broken.lykn -o target/lykn/consumer/broken.js

Use the available actual Deno graph/bundle/runtime route only after recording Deno
version and binary identity; do not install it or rely on a historical binary.
Per case, invoke actual resolver and runtime commands with the consumer config,
for example:

    deno info --json --config consumer/deno.json --no-npm --no-remote target/lykn/consumer/none.js
    deno run --config consumer/deno.json --no-npm --no-remote target/lykn/consumer/none.js
    deno bundle --config consumer/deno.json --platform browser --format iife --sourcemap external --no-npm --no-remote -o target/lykn/consumer/none.iife.js target/lykn/consumer/none.js
    deno info --json --config consumer/deno.json --no-npm --no-remote target/lykn/consumer/root.js
    deno run --config consumer/deno.json --no-npm --no-remote target/lykn/consumer/root.js
    deno bundle --config consumer/deno.json --platform browser --format iife --sourcemap external --no-npm --no-remote -o target/lykn/consumer/root.iife.js target/lykn/consumer/root.js
    deno info --json --config consumer/deno.json --no-npm --no-remote target/lykn/consumer/root-sse.js
    deno run --config consumer/deno.json --no-npm --no-remote target/lykn/consumer/root-sse.js
    deno bundle --config consumer/deno.json --platform browser --format iife --sourcemap external --no-npm --no-remote -o target/lykn/consumer/root-sse.iife.js target/lykn/consumer/root-sse.js

For the broken sibling, record both native outcomes separately, if the
compiler emits the consumer file:

    deno info --json --config consumer/deno.json --no-npm --no-remote target/lykn/consumer/broken.js
    deno run --config consumer/deno.json --no-npm --no-remote target/lykn/consumer/broken.js

Repeat the graph, run and bundle invocation separately for root and root-sse,
changing exact paths. Expected observation is no package modules/markers in the
none output; root plus real helper markers only in root; root, SSE and helper
markers in root-sse. Preserve package presence in all three. Inspect actual
resolver graphs and bundled bodies as well as runtime output; a source-map
filename alone proves neither absence nor retention. The broken-sibling graph
or run must fail with the actual unresolved module, export, phase and exit. Do
not predict a compiler/resolver error phase in advance or edit generated output.

Use the same unmodified-upstream-browser receipt as the behavior reference. Later
format obligations are separate future assertions:
- cold ESM without browser globals;
- actual browser ESM activation and separate classic global activation;
- extension registration and core-before-SSE load order using actual upstream
  global registration behavior; duplicate registration, repeated module load and
  separate host-instance behavior;
- presence/content of actual generated declaration/notices, while useful type
  quality remains Arc05-owned.

The README attribution is Lykn source guidance, not upstream documentation:
https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/lib/htmx/README.md
This current README describes cold ESM browser-guarded activation, a distinct
browser.js global entry and a Deno --format iife classic recipe. Upstream forms
are established only by the three exact htmx dist assets above. The accepted v2
scratch fixture included root and SSE in a Deno shape but its npm descriptor
omitted SSE; it is historical, not this compiler/package proof.

## Arc05 standalone minimum acceptance cells

These are future cells for Arc05's assembled package and browser acceptance,
not Slice02 outcomes. Each needs a real fixture, exact generated asset identity,
actual reviewer, and evidence; no cell is discharged by this static handoff.

| Cell | Minimum observation | Requirements / owner |
|---|---|---|
| Source-only CLI build/dist reproduction | Rebuild from assigned source pin with recorded Rust/Cargo/Deno versions, binary hash/version, build/dist paths and package contents. | V4-PACKAGE-FORMS; Arc05 |
| Mutable request, cancellation and error | Real server observes mutated request; cancellation suppresses request; real status/error changes expected DOM/events. | V4-REQUEST-CONTEXT / V4-HTTP-HEADERS-STATUS; Arc09 and Arc05 |
| Abort race and history refetch | v4 replace queue aborts old request; late response cannot overwrite; native back/forward has server-confirmed refetch. | V4-TRIGGERS / V4-HISTORY; Arc09 and Arc05 |
| Finite and persistent streams | Explicit hx:release sequence releases before EOF and same connection keeps swapping; persistent Fetch GET covers named/unnamed, cursor/reconnect and cleanup. | V4-SSE-*; Arc04 and Arc05 |
| ESM and classic activation | Cold ESM, browser ESM, classic global and supported extension registration/load-order/repeat/instance distinctions each use their actual generated assets. | V4-PACKAGE-FORMS / V4-EXT-HOST; Arc05 |
| Import graph and effects | Staged no-import, root, root+SSE and broken-sibling cases; actual graph, runtime effect and retained bodies all agree. | V4-PACKAGE-FORMS; Arc05 |
| Declarations, notices and update procedure | Inspect actual generated declarations, upstream notice, update/rebuild instructions and browser asset identity against frozen hashes; classify useful-type gaps. | V4-PACKAGE-FORMS; Arc05 |
| Remaining parity and human gates | Full core/SSE rows, complete browser matrix, docs/book review, maintainer and Operator acceptance remain explicit open gates. | All relevant V4-*; Arc09/04/05 and human acceptance |

No exact v4 package host is claimed by the marker specimen. No private
application identity is included. Do not close any requirement based on fixture
plausibility; actual later evidence and independent review own closure.
