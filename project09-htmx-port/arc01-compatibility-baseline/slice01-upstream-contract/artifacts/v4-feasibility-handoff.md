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

### HF-02 native interop specimens

The marker package does not discharge HF-02. In the same `@fixture/htmx-fixture`
workspace member, author only `fixture/native-interop.lykn` and the real
`fixture/server.lykn`. The server serves `/` with one native test page and
`GET /interop/native-interop.js` from its actual compiled Lykn module, then
these bounded API routes: `POST /interop/references`,
`GET /interop/held`, `GET /interop/held-seen`, `POST /interop/held-seen`,
`GET /interop/utf8`, `POST /interop/ack-first`, and `GET /interop/receipts`.
The `/interop` routes are one-use fixture controls, not production endpoints.
Set a 10-second deadline on each explicit wait/ack; timeout records a bounded
inconclusive result, stops the affected specimen and leaves HF-02 open. Record
request ID, route, method, received header/form values, handler-entered time,
held/ack/release times, response status, browser trace and error name in the
receipt object. Do not infer transport cancellation solely from client state.

| Specimen | Ordered Lykn action and real oracle | Wrong result rejected; cleanup and owner |
|---|---|---|
| Live host references | `native-interop.lykn` constructs actual `Headers` with `X-Interop: initial` and actual `FormData` with `probe=initial`. A typed function accepts both as `:any`, saves both references, mutates them in place to `changed`, and returns both. The caller compares returned/saved pairs with the source `js:eq` object-reference comparison, then passes those same objects to real `fetch` POST `/interop/references`. The route records `X-Interop=changed` and parsed `probe=changed`. | A cloned object, serialized ADT, stale ref, missed mutation or initial server value fails. The test page drops references and removes its form/control after receipt. HF-02; source/compiler mismatch returns through CDC to compiler/host owner. |
| Callback identity and receiver | Create real DOM wrapper `#interop-wrapper`, bind it in Lykn as `el`, and create child button `#interop-child`. Use the source-proven `(js:bind el:addEventListener el)` shape and register one Lykn `fn` reference for `click`. One child click records exactly one callback, `currentTarget.id=interop-wrapper`, `target.id=interop-child`. Bind/remove with `removeEventListener` and the exact same handler value; a second child click leaves count unchanged. `fn` is an arrow with no own dynamic `this`; no receiver claim relies on surface `this`. | Wrong receiver, lost listener identity, duplicate call or continued call after removal fails. Remove the listener and page nodes in cleanup. HF-02; callback/compiler mismatch routes through CDC to compiler/host owner. Source precedent is `test/surface/js-interop_test.lykn:21–28`, not runtime proof. |
| Abort and Promise finalization | Browser Lykn code starts `fetch` to `/interop/held` with an actual `AbortController.signal`. The server records handler entry but withholds response headers (the handler has not returned `Response`), so the fetch promise itself remains pending. After `GET /interop/held-seen` confirms entry, Lykn calls `controller:abort` with no reason. Use a source `try` / `catch` / `finally`: catch appends `reject:AbortError`, finally appends `finally` exactly once, and the calling async function appends `after-await` after the awaited handler; assert that exact order. Then POST `/interop/held-seen` to release the server gate; record its late response attempt separately. `/interop/receipts` returns both browser and server records. | A resolved fetch followed by body-read rejection, EOF substitute, custom abort reason, wrong order, skipped/double finalizer or missing held interval fails. Always release any server gate in `finally`; clear trace/controller after recording. HF-02; unsupported abort/disconnect signal remains explicitly unresolved for CDC/compiler-host re-entry. |
| Async generator, incremental UTF-8 and lock | `GET /interop/utf8` returns `application/octet-stream`, writes byte `C3`, flushes, and withholds `A9`. Lykn acquires the real response body's reader and a surface async generator/`for-await` loop consumes its actual `Uint8Array` chunks. The first observed chunk must be exactly `[C3]`; only then the Lykn caller posts `POST /interop/ack-first`. The server records this ack before writing/flushing `[A9]` and closing. Decode each chunk with native `TextDecoder.decode(chunk, {stream:true})`: first result `""`, second result exactly U+00E9 (`é`), final `decoder.decode()` result `""`, with no U+FFFD. In `finally`, call the reader's real `releaseLock()` and observe `response.body.locked === false`. Record server write/ack timestamps and byte arrays, browser read byte arrays, decoded code points, final-flush text and locked-before/after values. | Coalesced/absent first-read boundary, wrong bytes/order, replacement character, dropped generator yield, non-streaming decode or still-locked body fails. The ack gate prevents the server sending A9 before first-read evidence; use a 10-second timeout and record inability to expose that read as inconclusive, never simulate it. Cancel/close the reader and clear page/server state in `finally`. HF-02; host/compiler mismatch returns through CDC to compiler/host owner. This checks Lykn/Web Streams interop only, not the upstream SSE parser or Arc04. |

