# S06 iteration06 author return

## Scope and commit

Implemented the five existing response-fixture cases for placement aliases and `textContent`, with one per-case state record, strict request/body maps, native lifecycle/DOM/resource predicates, and the existing ordered 3-ACK protocol. Scope is exactly the four assigned fixture files. No product runtime, package, entry, reader, or unit-test source changed.

- Commit: `393f91391e11e2a9820ca4656d641439f5d4ae16`
- Parent: `2f698487d8f9523691b061a9a631fe7ebf0155af`
- Tree: `0566032daaea8c3136c117647af6969e6361dce3`
- Branch: `codex/project09-arc09-core`
- Worktree: clean after commit. Both required co-author trailers are contiguous.

Frozen source and output pair: `/private/tmp/lykn-p09-s06-cc06/pair02/`.

| Input/output | SHA-256 |
|---|---|
| `source/response-index.html` | `626f950866c21aa8597701aa2504d8b820c29e16af819fbb89fb8d470de358d6` |
| `source/response-host.lykn` | `b2889b7e717a8209dbcf9076aa7745d96bde0c39692bfadb428c6cf81fd2482a` |
| `source/response-server.lykn` | `ca13b179d957fd8deaac1c9e2758a287d8a1160a50fcffab1b04b328bb5cf60a` |
| `source/response-protocol.lykn` | `0c54d7a61ab91bb3dba614b50a6611e4f174178653204d6a89569b603a50c63f` |
| `source/response-reader.lykn` (unchanged) | `d892ed7f0d7e96a59b103a5346f9b407605f5486fc7458ae66d08b3e64370cf6` |
| `emitted/response-host.js` | `84563fc195adb3931e49a56df85b58b49fd91f54eb7ba770e15cbc45ca39ec85` |
| `emitted/response-server.js` | `34f0466c43a3831705d0f7a9f071ba724deac3cbbc22d2af7e24376df4be5a95` |
| `emitted/response-protocol.js` | `875f821658fec4e4246e6baeb8e57b30b03404bd5a6c79634a925c98cbc25db4` |
| `emitted/response-reader.js` (unchanged) | `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554` |

Pair02 was copied from the normal example build outputs. The earlier `pair01` is superseded: it predates the final aggregate-source and held-resource changes and contains an earlier host emission.

## Source → markup → wire → observer map

All five controls are outside their retained targets, start disabled, use the shared `#indicator`, and use `hx-disable="this"`. Each target contains one powered `span` child with `hx-on="response-probe -> null"`; a surrounding parent retains explicit before/after sibling elements. The host records the actual child raw/listener refs after processing, then compares those refs through the request and final DOM. Before-swap checks that the real source button is disabled and present in `ctx.disabledElements`, and that the retained indicator is in `ctx.indicators` with the configured request class active. The existing post-finally callback checks that button and indicator are restored.

| Case | Authored `hx-swap` → task style | Route and exact response | Native DOM/lifecycle oracle |
|---|---|---|---|
| `place-before` | `before` → `beforebegin` | `GET /response/place-before?runId=response`; `<span id="place-before-result">place-before-body</span>` | Result is the parent child between retained left sibling and target; original powered child stays in target. One main task, one before/after-settle pair, one aggregate swap triplet; no cleanup/custom handler. |
| `place-prepend` | `prepend` → `afterbegin` | `/response/place-prepend`; exact corresponding `place-prepend-result` span/body | Result becomes target child 0 before the retained powered child; no cleanup/custom handler. |
| `place-append` | `append` → `beforeend` | `/response/place-append`; exact corresponding `place-append-result` span/body | Retained powered child remains target child 0 and result becomes child 1; no cleanup/custom handler. |
| `place-after` | `after` → `afterend` | `/response/place-after`; exact corresponding `place-after-result` span/body | Result is the parent child between target and retained right sibling; original powered child stays in target. No cleanup/custom handler. |
| `text-content` | `textContent` → `textContent` | `/response/text-content`; `<span id="text-content-result">&lt;b&gt;text-body&lt;/b&gt;</span>` | Target text is literal `<b>text-body</b>`, with no child element/result ID. Original powered child receives exactly one ordered before/after cleanup pair while connected, then is detached/unpowered; fragment retains its one disconnected response node. No custom handler. |

Each wire request is a real GET with `?runId=response`, empty body and null Content-Type; `Accept:text/html`, `HX-Request:true`, `HX-Request-Type:partial`, exact `HX-Source:button#<case>-action`, exact `HX-Target:div#<case>-target`, and the protocol’s current page URL. Each case probes wrong target and wrong source (422 each), then the exact positive response (200/body above), followed by the existing accepted `after-request`, `finally`, and `restored` ACK chain at sequence 0/1/2. The full protocol preserves the earlier delete cutoff and ends at 26 application attempts/arrivals, 33 control/ACK attempts, 24 accepted ACKs, and zero server errors.

