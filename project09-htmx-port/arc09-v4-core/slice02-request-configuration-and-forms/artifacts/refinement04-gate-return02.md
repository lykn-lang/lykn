# Slice02 committed gate and loopback guard receipt

Date: 2026-12-17. Source commit: `15d0c8114b6590bee7bac668f7650683db3014f1` on `codex/project09-arc09-core`. Source tree is clean. Only the eight authorized source paths are in the commit. The released full-check tree hash is unchanged through build/dist/fixture generation; compiler `target/release/lykn` remains SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.

## Toolchain and canonical check

Source cwd: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`.

Explicit environment used for source commands:

- `PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`
- `DENO_DIR=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s02/full-check-cache`
- pinned Deno: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, Deno 2.9.6, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
- `cargo-binstall` present at `/Users/oubiwann/.cargo/bin/cargo-binstall`, SHA-256 `1c185bc4ecf485cb596cc17d6d1392cee534e4c7abad83c85ec481cd7ac80601`.
- `cargo-outdated` present at `/Users/oubiwann/.cargo/bin/cargo-outdated`, version 0.17.0, SHA-256 `1356b55b3c99250449370168e37420b929089158abf642ef7b67c084deb90ebe`.

One canonical `make check` ran on commit `15d0c811` and completed exit 0. The full stdout/stderr log is `make-check-01.log`, SHA-256 `317a17c0e9a48069e6a963a9c8c4aa862e5aaabf523c2702456d7c972e70769c`; adjacent `make-check-01.exit` records exit 0. Dependency guard and cited-path guard passed. Repository tests: 1,775 passed over 94 steps, zero failed. Docs tests: 486 passed, zero failed. No `warning:` lines occurred in the full gate log. `cargo-binstall`, `cargo-outdated`, and compiler hashes before/after are unchanged.

Actual `lykn build` and `lykn dist` from source cwd each completed exit 0. Logs: `build-01.log` SHA-256 `c6f174fe0079e0268e271781ff39a6c4ec995ce064ab26776632cbeb5659887b`; `dist-01.log` SHA-256 `ab2d93f072ece019edeb2990562a0a4c27b30f0a4ffc6dd5dbd40f87e3247f57`. The standalone `examples/htmx-v4` workspace build completed exit 0 from its own cwd with the pinned compiler's absolute path; log `example-build-02.log` records the output under `examples/htmx-v4/target/lykn/build/htmx-v4-example/`.

The real cold-import Lykn test completed exit 0, 1 passed / 0 failed; log `cold-import-02.log` SHA-256 `8459c69ae3568748f559d06a5e311ccb689f1af0b3c2973580109d400a62a013`. A fresh Deno config at `target/lykn/arc09-s02/staged-consumer.deno.json` maps `htmx/` to `../dist/htmx/`. The generated Lykn consumer ran with pinned Deno against staged ESM and completed 1 passed / 0 failed; log `staged-consumer-01.log` SHA-256 `dad933bdd01135252432aea045c393b3b8aa59fca5bfb2c705b99dadd2c9277b`. `staged-consumer-info-02.log` SHA-256 `b9511ad077290c180e5c2bae48c22c336e3cdadae239a57a442c95cc140eaf57` shows `mod.js`, `runtime.js`, `v4-runtime.js`, `v4-hcon.js`, and `browser.js` resolving under `target/lykn/dist/htmx/`; it contains no source-directory fallback.

The prescribed Deno 2.9.6 command generated the browser IIFE from staged `target/lykn/dist/htmx/browser.js`. Actual output is `target/lykn/arc09-s02/htmx-classic.js`, SHA-256 `79315b4a831a75467c2adc2d05991e40f15dc2ee26307420ad528b4829c767a1`; log `classic-bundle-01.log` SHA-256 `376d42e6078c218f9b15b4d892c206f1138a884d714fc316cd767e52215448e9`. Deno emitted its expected `deno bundle is experimental` warning and reported four modules bundled. The supplied lock path `target/lykn/arc09-s02/bundle.lock` did not materialize; the bundle command itself exited 0. The actual generated lockfile result is not inferred.

## Exact served root and parser

Frozen served root: `target/lykn/arc09-s02/served-root-01/`. Relative inventory: `served-root-01.relative.sha256`, SHA-256 `8d566c25342034876cd53c17414cb6e5a5da739620fba2f4939928f0f6c78fba`, 27 file entries. The original source-relative inventory is `served-root-01.sha256`, SHA-256 `171f3628b087180defd782323c7c66665fff036fd0ec3d6f8c4e755bf4717328`. Archive `/private/tmp/lykn-p09-s02-served-root-02.tar.gz`, SHA-256 `1a5971d0db11cd014eaa751620c7eae4d29b73818563c85ac0b478a181ef513c`. After server startup and guard requests, `shasum -c ../served-root-01.relative.sha256` from the served root reported all 27 entries `OK`.

The native parser was the exact prescribed esbuild 0.25.5 at `/private/tmp/lykn-htmx-baseline.nAtBUK1S/bundler-preflight/deno-cache/dl/esbuild-0.25.5-1/esbuild-darwin-arm64`, SHA-256 `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`. One corrected nonbundle parse covered all 16 actual served JavaScript files (six candidate files, eight compiled fixture files, two pinned upstream files) and exited 0. Log `served-parser-02.log` SHA-256 `eceac93d9e6f4c7356bd161ec230017683843e2bebf46914e2352b645e0ee3a6`; input manifest `served-parser-02.input-sha256` SHA-256 `03e4d69c9287169a83cf333cb7dfc376dd90b7f61f28c4d193eac83ddb9063ff`. Parser outputs are under `target/lykn/arc09-s02/served-parser-output-02/`.

## Retained first-mode loopback guard

One actual compiled Lykn server process remains alive for root's released first upstream-ESM mode. PID `18503`, unified exec session `15587`, listening on `127.0.0.1:8139`. CWD is the exact served root above. Actual Deno argv:

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-net=127.0.0.1:8139 --allow-read=. target/lykn/build/htmx-v4-example/main.js 8139 <served-root>/upstream <served-root>/candidate <served-root>/candidate/classic.js
```

