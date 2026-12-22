# Iteration 23 author return

## Frozen candidate

- Source worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`
- Branch and base: `codex/project09-arc09-core`, `8962135d71f1649ce8ccf03eec04c46b12ed92ff`.
- Authorized source path: `examples/htmx-v4-host/fixture/trigger-viewport-host.lykn`.
- Final source SHA-256: `046c80091c1c070c52636801027b32b658694a0463730535f5ccc4e365f84302`.
- Normal generated output: `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-viewport-host.js`, SHA-256 `5a2bfa97edf49bfdf4950df185a0d8c3de273b0f8751333bca17d040e8372c0e`.
- The exact final source/output pair was copied before review to `final-pair-01/` in this evidence directory. Both copies rehash to the values above. The emitted file has 1,137 lines.
- `git diff --check` passed. Immediately before commit, the only source diff was the authorized host file.
- Frozen source commit: `fbe2be6e09368e6c81750d2d4548fc0f8f7d84ad`; parent `8962135d71f1649ce8ccf03eec04c46b12ed92ff`; tree `fc3d526fbddd62bc1caed20b74274d715cb8e0aa`. The commit contains only the authorized host source and both required contiguous trailers. Post-commit worktree status is clean; source and generated host hashes still match the saved pair.

## Change and emitted review

The host now calls the typed `pause-live(state, 25)` helper in its readiness loop. Config handling validates the real empty `FormData`, saves the already-resolved target Element and original ctx/request/source/event/signal once, and keeps configured FormData distinct from the null body issued for GET. A ctx-keyed phase recorder observes `config`, `before-request`, `before-response`, `after-request`, `after-swap`, and `finally`. Its private per-ctx phase Map requires one row per actual context and phase. The finalizer checks all six phases and the native/body/reference predicates.

The full `final-pair-01/trigger-viewport-host.js` was reviewed in source order, including startup and readiness, every named case function, helpers and their call sites, event and response phase callbacks, failure retirement, all nine case branches, and the common finalizer. The emitted finalizer is a sibling after the case dispatch chain, not nested in a case or per-event loop. For cleanup, the same ctx/request/event/signal and resolved target remain bound; after-swap/finally source identity follows the actual connected cleanup region rebind. The prelude's original-source comparison remains separate. This review establishes emitted call/branch shape, not browser execution.

## Gates and retained failures

All gates used the assigned source worktree or its example directory and the pinned tools. Pinned Deno is `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. The pinned Lykn CLI identity is SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.

| Gate | Working directory / invocation | Result and retained evidence |
|---|---|---|
| Lykn check | Source root; `lykn check examples/htmx-v4-host/fixture/trigger-viewport-host.lykn` | Exit 0; `gates01/check.stdout` and `.stderr`. |
| Lykn lint | Source root; `lykn lint examples/htmx-v4-host/fixture/trigger-viewport-host.lykn` | Exit 0; `gates01/lint.stdout` and `.stderr`. |
| Normal example build, first attempt | `examples/htmx-v4-host`; normal `lykn build` | Exit 1, `Operation not permitted` writing ignored generated `target/lykn/build/htmx-v4-host/trigger-viewport-host.js`. Preserved in `gates01/build.*`. |
| Normal example build, approved retry | Same example directory and normal build recipe, narrowly escalated only for the generated target write | Exit 0; `gates01/build02.*`. |
| Generated host Deno lint | Generated output directory; pinned `deno lint --no-config trigger-viewport-host.js`, owned `DENO_DIR=/private/tmp/lykn-p09-s05-viewport-cc23/deno-cache-generated01` | Exit 0; `gates01/deno-lint.*`. |
| Generated host Deno check | Same generated directory/cache; pinned `deno check --no-config --no-lock trigger-viewport-host.js` | Exit 0; `gates01/deno-check.*`. |

The original local filesystem check of browser entries using absolute URL imports returned exit 1 because that command cannot resolve those browser URLs from the filesystem. It remains a limitation, not successful graph-linkage evidence. The independently owned served-graph check is separate. No native browser or viewport action was run by this author.

## Unchanged receiver inputs

Current source/output identities were re-read after the final host build. The six real viewport protocol inputs remain the exact identities used by the separately recorded instrumented protocol run: server source `80c6c193a7e3681b22ac297a5a7fde90f88cc9b976ea0e02ae16837675bc5ab7`, protocol source `4c017c4fecd4f3e5422a46be38bf576119471f9c7c7abe128c96535edb0c58d9`, server output `78c5acb8703c7ff1f8f36d7fe19b43abde282b36a225d03ac7558cfa83e16487`, protocol output `c495689cb97820f96603b99bd954d2cc940c4c4b55a70b6cc2ef82b863528aed`, HTML `3ea253296aa93468c971c345b841c5a6598ac4df2bf44d7149a720346c91c9f6`, and controls reader `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`. The prelude source/output also remain `4894f6f37a1cb175f323876346b16ccf1865fa8a3f3fc786bdc7f7f4af9a1008` / `86431cbb075718c9c804919c0f5128c37c958387a08623a7770b145b315f4d51`.

The separately retained same-byte instrumented protocol run completed with actual command exit 0. It asserted 33 attempts, 18 arrivals, 15 rejected app attempts and 24 controls; the subsequent full receipt read added its own control. Its native browser limit is explicit in `/private/tmp/lykn-p09-s05-viewport-exit22.hoalShzy/diagnostic-receipt.md`. Earlier protocol03/04 success-printing runs retain their reported exit 1 and unknown cause; they are not relabeled. No backend or protocol replay was run for this host-only change.

## Scope and evidence limits

The nine viewport programs remain within the issued 13–15 application envelope per mode. The product callback batch identity for first-entry remains unmeasured. This return does not claim upstream or candidate browser acceptance, geometry delivery, served graph clearance, integration, or release. Root owns the later native/browser work. All existing failures and historical evidence remain preserved.