## Gates and retained attempts

Pinned compiler `target/release/lykn` and Deno `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno` (Deno 2.9.6, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`).

- From assigned source root, `target/release/lykn check examples/htmx-v4-host/fixture/response-host.lykn examples/htmx-v4-host/fixture/response-server.lykn examples/htmx-v4-host/fixture/response-protocol.lykn` — exit 0. Redirected stream files: `checks/source-check-04.{stdout,stderr}`.
- Same source-root cwd and three `.lykn` paths with `target/release/lykn lint` — exit 0, no findings. Files: `checks/source-lint-04.{stdout,stderr}`. HTML was deliberately excluded from Lykn lint.
- Correct normal example build cwd: `.../examples/htmx-v4-host`. Exact successful command used pinned `PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`, owned `DENO_DIR=/private/tmp/lykn-p09-s06-cc06/deno-build`, and absolute source-root `target/release/lykn build` — exit 0. Raw streams: `checks/example-build-05.{stdout,stderr}`. It emitted `@lykn/htmx-v4-host built in target/lykn/build/htmx-v4-host/`, and all four emitted files rehashed exactly to pair02.
- Pinned Deno `check` on the actual emitted host/server/protocol files — exit 0; `checks/emitted-check-03.{stdout,stderr}`. These exact files were subsequently rehashed and rechecked byte-identical after the pinned final build.
- `git diff --check` — exit 0 before commit; the commit only touched the four allowed paths.

Superseded/incorrect build attempts retained distinctly: a repository-root `lykn build` returned 0 but only built workspace packages, so its subsequent `emitted-check-02` was on stale fixture output and is not applicable. Running from `examples/htmx-v4-host/fixture` returned 1 because that directory has no `project.json`. An example-root call was aborted before dispatch; no command ran. The next example-root build returned 0 before explicit pinning; it emitted the same hashes. The final pinned example-root build above is the applicable build. The initial git commit attempt returned 128 because the sandbox denied creation of the linked-worktree index lock; the same path-scoped commit then succeeded under the narrow repository write boundary. Git identity was read from the existing configuration and not changed.

## Real protocol and receiver lifecycle

Fresh port 8278 had no listener (`lsof` exit 1, empty output). The server and protocol were copied from pair02 into `/private/tmp/lykn-p09-s06-cc06/run8278/`; the exact index was copied under `run8278/fixture/response-index.html`. Their copied hashes match pair02.

Server cwd: `/private/tmp/lykn-p09-s06-cc06/run8278`. Direct pinned command used `DENO_DIR=/private/tmp/lykn-p09-s06-cc06/deno-server`, `deno run --allow-net=127.0.0.1:8278`, and narrow `--allow-read` for only `response-server.js`, `response-reader.js`, and `fixture/response-index.html`, then `response-server.js 8278 "" "" ""`. Owner session 63159; actual `lsof` PID 36721 listened on `127.0.0.1:8278`. The server printed its listening banner to stderr; stdout was empty.

Driver cwd was the same run directory. Direct pinned command used `DENO_DIR=/private/tmp/lykn-p09-s06-cc06/deno-driver`, `deno run --allow-net=127.0.0.1:8278`, a narrow read grant for `response-protocol.js`, the copied driver, and `http://127.0.0.1:8278`. Native driver exit 0; stdout 6,134 bytes, SHA-256 `51512f0560147e9f2838df43c0c5080903af4b8ecd86a78ca0e963654fddfa8d`; stderr empty. The driver itself asserts initial zero state and all old/new request/ACK cutoffs.

After driver completion, the original full `/receipts` was captured once (HTTP 200, 46,292 bytes, SHA-256 `8d37fe67b73ab21b83076b41dc60b97f5d16b5261b164d8e215e3aaf35f46332`) and passive `/health` once (HTTP 200, SHA-256 `8dd49817d2239b5616d6516278ac3978f53c246af9414695fa412783ab6860d5`), with the same counts shown above. Header/status/body/error files are retained in `run8278/`.

The first interrupt attempt against PID 36721 returned 1 (`Operation not permitted`) under the sandbox. The same exact owned-PID interrupt succeeded under narrow escalation (exit 0); owner session 63159 then completed with exit 130. Post-stop `lsof` exited 1 with no listener. No other receiver or browser action was taken by this author.

## Readiness

The exact source/output pair is committed and clean. Independent CRC and Root native/IAB review remain external handoff steps; this return makes no browser acceptance claim. CDC owns staged upstream root 8279 and subsequent receiver handoff.
