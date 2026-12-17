# C candidate delta map

Baseline: `/private/tmp/lykn-p09-v4-s02-final-workspace.20261216/source-workspace`, original manifest `dd631bd62ec686a8ca0939b60c5b9db58016af0ed764683140a85580cf2a3ec8` (115/115 verified).
Candidate: `/private/tmp/lykn-p09-v4-s02-streams.iteration07.20261216/source-workspace`.

## Surface source changes

Modified:
- `fixture/server-streams.lykn`: both C JSON routes call the C reader; callback records actual request URL/method/path/run and cleanup facts; persistent server gates first frame on actual release, marks the held first request, guards duplicate-before-release and validates ACK.
- `fixture/streams-observer.lykn`: installs actual initial body after:process observer at module evaluation; snapshots message/close event fields before awaits; registers finite and persistent listeners only after SSE readiness; processes only the finite/persistent controls, leaves initial body processing untouched, gates persistent activation and provides a disabled initial-release UI control.
- `fixture/streams-classic-entry.lykn`: caught nonblocking startup waits for actual body processing, then installs handlers and activates the persistent source.
- `fixture/streams-esm-entry.lykn`: observer import precedes htmx core; caught nonblocking startup waits for body processing, loads SSE, installs handlers, then activates the persistent source.

Added:
- `fixture/streams-body-reader.lykn`: C-only real request stream reader, copied separately from the unchanged B/D shared helper; bounded 5s body deadline and 1s awaited cancel; observed error/cancel/release/locked diagnostics reach actual server receipt.
- `fixture/streams-protocol-client.lykn`: source-Lykn Deno.connect protocol client sends held Content-Length 400 POSTs to both C routes, keeps the socket open while an independent GET observes cleanup, records actual TCP response bytes/status/error/timing, and closes in `finally`.

## Generated output delta

Modified build JS: `target/lykn/build/htmx-fixture/server-streams.js`, `streams-observer.js`, `streams-classic-entry.js`, `streams-esm-entry.js`.
Added build JS: `target/lykn/build/htmx-fixture/streams-body-reader.js`, `streams-protocol-client.js`.

Modified dist JS: the same four modified fixture modules above under `target/lykn/dist/htmx-fixture/`.
Added dist JS and declarations: `target/lykn/dist/htmx-fixture/streams-body-reader.js`, `streams-body-reader.d.ts`, `streams-protocol-client.js`, `streams-protocol-client.d.ts`.
Modified generated `.build-stamp` files: `target/lykn/dist/htmx-feasibility/.build-stamp` and `target/lykn/dist/htmx-fixture/.build-stamp`.

The complete recursive `diff -qr` output is `records/baseline-to-candidate-diff.txt` (expected exit 1 because differences exist). The candidate has 123 files and 135 complete tree paths. Complete per-file SHA-256 manifest: `records/source-output-manifest.sha256`; complete sorted tree inventory: `records/source-output-tree-inventory.txt`. Hashes for both are recorded in `records/candidate-freeze.md`. No other baseline source/output path differs.
