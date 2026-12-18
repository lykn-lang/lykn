# Candidate classic live guard02: independent CRC receipt

Date: 2026-12-18. GET-only asset and zero-state guard for root's candidate classic browser run. CRC did not launch a browser, evaluate page scripts, or POST to an application route.

## Server and state

Used the clean CC-owned server in `/private/tmp/lykn-p09-s03-candidate-live02/candidate-classic-manifest.md`, SHA-256 `aa2bf365630ec2c5278cc7fec994cfa94ebae5eb4dfc6456c90963c2098fa05f`: PID `38073`, session `2457`, loopback `127.0.0.1:8139`, CWD `/private/tmp/lykn-p09-s03-candidate-live02/serve-root`, explicit server-only config and task-owned lock path. The page URL was `http://127.0.0.1:8139/?mode=candidate-classic&runId=native&nonce=candidate04-classic02`.

Before and after static GETs, `/health` returned HTTP 200 `{"ok":true,"streams":0,"ingress":0}` and `/receipts` returned HTTP 200 with empty ingress, arrivals, receipts and streams. Before/after bodies are byte-identical: health SHA-256 `8af99003f9de8916f72e4bcad1732abaec27e4ab277fbfeaf6a04e31520e199d`; receipts SHA-256 `dd3faba76d17e7bbff0644b14e4ed46623a704025c9612d5b51092b0df35a35c`. Bodies and headers are retained as `/private/tmp/candidate-classic02-crc-{health,receipts}-{before,after}.{json,headers}`.

## Page, script goal, and loaded bytes

The page returned HTTP 200; captured body `/private/tmp/candidate-classic02-crc-page.body` SHA-256 `cbb09e3251cc6f6ed396c51c0ba15f00f0daa563a77973d9e3b5245925e9ca27`. It renders candidate-classic/native with numeric timeout 500, and script order is the actual candidate IIFE `<script src="/candidate/classic.js">` followed by the module host entry.

The actual candidate artifact at `/candidate/classic.js` returned HTTP 200 `text/javascript; charset=utf-8`, `Cache-Control: no-store`, and exactly matches the Deno-generated IIFE SHA-256 `6d4ce7cf8a8b9b6a9ede3ae998f4f3801818ac221a14113006dab242e7f49c61`. Its captured bytes begin with `(() => {`, contain reachable `globalThis.htmx = htmx`, and have no top-level `import` or `export` statement. The following `/assets/classic-entry.js` module checks the IIFE-installed `globalThis.htmx` exists and passes that actual object to host activation; it does not install a second runtime.

Other loaded scripts returned HTTP 200 `text/javascript; charset=utf-8`, `Cache-Control: no-store`, and expected byte hashes:

| Route | Captured body | SHA-256 |
| --- | --- | --- |
| `/assets/classic-entry.js` | `/private/tmp/candidate-classic02-crc-classic-entry.body` | `4a8dab91cae1fb4369221e2d94850e5627e8c6d3aad708b26c7f7ec5f54e4469` |
| `/assets/activate-host.js` | `/private/tmp/candidate-classic02-crc-activate-host.body` | `b828095c8299043eaad7554054a5f567dbda93194d9c491f499a6a5626abc63f` |
| `/candidate/classic.js` | `/private/tmp/candidate-classic02-crc-candidate-classic.body` | `6d4ce7cf8a8b9b6a9ede3ae998f4f3801818ac221a14113006dab242e7f49c61` |
| `/upstream/hx-sse.js` | `/private/tmp/candidate-classic02-crc-upstream-sse.body` | `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39` |

## Disposition

This clears the independent candidate classic static/script-goal and zero-state guard for root's browser run. It proves exact served bytes and a real IIFE startup shape; it does not prove execution in a browser or any finite host behavior. Root alone owns IAB. No application route was accessed by CRC.