Only loopback network and reads relative to the served-root cwd were granted. DENO_DIR is the owned cache above; logs, lock inputs, parser output and downloaded response bodies are outside the served root. Server log is `target/lykn/arc09-s02/server-01.log`, SHA-256 `8197776b4f21999f542aa4c3e778edbd8e5061fde5b1be974d7eed1b74123d49`.

`/health` returned 200 `text/plain; charset=utf-8`. All 14 transitive JS asset routes returned 200 `text/javascript; charset=utf-8`: six `/assets/*` modules, six `/candidate/*` modules, and both `/upstream/*` files. Their raw response bodies are in `target/lykn/arc09-s02/loopback-guard-01/`; the actual bodies passed byte-for-byte `cmp` against their corresponding frozen served-root files. Response body SHA-256 values are stored in the adjacent command transcript and match the served root manifest. The page `http://127.0.0.1:8139/?mode=upstream-esm` returned 200 `text/html; charset=utf-8` and minted runId `471d84c6-c3b1-4ce1-907a-801b341a44c1`. Its `/baseline` receipt returned 200 with `ready=true`, `pageCutoff=0`, and `applicationEntryCount=0`. Its `/receipts` response returned 200 with count 0, empty `entries`, `completions`, and `acks`, and empty `heldPartialReceipts`. No app action, unknown-route probe, browser IAB action, or state reset occurred. Root has explicitly released this still-pristine process for the upstream-ESM default row followed by that mode's three profiles. CRC independently cleared the served guard in `refinement04-independent-served-review.md` (SHA-256 `7305634888b467c5552cf8efd8966df9bd019993c0181f0eb12b462e51e1ec82`).

## Deno lock mutation incident

The original committed `deno.lock` SHA was recorded in `preflight-02.log` as `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`. After Deno staged validation, the tracked file was found modified. The discovered bytes were copied before restoration to `deno.lock-mutated-by-staged-validation`, SHA-256 `e3778db6b051c820896dcbe04a78b97792c3bda322ab47507e8d745fe685a8e4`. Exact no-index diff against the restored committed file is `deno-lock-mutation-diff-01.log`, SHA-256 `3196a067d8966e1da8170cc1b4195a0bdc43061208ba4ee89f34b14793cffdce`; exit 1 records that the files differ. The diff prunes unrelated JSR/workspace entries, changes `@std/internal` 1.0.12 to 1.0.14, and contains npm esbuild/acorn lock entries and local htmx workspace links.

Restoration was `git show HEAD:deno.lock > deno.lock` at 2026-12-17 13:32:15 CST after copying the changed file. Restored SHA is the committed original above; source status is clean. The first command to mutate the lock cannot be isolated because no per-command post-hash was recorded between the cold-import, staged consumer, Deno info and bundle calls. The staged consumer test and info calls explicitly passed `--lock=deno.lock`; the bundle call passed the fresh owned `target/lykn/arc09-s02/bundle.lock`, which did not materialize. The exact original/changed bytes, command logs and uncertainty are retained; no dependency or lock update is part of the source commit.

## Preserved command/capture errors and limits

A preflight display invocation incorrectly called `cargo-binstall --version`, `cargo-outdated --version`, tried to address Deno as `$PATH/deno`, and assumed nonexistent `project.lock`. It did not invoke the full gate; the corrected successful preflight is `preflight-02.log` (SHA-256 `b5f4b6b01017fa69cc4aeb67400e3fb5e7369950f4303bba58ef0a962df79ef7`). An initial example-workspace build used cwd-relative `target/release/lykn` and exited 127; its error is retained in `example-build-01.log`; the corrected absolute-path build succeeded. A malformed cold-import argv tried to import a nonexistent path under `target/lykn/dist/htmx/target/...` and failed; the corrected cold test succeeded as recorded above. A first esbuild pre-snapshot path had a duplicated `served-root-01` segment; parser attempt 01 exited 1 and its actual error remains in `served-parser-01.log`; parser attempt 02 succeeded.

