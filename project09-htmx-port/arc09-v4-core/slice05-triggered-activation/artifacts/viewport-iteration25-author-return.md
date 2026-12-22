# Iteration25 author return

## Frozen source and generated pair

- Prompt: planning commit `c9c4f6c6`, `cc-prompt-iteration25.md`, SHA-256 `6f61c374ce5945dba0165bf850b0404cd1f403bf0b611aacaeab28abb0e757fa`.
- Assigned source worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`.
- Commit: `39633627c12ca95f4f666c4eba7681ec9eaa33b1`; parent `7abc072559251ad24559310695e30dd374902b58`; tree `62ca222f097fb806c776f075b0d1eb830e38a02b`. Post-commit `git status --porcelain=v1` was empty.
- Only committed path: `examples/htmx-v4-host/fixture/trigger-viewport-host.lykn`. The commit contains the two required contiguous Co-authored-by trailers.
- Source SHA-256: `79420c6538035b8680edc4dc3f18bdd4fff41d024d9eee99ed55ee005361789a`.
- Normal build output: `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-viewport-host.js`, 1,142 lines, SHA-256 `5e1fe5472bbaf4737ae5fb5682d61c2966903f6c86d85706434ebe8974488aa5`.
- The source/output were copied before the final emitted review to `/private/tmp/lykn-p09-s05-viewport-cc25/final-pair-01/`; both snapshots still match the committed source and normal output.

The sole source change is at the common finalizer’s `last-target` selection. For `threshold-crossing` and `intersect-repeat`, it now asserts that actual `view.acceptedTargets` has length one, binds its actual first element, asserts that element is `vp-owner`, and uses that element. Other cases preserve `acceptedTargets[expected - 1]`. All cases preserve `acceptedStages[expected - 1]` and the existing expected ordinal, text, DOM identity, outside-reference, count, phase, resource, geometry, timing, and action checks. No server or Set contract changed.

## Emitted review

The 1,142-line saved output was compared with the accepted iteration24 host output. The only emitted delta is the intended synchronous `lastTarget` conditional: repeated-target cases assert `acceptedTargets.length === 1`, select `[0]`, assert `vp-owner`, and return that actual value; all other cases retain ordinal indexing. No generated file was edited.

The complete emitted `finishCase` (lines 920–985) and dispatch/finalizer call path were read from the saved pair. The nine case branches remain: threshold-crossing (2/3 responses, one unique `vp-owner`), default-threshold (one), signed-root-margin (three distinct ordered targets), delegated-target (one), first-entry (one/two distinct peers), revealed (one), intersect-repeat (two responses, one unique `vp-owner`), intersect-once (one response), and cleanup-connected-target (one response, fixed replacement text). Only the first and seventh use unique-target selection. Stage indexing remains per accepted response ordinal in all nine. The common terminal DOM/reference checks remain after selection. The ready/catch-up → first-case dispatch → await/settle → common terminal path is unchanged. The config plus five request phases still verify saved context/request/event/signal/target/source and phase-appropriate body/raw identities; no phase predicate changed.

## Gates and retained command evidence

Pinned CLI: `target/release/lykn`, SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`. Pinned Deno: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. Raw stdout/stderr files are under `/private/tmp/lykn-p09-s05-viewport-cc25/gates01/`.

| Actual command | CWD | Exit and evidence |
|---|---|---|
|`env PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s05-viewport-cc25/deno-cli-cache-01 target/release/lykn check examples/htmx-v4-host/fixture/trigger-viewport-host.lykn`|Assigned source root|0; `gates01/check.stdout` and `.stderr`; 53 top-level expressions.|
|`env PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s05-viewport-cc25/deno-cli-cache-01 target/release/lykn lint examples/htmx-v4-host/fixture/trigger-viewport-host.lykn`|Assigned source root|0; `gates01/lint.stdout` and `.stderr`; no lint findings.|
|`env PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s05-viewport-cc25/deno-build-cache-01 ../../target/release/lykn build`|`examples/htmx-v4-host`|First ordinary attempt exit1, preserved in `gates01/build.*`; OS EPERM writing ignored generated host output.|
|Same normal build command with the prompt-authorized narrow ignored-target write escalation|`examples/htmx-v4-host`|0; `gates01/build02.stdout` and `.stderr`; built `target/lykn/build/htmx-v4-host/`.|
|`env DENO_DIR=/private/tmp/lykn-p09-s05-viewport-cc25/deno-generated-cache-01 /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno lint --no-config trigger-viewport-host.js`|Generated host output directory|0; `gates01/deno-lint.*`; one file.|
|`env DENO_DIR=/private/tmp/lykn-p09-s05-viewport-cc25/deno-generated-cache-01 /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check --no-config --no-lock trigger-viewport-host.js`|Generated host output directory|0; `gates01/deno-check.*`.|
|`git diff --check`|Assigned source root|0.|

## Unchanged input identities and limits

Direct current hashes match the accepted iteration24 inputs: viewport server source/output `62cdba877adaef171b23ade8968eb9bf61bd8993c03cde92df52fee742c1d20b` / `37f234af7f1961ef419b8273dd0ed2c22b55eb3788308799fb696caaa70653c4`; protocol `9a9ad7a4accfd377b2700b6da161dc7a927c52d9ce6a7e543ecfd79e8cbaa128` / `6e30d9132979f3a98ba0b41c5be6354cc8916dcd9792da25aa0f1ed4a632a0d7`; prelude `b6c357afac87893a17735e52364ba94d374f60089530738d9b45a55deaca5c54` / `817a90c247cfd21f10cd2c9abcbfe8bb51dc69e14d3bd260ba8b730009127f35`; HTML `9658952eb06be0db5422088efac2e29b426486995c9c1e4b5bac59679574b6b4`; upstream ESM, candidate ESM and classic entries `f0a94092dc0b748cf9f4bc18139d2c8e82516e5ecf0a52e2cff2e1b913cb6f37`, `03e7496adfead8093ced4555c3a1f822f29612a230dc968946f12f79bacfcb6b`, `c9a09bd48943c688554b525e6d3b02ffbeeac45cb1f3eb83888981a4fb99837c`; reader `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`. Only the assigned host source and its normal emission changed. Package/IIFE and remaining stage24 inputs were not modified.

No receiver, HTTP protocol, browser, or viewport program was run here. The Deno checks establish generated host syntax/lint only; they do not establish served import-graph or native browser behavior. CDC owns served checks and Root owns native guards/IAB.

## Commit transcription correction

An earlier status message to the parent transcribed the commit as `39633627e9a5bcf71aacfdc436e156c77a7d5e6d`. That string was incorrect. The direct native `git rev-parse HEAD` result and actual commit are `39633627c12ca95f4f666c4eba7681ec9eaa33b1`; its verified tree is `62ca222f097fb806c776f075b0d1eb830e38a02b`.
