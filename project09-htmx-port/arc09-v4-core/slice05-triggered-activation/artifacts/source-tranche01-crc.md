# S05 source tranche 01: independent no-fix CRC

## Frozen input

- Assigned source: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`.
- Reviewed source pin: `291dd9f612d96d357a4247c6322f9f63f617d34d`, parent `2ab251bfe6dae0bb24b2401edfd5d96bd8cf1b76`, tree `83872ac8fa93e00908913d4edb718a7920a49911`; clean status at review.
- Original issued pin `00ad6c05401b14ad29716c4fc061df12a6e57a5b` is preserved as historical provenance. The corrected commit-message pin has the same parent/tree and only removes the blank line between required coauthor trailers.
- Exactly three paths changed: `lib/htmx/v4-runtime.lykn` SHA-256 `e81ed18fbc9cbdc2b17afd1ee69e5485b4122f8071eb330bf31448b64e40b1db`; `lib/htmx/v4-triggers.lykn` SHA-256 `a0dac384df0fada7a1fe0221bb5309760a2d94edbc34d47e82cc243fdcfc9ded`; `test/surface/htmx-v4-triggers_test.lykn` SHA-256 `59f3569298a6a5ac023dc7beb3bd65f1053797f68d0b0933b7861d6b6cc863d4`.
- Normal compiler outputs reviewed: `target/lykn/build/htmx/v4-runtime.js` SHA-256 `f12a63317fcc38cec2eddd5c3ac3f75dc844a9a9a977f62ca2cbb8e085f118b0`; `target/lykn/build/htmx/v4-triggers.js` SHA-256 `7d07c46145719f0a553d4248d80b4d591f54b228b268537815d5bbe76c9abf6d`.
- Pinned upstream: `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`, commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`, `src/htmx.js` SHA-256 `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`.

## Review disposition

No confirmed source-contract blocker found in this first frozen production tranche. This is source/emission review and focused author-gate evidence only; it does not establish browser lifecycle behavior, the native matrix, package delivery, or any RF closure.

The parser follows upstream `__parseTriggerSpecs` structure at pinned `src/htmx.js:320–331`: HCON split, `every` filter relocation, event/rest match, malformed filter error, and modifiers spread after `name`. `Object.fromEntries` applies the same later-key overwrite behavior as the upstream object spread. The 5 focused real parser tests are retained in `/private/tmp/lykn-p09-s05-cc/test-03.{stdout,stderr}` (SHA-256 `87f6b83e43c6dce7dfdacdeb541e36b119381c982819e7b06807f66655fb9f0c` and `8f471aad432e10e939a3ecf1ad3fb1c29acdca5354832532eaaffe6c817c53fd`); reported result is 5 passed, 0 failed. This does not execute trigger activation in a browser.

Runtime review compared `v4-runtime.lykn:1056–1214,1246–1333,1335–1372` and their emitted functions against upstream `src/htmx.js:240–270,734–865,935–960,1007–1024,1724–1756,2007–2017`:

- Trigger listener registration retains the same options record for add/remove and preserves records on ordinary cleanup; `once` removes actual registrations but retains record data. Timer and observer teardown is bound to each stored trigger spec. These are structural checks; actual browser listener removal and timer behavior still need native evidence.
- Guard order is source-correct: default event cancellation first, then `from`, `target`, filter; eligible non-`every` events clear pending timeouts/trailing throttled events before dispatch; `prevent`/`halt`, `stop`/`consume`, `changed`, `once`, and callback are ordered as upstream. `currentTarget` is used for native cancellation and modifier-link checks, while logical source is retained for trigger behavior.
- `process` handles connected Element roots and non-Element roots through their children, force-cleans before processing, skips ignored nodes, dispatches the root processing hooks, visits the root plus descendants for hx-on, then action initialization. `before:on:init` runs on the root even without hx-on attributes; cancellation skips registration and permits retry. Existing initialized hx-on bindings are not duplicated on ordinary reprocess. Current code has no cache-identity assumption.
- Forced cleanup removes handlers/timers/observers, removes the powered marker, and deletes `_htmx`; it leaves `_htmx_state` intact. This matches upstream cleanup semantics, including the interval where an abort listener removed by force cleanup is reinstalled lazily by later request initialization.
- The runtime imports the private trigger parser, and `internal-api` gains only `parseTriggerSpecs` and `onTrigger`; the public `htmx` object remains unchanged. The output graph emits the parser as a separate module.

## Author gate evidence and limits

The CC retained final check/lint/build/test files under `/private/tmp/lykn-p09-s05-cc/`. `check-final-01` reports all three changed Lykn files parse; `lint-final-01` reports no findings; `build-06` completes all five packages; `test-03` reports 5/5. CDC reports all four final command exits were zero. Exact per-command argv was not reproduced in this CRC receipt, and I did not rerun commands or mutate generated outputs. Earlier failed/intermediate logs remain retained by the author.

## Native follow-up scope

The minimal behavior surface still needing native confirmation is the newly changed lifecycle/trigger path: (1) initial process ordering and cancellation/retry for `before:on:init` on both root and hx-on descendants, including an attrless root; (2) ordinary reprocess has one registration and force reprocess replaces registrations while retaining resource state; (3) real `from`, filter, target, cancelable default action, changed/every cross-spec timing, once, and timer/observer cleanup; (4) ignored/disconnected roots and connected ShadowRoot traversal. Existing S04 queue/resource proofs remain applicable only to unchanged queue/request functions; they do not prove these new trigger/process behaviors. Keep all eight RF rows open pending the issued full native/package/docs gates.