A first default-sandbox loopback curl was blocked (`curl` reported connect error 7 and status 000); the server remained listening, and the page request succeeded under the approved escalated loopback boundary. One receipts curl had a malformed output-path quoting error: the server returned 200 but curl could not write the local body; the read-only request did not alter ingress state. A corrected receipts fetch was saved and inspected. `ps` could not inspect the server PID due platform permission; `lsof` independently verified PID 18503 on 127.0.0.1:8139. The first archive attempt had cwd-relative path errors; the resulting failed archive is preserved separately, and the valid served-root archive SHA is recorded above. Numeric command exits were not captured for these wrapper-level capture errors; no values are inferred.

No browser action or S2 acceptance is recorded here. All eight RFs remain open pending root-operated native packets, actual receipts, and subsequent CRC/CDC disposition.

## Root-operated first-page activation and orderly stop

Root's actual first upstream-ESM IAB page had runId `879fb96a-bdff-447f-918d-be75e0f01d69`. Root reported activation failed before any click: the HCON aggregate assertion mismatched, the trace remained empty, controls stayed disabled, and console output was empty. This is a browser failure, not a request behavior result. Root's read-only raw `/receipts?runId=879fb96a-bdff-447f-918d-be75e0f01d69` response was fetched and preserved before stop: HTTP 200 `application/json; charset=utf-8`, applicationEntryCount 0, pageCutoff 0, settledCutoff 0, empty entries/completions/acks/heldPartialReceipts. Header SHA-256 `ced0eb71a981368960107e991bada86b4b87f7313d2593eaca77b5aeb434ffdd`; body SHA-256 `d253c5a7b10d24fde867956912fd4a7dead62ba6b26f97065cfd5d7f4bb833da`.

Parent's actual source inspection locates the failure in guest-attribute HCON expected-value expressions at `observer.lykn:82–85`, which compile member reads as impossible comparisons; no product HCON change was authorized or made. All further candidate/browser attempts are held for canonical refinement05. Root's primary browser receipt and raw UI archive are maintained by root; this note does not replace them.

After preserving the receipt, `kill -INT 18503` returned exit 0; unified exec session `15587` completed with actual exit 130. `lsof -nP -iTCP:8139 -sTCP:LISTEN` returned exit 1 with no rows, confirming the loopback port is free. Server log SHA-256 remains `8197776b4f21999f542aa4c3e778edbd8e5061fde5b1be974d7eed1b74123d49` and contains only `Listening on http://127.0.0.1:8139/`.

The 27-file served-root inventory was rechecked after shutdown and all entries reported `OK`. Final relative inventory SHA remains `8d566c25342034876cd53c17414cb6e5a5da739620fba2f4939928f0f6c78fba`; the root itself was not edited. Source remains clean at `15d0c8114b6590bee7bac668f7650683db3014f1`.

## Explicit loopback body-hash mapping

All 14 asset response bodies were byte-compared with their exact served-root files (all `cmp` commands exited 0). The actual downloaded-body SHA-256 values were:

| Route | SHA-256 of actual response body |
|---|---|
| `/assets/candidate-classic-entry.js` | `ebded7324abb07e2c5466d45fea3c6b29429c10104f9edf9c87d76144547349b` |
| `/assets/candidate-esm-entry.js` | `bf3798eb9cc31ddee34ecb08dea15ac48023316a500893cd142e84d6adbafac0` |
| `/assets/observer.js` | `5150223ec3e99abc6db8e167c52707f0650c6a359dd4d468ef4bb5f2933e701f` |
| `/assets/receipt-reader.js` | `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554` |
| `/assets/upstream-classic-entry.js` | `3c1f80ed8ba8f1c989625e9a53f2a464c74ec7115b0086816df3fea899b324a8` |
| `/assets/upstream-esm-entry.js` | `01f7fa9af2dedc9967a9d1c843884703d433ea7221b7cc977c3047f79102a29f` |
| `/candidate/browser.js` | `ccf1fb788a58ef218eff56f3c04b8821a9b69a6b9337f94b3a0a17032492673c` |
| `/candidate/classic.js` | `79315b4a831a75467c2adc2d05991e40f15dc2ee26307420ad528b4829c767a1` |
| `/candidate/mod.js` | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| `/candidate/runtime.js` | `fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764` |
| `/candidate/v4-hcon.js` | `1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7` |
| `/candidate/v4-runtime.js` | `647d36356195bb1991c1b81d4d865517c98a766d7a6329b331450e7f6325a15a` |
| `/upstream/htmx.js` | `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3` |
| `/upstream/htmx.esm.js` | `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83` |

The earlier sentence about a “command transcript” refers to the tool-result transcript; the downloaded bodies and this route/hash mapping are preserved in the evidence archive, not as a curl stdout log.