Use actual DOM, Fetch, Headers, FormData, AbortController, Promise, TextDecoder
and Web Streams values; only explicit `:any` annotations mark host boundaries.
The references/callback pattern is grounded in the pinned source-home
`docs/guides/06-functions-closures.md` ID-16–19 and
`test/surface/js-interop_test.lykn:21–28`; Promise, abort, async-generator,
`for-await` and stream syntax are grounded in
`docs/guides/07-async-concurrency.md` ID-19, 20, 23 and 27; source
`try/catch/finally` cleanup is grounded in
`docs/guides/03-error-handling.md` ID-11 and
`docs/guides/00-lykn-surface-forms.md` “try / catch / finally.” These are
authored specifications only: none of these routes has been served, compiled
or run.

### Owned compiler and exact workspace tree

Compiler source is the clean
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x` `release/0.6.x` commit
`c12e0da7373079be16b7f06a6cf45687a486242c`; Rust is pinned by its
`rust-toolchain.toml` to 1.97.0. A future S02 worker first records shared source
HEAD/status, `rustup show active-toolchain`, `rustc --version`, `cargo
--version`, actual Deno identity and the CLI version. This commit is locally
available in that checkout, but no current GitHub tracking ref contains it.
Maintainers outside this checkout need an accessible immutable source ref/
artifact at c12e0da or a CDC/Operator-approved re-pin and source comparison
before compiler proof; this note authorizes neither push nor re-pin.

Use one disposable root, `/absolute/probe`, with this exact layout:

```text
/absolute/probe/
  compiler-source/                         # archived exact c12e0da sources
  source-workspace/
    project.json                            # workspace: ./lib/htmx, ./fixture
    lib/htmx/{deno.json,mod.lykn,sse.lykn,helper.lykn}
    fixture/{deno.json,server.lykn,native-interop.lykn}
    target/lykn/{build,dist}/htmx-fixture/
  source-broken/
    project.json                            # workspace: ./lib/htmx-broken-sibling-control
    lib/htmx-broken-sibling-control/{deno.json,mod.lykn}
    target/lykn/{build,dist}/htmx-broken-sibling-control/
  consumer-good/
    deno.json                                # workspace: ./target/packages/htmx-feasibility
    none.lykn, root.lykn, root-sse.lykn
    target/packages/htmx-feasibility/       # unmodified staged lykn dist output
    target/lykn/{none,root,root-sse}.js
  consumer-broken/
    deno.json                                # workspace: ./target/packages/htmx-broken-sibling-control
    main.lykn
    target/packages/htmx-broken-sibling-control/
    target/lykn/main.js
  target/lykn/compiler-c12e0da/debug/lykn
