# S04 classic regression offline CRC reconciliation

Date: 2026-12-18. This review used only retained files; no browser, server, or network replay was performed. Product source pin: `8edc648ff7e5cd96415bf9278939ee06696bd52c`; classic IIFE SHA-256 `8c56ceedc10cbac1f78677ccd8767df81648e812f7f747560f3e6b19dff6a301`.

## S2 candidate-classic

Primary operator record: `/private/tmp/lykn-p09-s04-s2-classic-iab-primary.md`, SHA-256 `9c5cd09c1a0428f06c415a385f5e885e45e4e1e6ed9052819cd5ec1c0b16d26a`. It records 44 browser actions, startup/readiness and plain classic script, 39 ordered default ACKs, then prefix, no-inheritance and append-order profiles. This is operator-observed browser evidence, distinct from the server receipts.

Retained server inputs:

- Default full: 153364 bytes, SHA-256 `9aab2817d2add2410527e484cb2fd61dfaf538601785e0f7ce0131ce3546f005`; compact SHA-256 `8852d19259b11a67cc3d6413265ac8880764997e8910097747d5cb3e8cc7a3f0`.
- Final full: 167631 bytes, SHA-256 `bd5ca76d074acae25db1da1073a95a3b56f695500f9314fdf4d6580d25a502a6`; compact SHA-256 `f81d7224d1c55a396490aef8174fa21b09ac0047e69c72e853279c6d58503473`.

I made a one-mode copy of the existing Lykn S2 inspection reader at `/private/tmp/v4-a09-s04-classic-reconcile/reader/inspect-classic.lykn` (SHA-256 `05c9c652c151563539909d0155d9269f4150508b84be15458163ecb76be17e75`), repointing it to copied current inputs and the actual run IDs. The existing reader method is described in `/private/tmp/s2-candidate-regression-crc-lykn-inspection-addendum.md`. Pinned Lykn `check` exited 0; `compile` exited 0 with the retained unused-binding warnings; pinned Deno 2.9.6 run exited 0, stderr empty. Run stdout SHA-256 `111894d6cd339520c3a232a830f78337354d3bf2e378e1dfe63eaf1804f04161`; emitted JS SHA-256 `ddf104cf2986424ac57a7a2cb6a0e0c9b0e22ace324b003d405042d95cd46a34`. The first compile invocation exited 1 because this fresh scratch lacked `target/`; after creating that directory, compile and run succeeded. No source or canonical planning files changed.

All 43 final ACK rows passed the reader's assertions: contiguous sequence, accepted HTTP match, empty mismatch arrays, observer checks and phase contract true, and global delta only 0/1. Final counts reconcile to 33 entries/completions, 43 ACKs (10 zero delta, 33 one); default to 30/30/39 (9 zero, 30 one). Default arrays were exact prefixes of final arrays. Group counts were default 39 ACK/30 entries, prefix 2/1, no-inheritance 1/1, append 1/1. Prefix detached continuation was ACK 40 with 31→31 and delta 0. Query/header assertions passed for no-inheritance and append order. Multipart sequences 6 and 7 preserved both files and exact bytes. Status 418/204 matched; 418 rendered response text is in the browser snapshot, while completion body is the empty request body. The full successful output is retained at `/private/tmp/v4-a09-s04-classic-reconcile/reader/run.stdout`.

The offline receipt projection verifies the saved server JSON, not the original UI interactions. Browser action ordering and visible state are from the primary operator record; global counts, HTTP matches, ACKs and wire fields are from server receipts. These sources agree on the recorded 39 default terminals and later 2/1/1 profile ACKs. This is only the accepted S2 classic regression evidence, not S04 RF closure or S04-specific behavior proof.

## Finite SSE candidate-classic

Primary operator record: `/private/tmp/lykn-p09-s04-finite-classic-iab-primary.md`, SHA-256 `6455c385cead7a7355eb4706549f21f7cb7292fda8bbe8c667b2a3c6af7ca447`. Browser trace: `/private/tmp/lykn-p09-s04-finite-classic-iab-trace.ndjson`, 24 lines / 3619 bytes, SHA-256 `49219b06c8c9ccd570e4c0a0d51709c2fb5a2558c6200858e41c513877437556`.

The browser record reports one Start click, one POST stream, four ordered accepted ACKs (`first`, `release`, `second`, `empty`, sequences 0–3), the 762.4 ms held state past the 500 ms default with signal unaborted and request resources retained, one actual `hx:release` DOM witness, same context/raw response and timer handle through before-response/finally, restoration after finally, second and empty frames retaining `second`, one `ended` close, and no browser warning/error messages. The trace is explicitly browser observation; it does not establish server ingress.

The separate saved server receipt `/private/tmp/lykn-p09-s04-stage.CBf9HG/finite-classic-run/receipts.json` (SHA-256 `d89d32ca5251169644865abe78265db23ede6c68e709e9104aa6895e3e563d73`) contains exactly one POST `/stream?runId=native`, body `probe=finite-post`, expected form/url-encoded headers and the same ordered four accepted ACKs. It records one finite stream closed true, cancelled/timedOut/failed false, and no errors. Saved health (`health.json`, SHA-256 `a704de0c4dab2b5e9683aaceb968b0551cf96196a54e33c07c0e6853b5f70c21`) is `ok`, one stream and one ingress. Its saved HTTP headers report 200 for receipts and health. Thus browser sequence/timing/resource observations and server request/ACK/stream data agree, while retaining their separate provenance.

No current browser or server proof was generated by this reconciliation. Parent-provided shutdown/port retirement status was not independently rechecked here. These regressions cover classic delivery and the accepted S02/S03 fixtures; all eight S04 RF rows remain OPEN.
