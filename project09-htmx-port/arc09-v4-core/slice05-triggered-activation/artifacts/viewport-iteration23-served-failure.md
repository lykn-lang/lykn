# Iteration23 isolated served-graph failure

The independently source/copy-cleared host is at clean
fbe2be6e09368e6c81750d2d4548fc0f8f7d84ad, tree
fc3d526fbddd62bc1caed20b74274d715cb8e0aa. No source was changed during this
isolated served check. No Root native guard, page or viewport program ran.

Root stage is /private/tmp/lykn-p09-s05-viewport-stage23.PfIpfhHI/root.
Its39-entry manifest SHA is
7f9580af3153fcb59ebe228271dbbf877db37b6882ea18b4ea52c90171c2589b.
Only the approved host source/output differ from the rejected22 baseline.
Source/output host hashes are046c80091c1c070c52636801027b32b658694a0463730535f5ccc4e365f84302
and5a2bfa97edf49bfdf4950df185a0d8c3de273b0f8751333bca17d040e8372c0e.

## Actual launch and graph check

CDC launched the actual normal viewport server on isolated127.0.0.1:8253,
with cwd the root above, preserved server-deno.json imports{}, pinned Deno,
owned external DENO_DIR, and exactly17 read paths. The complete actual argv/cwd
are saved in served/process-argv.txt and process-cwd.txt. Those paths cover
server, reader, actual HTML, prelude/host/three entries, upstream pair, six c7
ESM modules and classic IIFE. No broader grant was used. Actual lsof bound
PID93416 to listener8253. The foreground exec session was14563.

One passive pre-check GET /health was HTTP200 with exact
`{"attempts":0,"arrivals":0,"controls":0,"runs":0}`.

The actual check, cwd the staged root, was:

```sh
env DENO_DIR=/private/tmp/lykn-p09-s05-viewport-run23.Bw8Hy1z1/served/check-cache /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check --all --allow-import=127.0.0.1:8253 --config /private/tmp/lykn-p09-s05-viewport-stage23.PfIpfhHI/root/server-deno.json --lock /private/tmp/lykn-p09-s05-viewport-run23.Bw8Hy1z1/served/entry.lock http://127.0.0.1:8253/assets/trigger-viewport-upstream-esm-entry.js http://127.0.0.1:8253/assets/trigger-viewport-candidate-esm-entry.js http://127.0.0.1:8253/assets/trigger-viewport-classic-entry.js > /private/tmp/lykn-p09-s05-viewport-run23.Bw8Hy1z1/served/check.stdout 2> /private/tmp/lykn-p09-s05-viewport-run23.Bw8Hy1z1/served/check.stderr
```

It completed exit1, with empty stdout. Original stderr lists the three actual
entry downloads and reports HTTP500. Server stderr records the native failure:
`staticResponse: return value expected promise, got object`, from emitted254.
This was not a permission denial or a missing import path. The read completed,
a real Response was constructed, and the generated Promise guard rejected it.
The requested entry.lock was absent after this failed check. No lock-based
dependency-integrity claim is made.

One focused direct GET of the same upstream ESM entry then captured actual
HTTP500 headers and body `Internal Server Error` (21 bytes). Curl completed0,
which is transport completion rather than a successful HTTP-status claim.
The captured body SHA ise41656eb2ba6c6293bf6dd928e5a88cdbc50535cab661c1969e0f598e497ed62.
Only the real check entry requests and this focused response were exercised.
The15-route scope is source-proven, not15 independently captured failing GETs.

## Original state, retirement and source finding

Post-check passive health was HTTP200 with the same exact zero body. Native cmp
of before/after bodies returned0. A single following full receipt GET stored
`attempts:[]`, `arrivals:[]` and its own one control. It registered no run.
The full receipt body SHA isbbdb8ce290ea8f71d95e87b9aae98022621dbfcf78699ddc46c83c2fb23ce4ca.

CDC retired only owned session14563/PID93416 with Ctrl-C. The actual tool result
was exit1 with `^C`, preserved without inferring130. Following lsof8253 was empty
and returned1. Complete post-stop39-file checksum returned0. All raw streams,
headers/bodies, argv/cwd and post-check outputs remain in the evidence archive.
The actual post-stop physical inventory also contains39 files.

Actual source241–249 declares async static-response as `:returns :promise`,
then constructs a native Response after awaiting Deno.readTextFile. Its emitted
242–255 guard tests that Response with `instanceof Promise` and throws. All nine
literal asset branches and six candidate filenames await this helper. The async
handle-request caller is already `:returns :any` at254–256, so there is no
second caller Promise guard to remove. The accepted timed-server357–365 uses
`:returns :any` with the same helper body/call pattern.

The independent source-only host review stays accepted within its actual scope.
This real static-delivery failure blocks linkage and every native mode. It is
not a browser/product parity failure. No server correction, graph retry or
viewport action followed. The exact one-line proposal is a separate Operator
decision at the preserved cap.