```

`source-workspace/project.json` lists `./lib/htmx` and `./fixture` as Lykn
workspace members. `lib/htmx/deno.json` is the proposed `@fixture/htmx-feasibility`
runtime package with `. -> ./mod.js` and `./sse -> ./sse.js`; `helper.lykn` is
imported with the proven `./helper.js` spelling. The fixture member is
`@fixture/htmx-fixture` and owns both real source files. The two consumers are
siblings of `source-workspace`, not directories inside it. This follows the
old executed fixture's actual consumer `deno.json` shape (`workspace` array
pointing to `./packages/htmx-feasibility`) while relocating the staged package
under the explicitly ignored `target/packages/` subtree.

From `/absolute/probe`, after S02 issuance, create the compiler snapshot and
build to the owned target. The shared release source stays untouched:

    mkdir -p compiler-source
    git -C /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x archive --format=tar c12e0da7373079be16b7f06a6cf45687a486242c | tar -xf - -C compiler-source
    CARGO_TARGET_DIR=/absolute/probe/target/lykn/compiler-c12e0da cargo +1.97.0 build --offline --manifest-path compiler-source/Cargo.toml --locked -p lykn-cli --bin lykn

The binary is `/absolute/probe/target/lykn/compiler-c12e0da/debug/lykn`.
Record its SHA-256 and `--version`. Offline Cargo is the cached first route; if
it reports a missing cached crate, preserve the exact result and, after S02
issuance, retry the same locked command without `--offline` to permit normal
Cargo retrieval. Do not install or switch toolchains. Missing pinned compiler
tooling returns the affected HF row to CDC/Operator with the actual result and
re-entry. The historical v2 CLI/Deno versions are not current compiler proof.

### Build, serve and stage from the specified cwd

From `/absolute/probe/source-workspace` run separately:

    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn build
    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn dist

Inspect actual output and generated package files under
`target/lykn/build/htmx-feasibility/`, `target/lykn/dist/htmx-feasibility/`,
and `target/lykn/build/htmx-fixture/`; do not author generated JS or package
descriptors. Run the real Lykn-authored fixture server from this same cwd with
Deno after recording its binary identity. Bind only `127.0.0.1:8115`; grant
network access only to that loopback address/port and read access only to the
frozen upstream `dist/` plus
`/absolute/probe/source-workspace/target/lykn/build/htmx-fixture/`. Its `GET /`
page loads compiled `GET /interop/native-interop.js`; the source server serves
the exact C1 `/interop/*` routes and the three frozen upstream assets for
Sentinels A–C. Do not serve an invented htmx/SSE implementation. From
`/absolute/probe/source-workspace`, the proposed server command uses only the
required loopback and fixture/upstream read permissions:

    deno run --config ./project.json --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist,/absolute/probe/source-workspace/target/lykn/build/htmx-fixture target/lykn/build/htmx-fixture/server.js

The C1 server lives in the `@fixture/htmx-fixture` workspace member, so `lykn
build` generates it beneath `target/lykn/build/htmx-fixture/`. The source
workspace's `lib/htmx/deno.json` remains only a proposed isolated shape; current
release/0.6.x metadata exposes root `./mod.js` only. Any build, server, asset,
or staging failure is retained at its actual phase; no output is copied from
the v2 fixture.

From `/absolute/probe/source-broken`, separately run the same pinned `lykn
build` and `lykn dist`. Its member `@fixture/htmx-broken-sibling-control`
contains a surface-Lykn root import to a deliberately absent generated sibling.
Stage only its actual generated dist package into the independent
`consumer-broken/target/packages/htmx-broken-sibling-control/`; if build or
dist rejects the import earlier, retain that phase and do not synthesize a
package. The good fixture/package remains intact.

The source-broken cwd commands are:

    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn build
    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn dist

### Fresh sibling consumers, exact cwd/config and commands

Each consumer has an authored `deno.json` with the old fixture's `workspace`
array shape: `consumer-good/deno.json` contains
`{"workspace":["./target/packages/htmx-feasibility"]}` and
`consumer-broken/deno.json` contains
`{"workspace":["./target/packages/htmx-broken-sibling-control"]}`. Directly
copy the actual generated dist package to the exact target path shown above.
The good copy stays unchanged and present across no-import, root and root+SSE.
The broken consumer imports `@fixture/htmx-broken-sibling-control` from
`main.lykn`.

Run all good-case commands from `/absolute/probe/consumer-good`; all paths are
relative to that cwd and all Deno commands use `--config ./deno.json`:

    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn compile none.lykn -o target/lykn/none.js
    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn compile root.lykn -o target/lykn/root.js
    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn compile root-sse.lykn -o target/lykn/root-sse.js
    deno info --json --config ./deno.json --no-npm --no-remote target/lykn/none.js
    deno run --config ./deno.json --no-npm --no-remote target/lykn/none.js
    deno bundle --config ./deno.json --platform browser --format iife --sourcemap external --no-npm --no-remote -o target/lykn/none.iife.js target/lykn/none.js
    deno info --json --config ./deno.json --no-npm --no-remote target/lykn/root.js
    deno run --config ./deno.json --no-npm --no-remote target/lykn/root.js
    deno bundle --config ./deno.json --platform browser --format iife --sourcemap external --no-npm --no-remote -o target/lykn/root.iife.js target/lykn/root.js
    deno info --json --config ./deno.json --no-npm --no-remote target/lykn/root-sse.js
    deno run --config ./deno.json --no-npm --no-remote target/lykn/root-sse.js
    deno bundle --config ./deno.json --platform browser --format iife --sourcemap external --no-npm --no-remote -o target/lykn/root-sse.iife.js target/lykn/root-sse.js

From `/absolute/probe/consumer-broken`, compile and invoke each actual outcome
separately with its own config and exact `main.js` path:

    /absolute/probe/target/lykn/compiler-c12e0da/debug/lykn compile main.lykn -o target/lykn/main.js
    deno info --json --config ./deno.json --no-npm --no-remote target/lykn/main.js
    deno run --config ./deno.json --no-npm --no-remote target/lykn/main.js
    deno bundle --config ./deno.json --platform browser --format iife --sourcemap external --no-npm --no-remote -o target/lykn/main.iife.js target/lykn/main.js

Record actual output and exit for every command, even when an earlier
resolution step fails. The good case graph/bundle/runtime must distinguish no
package modules/markers, root plus helper, and root+SSE+helper. The broken case
must report its real missing module/export and actual rejection phase. Inspect
complete bundled bodies; source-map names alone prove neither absence nor
retention. Do not edit generated package/output files. No loops or helper
scripts.

Use the same unmodified-upstream-browser receipt as the behavior reference. Later
format obligations are separate future assertions:
- cold ESM without browser globals;
- actual browser ESM activation and separate classic global activation;
- extension registration and core-before-SSE load order using actual upstream
  global registration behavior; duplicate registration, repeated module load and
  separate host-instance behavior;
- presence/content of actual generated declaration/notices, while useful type
  quality remains Arc05-owned.

The README attribution is local Lykn source guidance, not upstream
documentation: `lib/htmx/README.md` in the named
`release/0.6.x` worktree at immutable commit
`c12e0da7373079be16b7f06a6cf45687a486242c`. This current README describes cold ESM browser-guarded activation, a distinct
browser.js global entry and a Deno --format iife classic recipe. Upstream forms
are established only by the three exact htmx dist assets above. The accepted v2
scratch fixture included root and SSE in a Deno shape but its npm descriptor
omitted SSE; it is historical, not this compiler/package proof.

Portability boundary: this local source commit is not currently contained by a
GitHub tracking ref. A maintainer outside the named checkout must first obtain
an accessible immutable source artifact/ref containing c12e0da, or obtain
explicit CDC/Operator authority for a source re-pin and compare the relevant
compiler/package sources before beginning compiler proof. No push or implicit
re-pin is authorized.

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
