# Native browser and exact-commit gate receipts

## Startup, late import, and missing targets

Root exercised eight native button clicks in the ChatGPT in-app browser on
2026-12-14. All cases used distinct fresh pages in tab 61 on owned loopback
fixture session 24118 at `127.0.0.1:8116`. The fixture was frozen from
`42ab1325f508c41237f9caee4f42f2c31eeee1e6` on
`codex/project09-arc03-core-parity`, worktree `.worktrees/project09-arc03-core`.
The opening source and compiler pin was `fede5999b6b40bc4e35637e7edf95ae759445345`.
The actual selected compiler was frozen CLI SHA `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`.

The fixture attached passive listeners before either product, reported a
visible Ready marker after BODY load, and rendered its scalar receipt after the
native button action and the 150 ms observation window. Root also read each
actual HTTP receiver counter directly, outside the browser observer. No
explicit `process` call contributed to startup activation.

| Route `/case?mode=…&case=…` | Native clicks | Receiver count | Observed result |
| --- | ---: | ---: | --- |
| Upstream `startup` | 1 | 1 | BODY startup sequence and `mutated-response` |
| Staged ESM `startup` | 1 | 1 | Same sequence and response |
| Generated classic IIFE `startup` | 1 | 1 | Same sequence and response |
| Staged ESM late `startup` | 1 | 1 | Imported at `complete`, then BODY process/load and `mutated-response` |
| Upstream `local-missing` | 1 | 0 | Exact local target-error projection, unchanged `initial-target` |
| Staged ESM `local-missing` | 1 | 0 | Same projection and DOM |
| Upstream `inherited-missing` | 1 | 0 | Exact inherited target-error projection, unchanged `initial-target` |
| Staged ESM `inherited-missing` | 1 | 0 | Same projection and DOM |

All three ordinary modes recorded `DOMContentLoaded` at `interactive`, then
`htmx:beforeProcessNode`, `htmx:afterProcessNode`, and one `htmx:load` with the
actual BODY as event target, followed in these observations by `window.load`
at `complete`. The late witness recorded `DOMContentLoaded`, then `window.load`
at `complete`, then before/after process and one BODY `htmx:load`, all three
at `complete`. Its driver receipt recorded `lateImported=true` and
`lateImportReadyState=complete`. This establishes event ordering in the
observed browser, with no exact timer or broader startup-config claim.

The successful request in each mode was one bodyless GET to
`/receive?mode=<mode>&case=startup` with `HX-Request=true`,
`HX-Trigger=run-response`, and `HX-Target=swap-target`. The late counter was
queried directly before and after the click and went from zero to one. Each
missing-target event reported an own `error` equal to `htmx:targetError`,
`target` equal to `#missing-local` or `#missing-inherited`, and the actual event
target and detail `elt` as the connected `run-response` button. Those four
receivers stayed at zero. Full generic error dispatch/logging is a later claim.

Root independently read the following SHA-256 values from served bytes.

| Asset | SHA-256 |
| --- | --- |
| Pinned upstream classic | `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717` |
| Actual staged mod.js | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| Actual staged runtime.js | `e987009af846018d945b5ef0b3d6394bdff5de0d66f60c413e53cc7316a66de3` |
| Actual classic IIFE | `2da40089c47ffb4a22df78c15cc88a62ea4ac016adb34ba2c59048f7d8162f83` |
| Observing fixture | `a8340bc34797184faff197965b07e4561cd7bc1b7376da172efa677fc826d570` |
| Late driver | `2faa54828cbf78ca5f8406378ee1ed279d2c528d1693516add3dbc2955fa183c` |

Root released the frozen fixture to CC after the final direct HTTP read.
The late and startup receipts are root-attributed browser observations.
Independent product package evidence remains separately attributed.

## Provisional native repository gates

Root ran canonical `make check` in the isolated real Git checkout at
`62c534d0848b6582bbdd91525fab2465ca4fe9d2`. It exited zero with 1,662 tests,
76 steps and 482 documentation checks, and the checkout was clean. Root then
ran the normal standalone `make test-suite` with generated dist absent at
exact `7da10a16b22367b85ffb2f6248909f7f2d9ba2b2`, followed by canonical
`make check`. Both exited zero with the same corpus and no failures.
`7da` to `42ab` fixes only the server's pinned upstream asset path. These
are provisional repository receipts; exact final candidate gates still apply.

Log directory: `/private/tmp/lykn-p09-a03-gate.ssmkTR/`.
Files: `s01-62c534d0-provisional-make-check.log`,
`s01-7da10a16-no-dist-test-suite.log`, and `s01-7da10a16-make-check.log`.

## Dynamic DOM, action, and target matrix

Root exercised 35 fresh native button actions in in-app tab 61 against the
frozen dynamic fixture at `127.0.0.1:8116`. There were 16 upstream/ESM pairs
and three representative genuine classic-script cases. Product runtime bytes
remain those from the earlier startup receipt. The original fixture freeze was
`d60cf85f24a383d3da3138d6df79fd60a287f7ea`, with the same complete tree after
its tip-message correction at `357e61cc564998743f79bece486c09f861bfa7ca`.
The verified tree is `4cf0e98ac85029204536e5e7e50856ec387c4489`.

Root independently read 40 zeroed HTTP counters before any action. The
postflight had 24 counters at exactly one and 16 at zero. Those zeros include
11 browser actions that made no request and five negative controls covering
stale verb or mutation paths. All 16 paired observations matched on request
count/method, target header, final content, named process and cleanup phases,
selected swap event targets, and connected/detached completion. The comparison
normalized the mode name in the fixture heading and ignored clock values.

