# S03 browser and staging checks

On December 23, 2026 the coordinator used the in-app browser on
loopback. The page combined the real default classic dist with separate
ESM and classic **test bundles**. Each test constructs and verifies a
generic Receipt through a forwarding module as Bill, checks both hidden
exports and requires the ordinary compiler to reject the resulting v2
graph. The test neither runs a producer to discover its interface nor
publishes an entry.

The final page read as follows.

| Observation | Value |
| --- | --- |
| Ordinary script executions | 1 |
| Private classic bundle | passed |
| Private ES module | passed |

Each bundle logged the same ordinary compiler diagnostic.

```text
typeInterfaces: envelope requires exactly schema, version, runtimeAbi, currentModuleId, modules
```

The earlier probe searched for v1 in the exception. It threw its own
test error twice because the envelope check runs before version
selection. Compare probe-v1.lykn with probe.lykn. The first draft also
lacked the callback parameter type. Keep the actual ordinary rejection
until S04 improves the selection message. The static test server served
only the four named files and was stopped after the check.

## Size and isolation

| Product | Minified bytes | Gzip bytes |
| --- | ---: | ---: |
| Ordinary DD-37 | 393,673 | 114,406 |
| ESM with test driver | 417,512 | 119,893 |
| Classic with test driver | 417,523 | 119,901 |

The ordinary entry grew 315 gzip bytes from 114,091 on the release.
There are 282 bytes left under the unchanged 112 KiB hard limit.
Only the ordinary DD-37 reading is a budget comparison. The other
two measurements include the test driver and use gzip -9n. The
ordinary entry, dependencies, budget script and package declarations
are unchanged. The private producer diagnostic string appears in
each test bundle and is absent from the ordinary dist.

## Reproduction

Build and stage from the reviewed source. Use Deno 2.7.7 on PATH
for make bundle-size-check and bin/lykn build --browser. Use the
workspace Deno for ordinary checks. Compile page/probe.lykn to main.js
with the accepted CLI. Place a fresh copy of the staged dist lang in
products/lang and copy host-invocation-browser.js over host-invocation.js
in that scratch copy only. Place the current cached astring 1.9.0
ESM file at products/astring/astring.mjs. Use the already installed
native esbuild 0.27.4. No new dependencies are required.

```sh
esbuild main.js --bundle --platform=browser --format=esm --minify \
  --alias:lang=./products/lang --alias:astring=./products/astring/astring.mjs \
  --outfile=module.js --metafile=module.json
esbuild main.js --bundle --platform=browser --format=iife --minify \
  --alias:lang=./products/lang --alias:astring=./products/astring/astring.mjs \
  --outfile=classic.js
```

Put page/index.html and the untouched dist/lykn-browser.js alongside
these files. Compile page/serve.lykn. Run the server from that scratch
folder with Deno, --no-config --cached-only, read access to index.html,
module.js, classic.js and lykn-browser.js and net access only to
127.0.0.1:58435. Open /index.html. The expected output hashes for
the reviewed run are in page/test-pv04/outputs.sha256. The packaged
opt-in route and its eventual cost remain with S04.
