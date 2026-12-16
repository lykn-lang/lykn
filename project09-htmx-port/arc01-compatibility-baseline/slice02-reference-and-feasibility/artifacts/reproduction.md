# Reference and feasibility reproduction

The public fixture and accompanying graph receipts use a neutral
`@fixture/` namespace. Historical build digests identify the original
outputs at the historical planning revision.

The [inventory](../../slice01-upstream-contract/artifacts/manifest.md) pins
the upstream runtime and license inputs. These are comparison fixtures written
in surface Lykn. They exercise a deliberately small subset of the inventory.

## Toolchain and inputs

- Lykn CLI 0.6.0 built offline and locked from release/0.6.x
  `2d0470ea3ecddfe63bad77eeb062815021bf7314` with
  `cargo +1.100.1 build --offline --locked -p lykn-cli --bin lykn`.
  Binary SHA-256 `0db5a0b6f9a59e8fee4fbe813187cb3c7a1fde41f93cb984b243f8ca7eeb5a5d`.
  The checked-in Rust toolchain pin is 1.97.0. It was unavailable, so this
  run used installed Rust 1.100.1.
- Deno 2.9.6 on Darwin arm64, V8 15.0.245.2-rusty and TypeScript 6.0.3.
  Binary SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
- Deno uses native esbuild 0.25.5 for the bundling commands. For offline
  reproduction seed an isolated `DENO_DIR` with the tool's real download
  at `dl/esbuild-0.25.5-1/esbuild-darwin-arm64`, executable, SHA-256
  `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.
  The first empty-cache bundle attempted this download. The final runs used
  the seeded cache with both remote and npm module resolution disabled.
- Browser surface exercised here is the ChatGPT in-app browser. The receipt
  identifies the surface but does not contain its engine build. Browser support
  claims require a recorded matrix at the release gate.

## Build, stage and consume

Copy [fixtures](fixtures/) to a clean scratch directory, work from that
directory, and put the pinned `lykn` and `deno` on PATH. The fixture uses
`./lib/htmx` and a scratch package name, `@fixture/htmx-feasibility`.

```sh
lykn build
lykn dist
mkdir -p consumer/packages consumer/out evidence/bundles evidence/graphs
cp -R target/lykn/dist/htmx-feasibility consumer/packages/
for case_name in none core both; do
  lykn compile "consumer/$case_name.lykn" -o "consumer/out/$case_name.js"
  deno run --config consumer/deno.json --no-npm --no-remote "consumer/out/$case_name.js"
  deno info --json --config consumer/deno.json --no-npm --no-remote \
    "consumer/out/$case_name.js" > "evidence/graphs/$case_name-resolved.json"
  deno bundle --config consumer/deno.json --platform browser --format iife \
    --sourcemap external --no-npm --no-remote \
    -o "evidence/bundles/$case_name.iife.js" "consumer/out/$case_name.js"
done
```

The generated Deno export map contains `.` → `./mod.js` and
`./sse` → `./sse.js`. In order, the consumer outputs are
`no-entrypoint-imported`, `core-consumer:root:sibling-helper-retained` and
`both-consumer:root:sibling-helper-retained:sse:sibling-helper-retained`.
The resolved graphs include 0, 2, and 3 package modules respectively, excluding
the consumer. Inspect the [bundled bodies](observed/bundled-bodies.md) alongside
the [resolver output](observed/graphs/) and runtime results. The retained
package bodies have the same counts. Replay the packaged port with its
application build in Arc05.

Use a second fresh copy of [control](fixtures/control/) for the missing-sibling
case. Its build and dist succeed, and its staged consumer rejects the unresolved
relative dependency.

```sh
cd control
lykn build
lykn dist
mkdir -p consumer/packages
cp -R target/lykn/dist/htmx-broken-sibling-control consumer/packages/
lykn compile consumer/main.lykn -o consumer/main.js
deno info --json --config consumer/deno.json --no-npm --no-remote consumer/main.js
deno run --config consumer/deno.json --no-npm --no-remote consumer/main.js
```

The final command must exit 1 with `Module not found` naming `missing.js`.

## Browser replay

In the scratch fixture, adjust `root`, `upstream-core` and `upstream-sse` in
`fixture/server.lykn` to the absolute paths for your copy, the core 2.0.11
`dist/htmx.min.js`, and SSE 2.2.4 `dist/sse.js` respectively. Verify these
scripts against the linked inventory, then run the build from the scratch root.

```sh
lykn build
deno bundle --no-config --platform browser --format iife --sourcemap external \
  --no-npm --no-remote -o evidence/bundles/browser-classic.iife.js \
  target/lykn/build/htmx-fixture/browser.js
deno check --no-config target/lykn/build/htmx-fixture/browser.js \
  target/lykn/build/htmx-fixture/reference-observer.js \
  target/lykn/build/htmx-fixture/server.js evidence/bundles/browser-classic.iife.js
deno run --no-config --allow-net=127.0.0.1:8115 \
  --allow-read=ABSOLUTE_SCRATCH,ABSOLUTE_CORE_SCRIPT,ABSOLUTE_SSE_SCRIPT \
  target/lykn/build/htmx-fixture/server.js
```

Open `http://127.0.0.1:8115/reference`, then `/lykn`, then `/lykn-classic`
in the in-app browser. Use a fresh server for the classic page so its shared
Lykn route counter starts at zero. Check `initial target` and click **Load
fragment** once per page. Inspect target, sibling, absence of the decoy,
message and closed state. Read `/observations-reference` or
`/observations-lykn` to check that the route retained one EventSource request
after close. The [captured browser evidence](observed/browser/) includes both
server builds and post-close reads. The initial and final Lykn ESM client have
the same hash. The reference observer was tightened later to attribute only
GET swaps to the HTTP status field. The original reference result is based on
its actual target, sibling, decoy and SSE DOM observations.

Replay the stored receipt with its original and a changed expected value to
test the comparator. The deliberately changed expectation exits 1.

```sh
jq -e --arg expected selected-fragment-v1 \
  '[.reference,.lykn,.classic] | all(.fragment == $expected and .sibling == "sibling-untouched" and .decoys == 0 and .message == "fixture-message-v1" and (.streamStatus | startswith("closed;")) and (.streamStatus | contains("event requests=1")))' \
  observed/browser/browser-receipt.json
```

## Compiler finding

The initial inline one-arm `if` in an arrow callback emitted
`=> if (...)`. The [exact emission](observed/attempts/browser-invalid-if-callback.md)
failed `deno check --no-config` with `SyntaxError: Expression expected` at
line 29, column 49. The expression-form `?` compiled and passed the browser
runs. Keep this case for a focused compiler diagnosis if the port needs
statement syntax in that position. This arc leaves the release source intact.
