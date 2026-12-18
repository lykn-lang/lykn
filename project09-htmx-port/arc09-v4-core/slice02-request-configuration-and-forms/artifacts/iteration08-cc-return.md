# Project09 Arc09 Slice02 iteration08 return

## Source and focused gates

- Source branch `codex/project09-arc09-core`, clean HEAD `30628452200b627b474c8df677cd47da5a994450`, parent `c1fd1b50857146d716f44fd5749bab266d2e9077`; only the approved `examples/htmx-v4/fixture/main.lykn` and `observer.lykn` paths changed. Commit trailers are contiguous. The source diff is exactly the approved patch SHA `a01723cbad0e854e17582b6069367b67ceca71219f552fa538ea840e2c327d60`.
- Pinned Lykn compiler SHA `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`; pinned Deno 2.9.6 SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`; esbuild 0.25.5 SHA `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.
- `lykn check examples/htmx-v4/fixture/main.lykn examples/htmx-v4/fixture/observer.lykn`: exit 0; log SHA `6caa665ec438a5f364e54341fc308ed8ee2752fbc0af36f9d4f5541d5f44fad6`.
- `lykn lint` on the same two files: exit 0; log SHA `856662f1fd03fc487c7281a4fa4deaa70a49ef64e616e1454aef4e64fc477372`.
- Standalone example build: exit 0 from `/private/tmp/lykn-p09-s02-iteration08/example-workspace`, a full copy byte-identical to committed `examples/htmx-v4` outside generated `target/`; package `@lykn/htmx-v4-example@0.0.0-dev`. The scratch build preserved pre-existing source-worktree S1 outputs. Log SHA `94aae3a383633a8f523300eedbc09f9554b976802ead195554035498b53cc494`.
- Pinned esbuild nonbundle parser on the built `main.js` and `observer.js`: exit 0; log SHA `b7ff32960cd1f0d6ee86b82e6359849ad744f0bb5c32044848080bf9a84300b5`.
- Built main SHA `8c5a705985d0c4ab21e218f2df680d505c8b5062fec54025a9e2bebfb63398df`; observer SHA `49a1bc93d333c9f3f0367b1d5a65c4e0e90d7513556ea12ec3cb214cb1d73db4`.

## Frozen root and readiness guard

- Root04: `target/lykn/arc09-s02/served-root-04`, exactly 27 files. External relative manifest `/private/tmp/lykn-p09-s02-iteration08/served-root-04.relative.sha256`, SHA `7757fee93380057b4a2a476cb6842533afba61e8bd872d1e6425d12d8b2f7f79`. Exactly two files differ from root03: the built main and observer above; the other 25 compare byte-identically. The two changed files compare equal to the scratch build outputs. Directory/file read-only modes were restored; root03 was not modified.
- CRC independently cleared the correct root04 known-14-asset and zero-ingress guard. The 14 assets are 6 `/assets` JS files, 6 `/candidate` JS files, and 2 `/upstream` JS files. Health, page, baseline, and receipts are separate guard/readiness endpoints.
- Correct first-mode server: pinned Deno directly ran frozen `root04/target/lykn/build/htmx-v4-example/main.js` from cwd root04, loopback-only network, root04 read access, owned DENO_DIR `/private/tmp/lykn-p09-s02-iteration08/deno-dir`. Fresh ESM guard page UUID `24e79dab-9d0a-4b64-90d9-9a6fb9406302`; captured page SHA `4a5265e3343283298624772f1d29ad9ea4a4e598b94f459b7880a296fa786bbb`, headers SHA `6cf2955c72414866087467378c221a50c0fe435970fa57922f4fee45b6c13fa3`.
- Readiness-only launch incidents, retained and not counted as native failures: (1) default-sandbox README `lykn run` failed bind at Deno.serve, exit 1; (2) the same escalated README recipe from scratch workspace was stopped before app actions, exit 130; (3) first frozen-root direct-Deno attempt passed `candidate/browser.js` rather than the required IIFE `candidate/classic.js`, and was stopped exit 130. Its one readiness page and CRC's readiness/asset probes were retained; CRC found the classic route mismatch and withdrew the initial clearance. Corrected process was started with `candidate/classic.js` hash `96646344aab7af9d47a2df0075bdd9edd1b2e1487fdd8774c7115f7ce7e8a608`; no product or package changes were made.

## Native upstream-ESM packet

- Root operated the browser on runId `33fc1b34-2210-43ff-9cb7-ca49529eb585`; I did not interact with IAB. Root reports rows 1–40 passed, with 30 application entries/completions, 38 accepted ACKs, 2 setup controls, 31 finalization callbacks, cutoff 30, and the inserted-button row as the final accepted application case.
- Row 41, detached-source verification, failed before the detached click/ACK: `/receipts` response body was 152,364 UTF-8 bytes, beyond the receipt reader's 65,536-byte bound. No profile controls or other runtime modes ran; no retry or source change was authorized.
- Raw root-directed receipt capture: `/private/tmp/lykn-p09-s02-iteration08/root04-native-33fc1b34.receipt.headers` SHA `90e63c86913d283d17d41eb7cef2e5cd824fba1f323cc6ba9eb91094395eeeb7`; `.receipt.json` SHA `d72a502e8202695a5a3d1b645a748c50ad7aa7a707e0731cdf6e5e331a6f750e`, 152,364 bytes. Server was stopped after capture (Ctrl-C exit 130), port 8139 was free, source tree remained clean at the commit above, and root04 manifest hash remained unchanged.
- This is a bounded native failure; it does not establish completion of the full four-mode/profile matrix.
