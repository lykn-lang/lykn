# CRC final replay direct command record

Scratch root: `/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216`.
Source cwd for full workspace gates: `source-workspace/`.
Consumer commands run in their named sibling cwd. No server/browser was started.
Every listed command had stdout, stderr, and exit status saved under `records/`.

## Tool identity

- `/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn --version` — `lykn 0.6.0`; executable SHA in `tool-identities.sha256`.
- `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno --version` — Deno 2.9.6.
- Copied verified esbuild executable `consumer-good-deno-dir/dl/esbuild-0.25.5-1/esbuild-darwin-arm64 --version` — 0.25.5; same exact executable copied into `consumer-broken-deno-dir`.

## Full workspace

From `source-workspace/`, the exact commands were:

```text
/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn fmt --check fixture/*.lykn lib/htmx/*.lykn
/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn check fixture/*.lykn lib/htmx/*.lykn
/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn lint .
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn build
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn dist
```

Each exited 0. The direct Deno checks from the workspace used:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config=fixture/deno.json --lock=../records/deno.lock --no-remote --no-npm [19 supported generated module paths listed below]
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config=fixture/deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/build/htmx-fixture/esm-entry.js target/lykn/build/htmx-fixture/delivery-esm-entry.js target/lykn/build/htmx-fixture/racehistory-esm-entry.js target/lykn/build/htmx-fixture/streams-esm-entry.js
```

Supported paths: `target/lykn/build/htmx-feasibility/{helper,mod,sse}.js` and fixture `browser-observer.js`, `classic-entry.js`, `delivery-classic-entry.js`, `delivery-negative-entry.js`, `delivery-observer.js`, `delivery-server.js`, `native-interop.js`, `racehistory-classic-entry.js`, `racehistory-observer.js`, `racehistory-server.js`, `receipt-body-reader.js`, `server-stageb.js`, `server-streams.js`, `server.js`, `streams-classic-entry.js`, and `streams-observer.js`. The 19-root command exited 0. The four ESM-root command exited 1 with the recorded TS2307 diagnostics. An additional exploratory command also included `delivery-esm-bridge-a.js` and `delivery-esm-bridge-b.js`; it exited 1 on the browser-route import and is separately captured in `deno-check-supported.{stdout,stderr,exit}`.

## Good consumer

All commands are from `consumer-good/`. The three actual Lykn invocations were:

```text
/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile none.lykn -o target/lykn/none.js
/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile root.lykn -o target/lykn/root.js
/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile root-sse.lykn -o target/lykn/root-sse.js
```

For each `none`, `root`, and `root-sse`, the actual pinned Deno commands were separately invoked as follows, substituting that filename:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/consumer-good-deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno info --json --config ./deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/<name>.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/consumer-good-deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config ./deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/<name>.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/consumer-good-deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno bundle --platform browser --format iife --sourcemap external --config ./deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/<name>.js -o target/lykn/<name>.iife.js
```

All nine Deno invocations exited 0. Actual raw triplets are `consumer-good-{none,root,root-sse}-{info,run,iife}.{stdout,stderr,exit}`.

The checkJs config/bad-call invocations were:

```text
/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile bad-call.lykn -o target/lykn/bad-call.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config ./checkjs.deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/root.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config ./checkjs.deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/root-sse.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config ./checkjs.deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/bad-call.js
```

The compile and positive checks exited 0; the bad-call check exited 1 with TS2349. Output triplets are `consumer-good-bad-call-compile.*` and `deno-checkjs-{root,root-sse,bad-call}.*`.

## Broken sibling

From `source-broken/`:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn build
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/deno-dir /private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn dist
```

Both exited 0. From `consumer-broken/`:

```text
/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile main.lykn -o target/lykn/main.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/consumer-broken-deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno info --json --config ./deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/main.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/consumer-broken-deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config ./deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/main.js
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216/consumer-broken-deno-dir /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno bundle --platform browser --format iife --sourcemap external --config ./deno.json --lock=../records/deno.lock --no-remote --no-npm target/lykn/main.js -o target/lykn/main.iife.js
```

Compile/info exited 0; run/IIFE exited 1 on `missing.js`. Raw files are `source-broken-{build,dist}.*` and `consumer-broken-{compile,info,run,iife}.*`.

One first `lykn compile none.lykn` attempt did not execute: shell output redirection used a nonexistent `../../records` path. The exact failed path message was returned by the tool; corrected direct invocation with `../records` then exited 0. No source/output changed.
