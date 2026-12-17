# S2 final05 served-root-02 clearance — 2026-12-17

Independent pre-IAB guard only; this is not a native behavior result or RF acceptance.

## Frozen root and provenance

- Served root: `0.6.x/target/lykn/arc09-s02/served-root-02`.
- External relative manifest SHA-256 `2dc52163610b0dde31e0bd463e8cb6787dfff65272f76d9ed028ac3d19ea8834`; all 27 entries verified before root's first IAB.
- Source HEAD `408960e46dad9e581111b71e3e63e7fc42b248ab`; source worktree was clean and source tree `13ea24c38d6818facc5698ab8bdfaff0fd07dcf1` matches the full-gate commit `498eefc3` tree. Full `make check` was author-run once on that tree (not rerun by CRC).
- Source `deno.lock` remained committed hash `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`. Separate owned staged-consumer lock resolution is recorded independently: staged `deno info` resolved its copy from the original lock to `e3778db6b051c820896dcbe04a78b97792c3bda322ab47507e8d745fe685a8e4`; the frozen staged-consumer test used that resolved copy unchanged before/after. It does not alter the source lock or served-root manifest.
- Fresh guard: PID 65883, session 39989, `127.0.0.1:8139`, runId `8e4b5922-6fd4-4ddd-9692-902e4a74dcc3`, URL `/?mode=upstream-esm`. Read-only baseline returned ready=true, profile=default, pageCutoff=0, applicationEntryCount=0. Receipts returned empty entries/completions/acks and empty held receipts; settledCutoff=0.
- Only the 14 explicitly mapped known routes below were independently fetched. All returned HTTP 200 and `text/javascript; charset=utf-8`; each captured body SHA-256 equals the matching local served-root file.

| URL | Local served-root file | Body SHA-256 (HTTP = local) |
|---|---|---|
| `/assets/observer.js` | `target/lykn/build/htmx-v4-example/observer.js` | `1efd31075911fefc251b570748e9d69c73784e50ae0438b85d0572a776b38ddc` |
| `/assets/receipt-reader.js` | `target/lykn/build/htmx-v4-example/receipt-reader.js` | `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554` |
| `/assets/upstream-classic-entry.js` | `target/lykn/build/htmx-v4-example/upstream-classic-entry.js` | `3c1f80ed8ba8f1c989625e9a53f2a464c74ec7115b0086816df3fea899b324a8` |
| `/assets/candidate-classic-entry.js` | `target/lykn/build/htmx-v4-example/candidate-classic-entry.js` | `ebded7324abb07e2c5466d45fea3c6b29429c10104f9edf9c87d76144547349b` |
| `/assets/upstream-esm-entry.js` | `target/lykn/build/htmx-v4-example/upstream-esm-entry.js` | `01f7fa9af2dedc9967a9d1c843884703d433ea7221b7cc977c3047f79102a29f` |
| `/assets/candidate-esm-entry.js` | `target/lykn/build/htmx-v4-example/candidate-esm-entry.js` | `bf3798eb9cc31ddee34ecb08dea15ac48023316a500893cd142e84d6adbafac0` |
| `/candidate/mod.js` | `candidate/mod.js` | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| `/candidate/runtime.js` | `candidate/runtime.js` | `fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764` |
| `/candidate/v4-runtime.js` | `candidate/v4-runtime.js` | `207a1b4971b3712e26f623d7fbe27be8ef152b4c785a64bb639111092d8de236` |
| `/candidate/v4-hcon.js` | `candidate/v4-hcon.js` | `1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7` |
| `/candidate/browser.js` | `candidate/browser.js` | `ccf1fb788a58ef218eff56f3c04b8821a9b69a6b9337f94b3a0a17032492673c` |
| `/candidate/classic.js` | `candidate/classic.js` | `96646344aab7af9d47a2df0075bdd9edd1b2e1487fdd8774c7115f7ce7e8a608` |
| `/upstream/htmx.js` | `upstream/htmx.js` | `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3` |
| `/upstream/htmx.esm.js` | `upstream/htmx.esm.js` | `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83` |

## Prior contaminated guard qualification

The separate, earlier guard incident is preserved at [`served-root-02-incident-01.md`](served-root-02-incident-01.md), SHA-256 `b07b8aca1686c329c8b30a008dee4b09f0ccd36ca824785891d826da0a99140e`. My incorrect local-path-as-HTTP GET returned 404 and contaminated that old process. CC/CDC preserved its packet/receipts and stopped that process; the later fresh process was separately verified pristine. Root made no browser/test action on the contaminated process. Root's subsequent first-IAB run was on the fresh runId above; this note does not state its outcome.
