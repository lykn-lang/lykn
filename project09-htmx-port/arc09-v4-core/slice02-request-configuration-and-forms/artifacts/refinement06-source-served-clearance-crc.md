# Iteration06 root03 clearance — 2026-12-17

Independent read-only review of the Operator-approved HTML-only correction; guard clearance only, not a native behavior or RF result.

## Exact source and served tree

- Source commit `c1fd1b50857146d716f44fd5749bab266d2e9077` is clean and differs from `408960e46dad9e581111b71e3e63e7fc42b248ab` by one file only: `examples/htmx-v4/fixture/index.html`. Diff is exactly four `hx-target="#advanced-result"` additions on `button#truthy-action-button` (line63), `button#empty-action-button` (line64), `button#late-config-button` (line73), and `form#novalidate-form` (line83). No other source or emitted file changed.
- Committed HTML SHA-256 `6288f904de75c47a6d47e0da7024e89f37bee2d47f79a48d43c3279e84bde5b5`; `main.lykn` `5cf6ada6ceff3ff0d56e27a7908349aebad9a401378d3ae6116081122d7f0cc3`; observer `2b51f13ebe28c8c0cdc5eddc27457576a61f69f3001760368bc1939296e313a5`; runtime `4fd7ca1ee0b545b0a535404a19329870c4095c7bbe231009406cd9a8b7202845`; source lock remains `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`.
- New served root03 has exactly27 files. External manifest SHA-256 `fb946f43b26044d1bbe637b1031a0b1c4953457d667ca496babae29507f6a8b6` matched, all27 entries verify; recursive root02→root03 diff reports only `fixture/index.html`. Served HTML is the committed SHA. Retained package assets include observer `1efd31075911fefc251b570748e9d69c73784e50ae0438b85d0572a776b38ddc`, candidate runtime `207a1b4971b3712e26f623d7fbe27be8ef152b4c785a64bb639111092d8de236`, Deno classic `96646344aab7af9d47a2df0075bdd9edd1b2e1487fdd8774c7115f7ce7e8a608` unchanged.

## Fresh live guard

PID68103/session1874 on `127.0.0.1:8139`; first URL `http://127.0.0.1:8139/?mode=upstream-esm`; guard runId `cc4dc79a-dce6-4056-b0c4-bfe006ff3d4a`. Health200. The actual captured templated page body contains the four target additions at lines63/64/73/83 (its runId substitutions are expected). My run-scoped baseline GET returned ready=true, profile=default, pageCutoff0, applicationEntryCount0. Receipts GET returned empty entries/completions/acks/heldPartialReceipts and settledCutoff0.

Only the fourteen route names released by CC were requested. Each returned HTTP200 `text/javascript; charset=utf-8`; each body `cmp`ed byte-identical to its mapped root03 local file:

| URL | Body SHA-256 |
|---|---|
| `/assets/observer.js` | `1efd31075911fefc251b570748e9d69c73784e50ae0438b85d0572a776b38ddc` |
| `/assets/receipt-reader.js` | `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554` |
| `/assets/upstream-classic-entry.js` | `3c1f80ed8ba8f1c989625e9a53f2a464c74ec7115b0086816df3fea899b324a8` |
| `/assets/candidate-classic-entry.js` | `ebded7324abb07e2c5466d45fea3c6b29429c10104f9edf9c87d76144547349b` |
| `/assets/upstream-esm-entry.js` | `01f7fa9af2dedc9967a9d1c843884703d433ea7221b7cc977c3047f79102a29f` |
| `/assets/candidate-esm-entry.js` | `bf3798eb9cc31ddee34ecb08dea15ac48023316a500893cd142e84d6adbafac0` |
| `/candidate/mod.js` | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| `/candidate/runtime.js` | `fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764` |
| `/candidate/v4-runtime.js` | `207a1b4971b3712e26f623d7fbe27be8ef152b4c785a64bb639111092d8de236` |
| `/candidate/v4-hcon.js` | `1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7` |
| `/candidate/browser.js` | `ccf1fb788a58ef218eff56f3c04b8821a9b69a6b9337f94b3a0a17032492673c` |
| `/candidate/classic.js` | `96646344aab7af9d47a2df0075bdd9edd1b2e1487fdd8774c7115f7ce7e8a608` |
| `/upstream/htmx.js` | `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3` |
| `/upstream/htmx.esm.js` | `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83` |

No app action, unknown-route request, or browser action occurred during this guard review. Root exclusively owns the following IAB step. This does not claim product success, candidate native behavior, or S2 RF acceptance; all eight RFs remain open pending the authorized full matrix and independent reconciliation.