| Dynamic case | Requests per tested mode | Actual result in upstream/ESM |
| --- | --- | --- |
| `idempotent` | GET 1 | Two explicit process calls and initial processing produced one before/after pair on the button. The response landed in the external target. |
| `verb-reinit` | DELETE 1 | Two process pairs before DCL, then a single DELETE with zero entity bytes to the new route. Old GET route counter remained zero. |
| `mutation` | GET 1 | The listener rewrote the action during beforeProcessNode. One pair preceded DCL and one followed it, consistent with retaining the old pre-callback hash. Success received one GET and the independent `/fail` counter stayed zero. |
| `selector-process` | GET 1 | Actual `process('#run-response')` initialized once before DCL. The later native click reached the external target. |
| `text-process` | GET 1 | Explicit `process` on an actual detached Text node completed without preventing later button processing and native activation. |
| `disabled-own`, `disabled-ancestor` | 0 each | No button process pair, cleanup on the button, target unchanged. |
| `dynamic-disabled` | 0 | Button initialized. Adding the ancestor attribute without calling process caused action-time cleanup and withheld the request. |
| `disabled-cleanup` | 0 | Explicit processing of the disabled ancestor cleaned it and its button. Removing disable without processing left the button inactive. |
| `reenabled` | GET 1 | Processing again restored one native request and the selected swap. |
| `custom-disabled` | 0 | Actual configured selector matched the ancestor. Button stayed uninitialized and emitted cleanup with no request. |
| `data-alias` | GET 1 | `data-hx-get` and `data-hx-target` selected the real external target. |
| `empty-action` | GET 1 | Empty `hx-get` reached the current fixture `/case` path with HX headers and updated the target. |
| `this-parent`, `this-empty-hx` | GET 1 each | Both targeted `fixture-main` and replaced its children. Completion on the detached button was followed by connected main completion. |
| `this-empty-data` | GET 1 | With empty `data-hx-target` the button owned the swap target. The external target remained unchanged. |

Classic independently matched native `verb-reinit`, `dynamic-disabled`,
and `this-parent`, including zero old-verb hits and the same surviving
ancestor after the main swap. The DELETE cases carried zero actual entity
bytes. The receiver still exposed a non-null body stream in all three modes.

The independently reread served hashes were upstream `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`,
runtime `e987009af846018d945b5ef0b3d6394bdff5de0d66f60c413e53cc7316a66de3`,
classic `2da40089c47ffb4a22df78c15cc88a62ea4ac016adb34ba2c59048f7d8162f83`,
observer `004e843821df88ab9eacf3019fdfa8347b0c5cf45edb8114b788390435bc9105`,
ESM driver `f0ff9de4561caf0587616741220cd126e294b86a7f93377dbb50c692cfa4ae72`,
and global fixture driver `60194dcf7b35637f5320fbd5a580e991114cada12bb5a753569d7b2f2f1cc6da`.
Root released the server and bytes after the independent count/hash pass.
This matrix covers the named ordinary cases. Full-core catalog coverage
remains a separate reconciliation obligation.

## Final own-element controls and repository gates

The conforming successor branch `codex/project09-arc03-core-parity-verified`
recreates the full reviewed dynamic tree in `76088efa38662fb37193d77f18473ec74cd9807f`
from released `fede5999b6b40bc4e35637e7edf95ae759445345`. Root verified the full
identical tree `4cf0e98ac85029204536e5e7e50856ec387c4489` and an intact two-line
co-author trailer. The original proposal branch remains preserved. Final
`1539449b40084f9973a742a71a456ed20d790a6a` adds only the ESM/global drivers and
observer changes for own-disable witnesses. The product runtime, staged mod,
IIFE, and server source remain byte-identical to the previous tested product.

Root began with fresh counters as verified by CC and exercised four native
button actions in the in-app browser, tab 62, at the final frozen fixture
session 44030. Upstream and ESM `own-dynamic-disabled` both had the empty
`hx-disable` attribute present directly on the button at click. Each recorded
one before/after process pair, then action-time button cleanup, no completion,
unchanged `initial-target` and a zero request count. The two `own-reenabled`
cases both lacked the disable attribute at click, reported before/after process,
then own cleanup, then an additional before/after pair and normal completion.
Each made one real bodyless GET and inserted `mutated-response` into the external
target. Root independently confirmed all four final HTTP counter records.

The final direct served hashes were observer
`411724d90c5512c326ee2c9c336035503ae486c5841a5c22c70015c85533a4be`, ESM driver
`33bfbe839c81c453a00d4832b4deebe62d9938dba3cb025e385a3ed6501aa41e`, global driver
`8aee26a6dddffe418bee5b5f3586a88dc098065a4846422bffa7a654a67a530b`, runtime
`e987009af846018d945b5ef0b3d6394bdff5de0d66f60c413e53cc7316a66de3`, and classic
`2da40089c47ffb4a22df78c15cc88a62ea4ac016adb34ba2c59048f7d8162f83`.
Root released the final fixture after the count and hash readback.

Root ran the unmodified standalone `make test-suite` from a clean detached
checkout at exact `1539449b40084f9973a742a71a456ed20d790a6a`, with generated
`target/lykn/dist` absent, followed by canonical `make check`. Both exited
zero. Each JS/Lykn corpus run passed 1,662 tests and 76 steps with zero failures.
Canonical check also passed 482 documentation tests, Rust, build, lint and the
committed-path check. The verification checkout was clean after both.
Logs in `/private/tmp/lykn-p09-a03-gate.ssmkTR/` are
`s01-1539449b-no-dist-test-suite.log` and `s01-1539449b-make-check.log`.
The earlier original d60 fixture tree also passed both gates before the metadata
recovery. Its pre-correction commit is still held by
`evidence/arc03-s01-d60-original` in the disposable verification checkout.
