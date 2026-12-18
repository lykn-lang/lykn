# S2 root04 corrected readiness (CRC)

Date: 2026-12-17. Scope: independent read-only readiness check for the exact iteration08 S2 source commit and frozen served root, before root-owned IAB. No source/canonical edits and no app stimulus.

## Source and affected-build identity

- Source commit `30628452200b627b474c8df677cd47da5a994450`, parent `c1fd1b50857146d716f44fd5749bab266d2e9077`, tree `0c92b2b61d3cfffdeabb716a0b23cc51b76db832`; source status clean at independent inspection.
- Commit contains only the approved `examples/htmx-v4/fixture/main.lykn` and `observer.lykn` patch. Postimage SHA-256: main `2f7a4fca2363793414235ebcc1f156a81e595af82e0e10246d0d1b6be5efa97a`; observer `a4a84c0b96e170e972954568c85529612a68cd1fa436f1d55a7d857205959109`.
- Author-reported focused `lykn check` and `lykn lint` exited 0; exact logs/hashes are `/private/tmp/lykn-p09-s02-iteration08/checks/source-check.log` (`6caa665e…fad6`) and `source-lint.log` (`856662f1…7372`).
- Author-reported isolated build from a byte-compared copy of `examples/htmx-v4` exited 0, package `@lykn/htmx-v4-example@0.0.0-dev`; build log SHA `94aae3a383633a8f523300eedbc09f9554b976802ead195554035498b53cc494`. Emitted main `8c5a705985d0c4ab21e218f2df680d505c8b5062fec54025a9e2bebfb63398df`, observer `49a1bc93d333c9f3f0367b1d5a65c4e0e90d7513556ea12ec3cb214cb1d73db4`.
- Author-reported pinned esbuild 0.25.5 nonbundle ESM parsing of those two built files exited 0; tool SHA `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`, log SHA `b7ff32960cd1f0d6ee86b82e6359849ad744f0bb5c32044848080bf9a84300b5`. I independently verified root04 manifest/build-output hashes and root03→root04 tree delta; did not rerun build/parser.

## Frozen root and live guard

- Frozen root `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s02/served-root-04`; external 27-file relative manifest SHA-256 `7757fee93380057b4a2a476cb6842533afba61e8bd872d1e6425d12d8b2f7f79`. Independent `shasum -c` passed all27. Recursive compare to root03 reported exactly two differences: built main and observer above; the other25 are retained bytes.
- Corrected live process: PID66865, port127.0.0.1:8139, frozen-root04 cwd, pinned Deno direct launch with final Deno arg `/candidate/classic.js` mapped to root04 `candidate/classic.js` IIFE (`96646344aab7af9d47a2df0075bdd9edd1b2e1487fdd8774c7115f7ce7e8a608`). Upstream-ESM guard page runId `24e79dab-9d0a-4b64-90d9-9a6fb9406302`; page body SHA `4a5265e3343283298624772f1d29ad9ea4a4e598b94f459b7880a296fa786bbb` (author capture).
- Independent GETs against exact mapped routes `/assets/observer.js`, `/assets/receipt-reader.js`, four entry assets, six `/candidate/...` assets and two `/upstream/...` assets each returned HTTP200 `text/javascript; charset=utf-8`; all14 bodies compared byte-identical to their intended frozen-root files. `/health` returned200. Run-scoped `/baseline` returned200, `ready:true`, `profile:"default"`, `pageCutoff:0`, `applicationEntryCount:0`. `/receipts` returned200 with `entries:[]`, `completions:[]`, `acks:[]`, `heldPartialReceipts:{}`. No app routes/actions or unknown paths were requested. Independent captures: `/private/tmp/lykn-p09-s02-crc-root04-guard-corrected/`; baseline body SHA `02eb25147d6465cf221aba14078da2469c902708a594ba3470c481fa66803607`, receipts body SHA `a9b55b44df98c4bcb979a4fd7f746ec6048a81d61ceeaca21e59d3b6b8e94a85`.

## Preserved guard incident and retraction

An earlier guard attempt used a launch argument that incorrectly passed ESM `candidate/browser.js` as the server's `candidateClassicPath`. The resulting `/candidate/classic.js` body had browser.js SHA `ccf1fb788a58ef218eff56f3c04b8821a9b69a6b9337f94b3a0a17032492673c`, while the required `candidate/classic.js` is the classic IIFE above. My first readiness message was therefore premature and is retracted. Parent held IAB release; no application route/action occurred. That process was stopped before app stimuli and its captures remain at `/private/tmp/lykn-p09-s02-crc-root04-guard/`. The corrected fresh process and run above establish the clearance; no route body was reinterpreted or reused across runs.

## Readiness limit

This clears exact-source/affected-static-build and served-root startup prerequisites for root's upstream-ESM IAB. It does not claim browser behavior, any native case result, any RF acceptance, candidate mode/profile success, or S2 completion. Root remains sole IAB operator; eight RFs stay open pending the authorized full matrix and independent source/receipt reconciliation.
