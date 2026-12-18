# S03 clean candidate ESM parked-server manifest

Date: 2026-12-18. This server uses a new scratch root directly under /private/tmp, outside candidate-package04 and its Deno configuration. It serves the exact copied freeze04 HTML/host/server and actual candidate dist/IIFE inputs. It is a GET-only CRC guard process; root exclusively owns any browser action.

## Process and exact command

- Candidate ESM page URL: http://127.0.0.1:8139/?mode=candidate-esm&runId=native&nonce=candidate04-esm02
- PID 36786; tool session 14607; only listener on 127.0.0.1:8139.
- CWD: /private/tmp/lykn-p09-s03-candidate-live02/serve-root
- Environment: DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir
- Explicit server-only config: /private/tmp/lykn-p09-s03-candidate-live02/deno.json, SHA-256 5f1c69e365acfb48147f4f9c2806b4228ba91f920fc7723b25185e275bd29537; it has no workspace/import map.
- Owned lock path: /private/tmp/lykn-p09-s03-candidate-live02/server.lock. It did not materialize for this local-only server graph; no lock was fabricated. No --no-lock or --no-config flag was used.
- Exact argv: /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config /private/tmp/lykn-p09-s03-candidate-live02/deno.json --lock /private/tmp/lykn-p09-s03-candidate-live02/server.lock --allow-net=127.0.0.1:8139 --allow-read=/private/tmp/lykn-p09-s03-candidate-live02/serve-root,/private/tmp/lykn-p09-s03-candidate-live02/upstream,/private/tmp/lykn-p09-s03-candidate-live02/candidate-dist,/private/tmp/lykn-p09-s03-candidate-live02/htmx-classic.js /private/tmp/lykn-p09-s03-candidate-live02/serve-root/main.js 8139 /private/tmp/lykn-p09-s03-candidate-live02/upstream/dist /private/tmp/lykn-p09-s03-candidate-live02/upstream/src/ext/hx-sse.js /private/tmp/lykn-p09-s03-candidate-live02/candidate-dist /private/tmp/lykn-p09-s03-candidate-live02/htmx-classic.js
- Logs: /private/tmp/lykn-p09-s03-cc/logs-refinement02/candidate-live02.stdout (empty) and candidate-live02.stderr (36-byte Listening line); stderr SHA-256 8197776b4f21999f542aa4c3e778edbd8e5061fde5b1be974d7eed1b74123d49.
- No HTTP/app/browser request was sent by the launcher. CRC is authorized to GET only /health, /receipts, the candidate ESM page URL above, /assets/candidate-entry.js, /assets/activate-host.js, /candidate/mod.js, /candidate/runtime.js, /candidate/v4-runtime.js, /candidate/v4-hcon.js, /candidate/classic.js, /upstream/htmx.esm.js, /upstream/htmx.js, and /upstream/hx-sse.js. /candidate/browser.js is not a route and is not loaded by the candidate ESM graph; the previous mistaken probe was preserved, not added to this route set.
- Previous candidate-live01 (session 40388/PID35442) was stopped and port-checked free. Its auto-discovered ancestor config/lock rewrite, logs and incomplete CRC captures remain preserved at candidate-package04/candidate-live01; that scratch lock was not restored. This clean process is a new root and its exact files/hashes below match the reviewed package inputs.

## Exact served input inventory

- Server main.js: 36a7814630242c6122ce443e5bf019a39b14ccfa09f6043c94d2701bfdea9ee9.
- Served fixture/index.html: bbf98495522faa9594bd8a8a51b1a696f048811e35a6e6ea97e39943474c1160.
- Candidate ESM entry: 67b98ef5c86b631094f2102b672da6d580dac74fff44aad888811f69925975b6.
- Candidate classic entry: 4a8dab91cae1fb4369221e2d94850e5627e8c6d3aad708b26c7f7ec5f54e4469.
- Host activation: b828095c8299043eaad7554054a5f567dbda93194d9c491f499a6a5626abc63f.
- Candidate dist descriptor deno.json: a0413699d832483f816a3281d929978e9a76807b35fe4280643b5fd4a4d98e63.
- Candidate mod.js: 89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc.
- Candidate runtime.js: fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764.
- Candidate v4-runtime.js: 4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad.
- Candidate v4-hcon.js: 1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7.
- Candidate browser.js: ccf1fb788a58ef218eff56f3c04b8821a9b69a6b9337f94b3a0a17032492673c (present as package input, but not a candidate ESM route).
- Actual generated classic IIFE: 6d4ce7cf8a8b9b6a9ede3ae998f4f3801818ac221a14113006dab242e7f49c61.
- Pinned upstream ESM core: de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83.
- Pinned upstream classic core: 2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3.
- Original upstream SSE: e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39.

The candidate ESM entry imports staged root default and named htmx exports, asserts their reference identity, then explicitly assigns that same object to globalThis.htmx for host activation. This is documented consumer setup and does not claim natural root global behavior or pre-state capture.
