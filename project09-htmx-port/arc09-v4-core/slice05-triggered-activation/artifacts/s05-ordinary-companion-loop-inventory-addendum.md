# S05 companion loop inventory — read-only addendum

This note supplements `/private/tmp/s05-ordinary-controlflow-crc-return05.md` (SHA-256 `69153807bdc39dea795f5b754c16e66c6df44b827af1a443daae9c6534a020b5`) and its factual correction (`/private/tmp/s05-ordinary-controlflow-crc-return05-addendum.md`, SHA-256 `5af36a8f2ebcdc20d8bb21135686e818a9c5c98a3ca8d760c6e2aa44581535fc`). It is static inspection only; no execution or gate credit is added.

Pin remains source `a8b2521807f97278f910765136a98382e8960d68`. Companion source/output hashes:

- `fixture/controls-reader.lykn` `d892ed7f0d7e96a59b103a5346f9b407605f5486fc7458ae66d08b3e64370cf6`; emitted `target/lykn/build/htmx-v4-host/controls-reader.js` `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`.
- `fixture/trigger-server.lykn` `95540e66620695e193aea5fa30e7bdeb7d552c827d37c8359a0375896578aaa4`; emitted `target/lykn/build/htmx-v4-host/trigger-server.js` `9fa5538e5bf4be182568577b6a36fa0325bfebff2a02acb7cf5039cd27bda76a`.
- `fixture/trigger-protocol.lykn` `248063d96052aa55f099fabddd6a1405be2752e68648b4848663bdc27f3f5b17`; emitted `target/lykn/build/htmx-v4-host/trigger-protocol.js` `b9f1f12a916897811655b8d4c174a5733122eb1511e08cfd97d407eb6873f430`.

The five remaining emitted loop sites were read directly:

- Reader `controls-reader.js:35` and `:120` consume a real `ReadableStreamDefaultReader` until its `done` result. Their bodies are raced against a 5000 ms deadline; the corresponding `finally` blocks clear the timer and attempt `releaseLock` (`:73–80` and `:165–173`). The byte reader's chunk-copy loop at `:141–149` copies the already-read chunks into the sized `Uint8Array`; offset advances by each chunk length. Reader errors are retained, cancellation is bounded, cleanup errors are recorded, and the read error is rethrown after cleanup. No additional loop-control/finally defect was found in these inspected paths.
- Server `trigger-server.js:394–400` iterates a snapshot `Array.from(state.waiters)` when a validated terminal failure arrives, deletes each waiter's held state, and resolves it with `failure`; this finite snapshot avoids mutating the collection being traversed. No additional loop-control defect was found there.
- Protocol `trigger-protocol.js:214–222` polls the actual `/trigger/view` for the requested held slot, bounded at 6000 ms with a 25 ms delay, and throws if no held ordinal was observed (`:223–225`). No additional loop-control defect was found there.

Together with the 21 emitted host loop sites inventoried in return05, this accounts for the 26 `for`/`while` sites in the frozen eight-JavaScript chain. Prelude and three mode entries contain no such loops. The confirmed parser and G4 host loop/control-flow defects, plus the G1/L1/L3/L4 finalizer defects, remain as stated in the prior receipt and addendum. This static inventory does not establish runtime behavior or clear any S05 row; the root03 browser run stopped at the parser-corpus failure after the single Run parser corpus control click.
