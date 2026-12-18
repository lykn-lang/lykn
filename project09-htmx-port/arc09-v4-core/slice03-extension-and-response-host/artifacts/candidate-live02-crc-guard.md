# Candidate ESM live guard02: independent CRC receipt

Date: 2026-12-18. GET-only asset and zero-state guard for root's separate candidate ESM browser run. CRC did not launch a browser, execute the candidate JavaScript, or POST to any app route.

## Server and request identity

Used the clean CC-owned parked process from `/private/tmp/lykn-p09-s03-candidate-live02/manifest.md` (manifest SHA-256 `6e66271b61a8b7ee67e200f111a8bc7bcc9707f41361200ae18ec641df2fbb84`): PID `36786`, session `14607`, loopback `127.0.0.1:8139`, CWD `/private/tmp/lykn-p09-s03-candidate-live02/serve-root`, explicit server-only config `/private/tmp/lykn-p09-s03-candidate-live02/deno.json`, and separate owned local-only lock path `/private/tmp/lykn-p09-s03-candidate-live02/server.lock` (not materialized). No `--no-lock` or `--no-config` was used. Served page URL was `http://127.0.0.1:8139/?mode=candidate-esm&runId=native&nonce=candidate04-esm02`.

All requests below were HTTP GETs to the manifest-allowed page/module graph or state endpoints. Nothing was sent to `/stream`, `/gate`, or a control route. `candidate/browser.js` was not requested; it is a bundle input, not an imported route in this ESM graph.

## Before and after state

Before page/assets, `/health` returned HTTP 200 with `{"ok":true,"streams":0,"ingress":0}` and `/receipts` returned HTTP 200 with empty ingress, arrivals, receipts and streams. After all GETs, the same two results returned. Each before/after body is byte-identical by SHA-256:

- Health body `/private/tmp/candidate-live02-crc-health-before.json` and `-after.json`: `8af99003f9de8916f72e4bcad1732abaec27e4ab277fbfeaf6a04e31520e199d`.
- Receipts body `/private/tmp/candidate-live02-crc-receipts-before.json` and `-after.json`: `dd3faba76d17e7bbff0644b14e4ed46623a704025c9612d5b51092b0df35a35c`.
- Headers for each response were preserved as corresponding `.headers` files in `/private/tmp`.

## Root page and actual candidate ESM module graph

The root page returned HTTP 200. Captured body `/private/tmp/candidate-live02-crc-page.body`, SHA-256 `31d1c23a45b430835bdd9643c55960ae90d0089cd7ad491faebe57de1bd5c85f`, renders `candidate-esm`, run `native`, nonce `candidate04-esm02`, numeric default timeout `500`, and the expected `/stream?runId=native` form. It loads `/assets/candidate-entry.js` as a module.

The candidate entry imports default and named `htmx` from `/candidate/mod.js`, imports `activateHost`, checks default/named identity, explicitly assigns `globalThis.htmx = htmx`, then activates the host. This documents the consumer's actual global mount. It does not claim the staged ESM package naturally installs a global or that the pre-assignment global was absent; the cold workspace consumer separately proves absence in a non-browser import.

All requested graph modules returned HTTP 200 with `text/javascript` responses and their served body hashes match the frozen candidate manifest:

| Route | Captured body | SHA-256 |
| --- | --- | --- |
| `/assets/candidate-entry.js` | `/private/tmp/candidate-live02-crc-candidate-entry.body` | `67b98ef5c86b631094f2102b672da6d580dac74fff44aad888811f69925975b6` |
| `/assets/activate-host.js` | `/private/tmp/candidate-live02-crc-activate-host.body` | `b828095c8299043eaad7554054a5f567dbda93194d9c491f499a6a5626abc63f` |
| `/candidate/mod.js` | `/private/tmp/candidate-live02-crc-candidate-mod.body` | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| `/candidate/runtime.js` | `/private/tmp/candidate-live02-crc-candidate-runtime.body` | `fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764` |
| `/candidate/v4-runtime.js` | `/private/tmp/candidate-live02-crc-candidate-v4-runtime.body` | `4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad` |
| `/candidate/v4-hcon.js` | `/private/tmp/candidate-live02-crc-candidate-v4-hcon.body` | `1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7` |

The active server entry and its configured module graph were local-only; the explicit owned lock path remained absent. Startup stderr is the manifest's 36-byte Listening line; there were no package downloads or automatic dependency notices.

## Guard disposition

The page and every actual ESM graph module served exactly the frozen bytes, and GET-only pre/post counters stayed at zero. This clears the independent static/root-page guard for root's candidate ESM run. It does not constitute browser execution, runtime API acceptance, a candidate IIFE/browser result, or closure of any remaining RF row. Root alone owns and performs IAB.
