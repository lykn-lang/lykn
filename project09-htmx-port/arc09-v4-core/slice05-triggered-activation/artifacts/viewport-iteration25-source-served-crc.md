# Iteration 25 source and served readiness CRC

## Frozen source

- Commit `39633627c12ca95f4f666c4eba7681ec9eaa33b1`, parent `7abc072559251ad24559310695e30dd374902b58`, tree `62ca222f097fb806c776f075b0d1eb830e38a02b`; clean, one authorized host path.
- `trigger-viewport-host.lykn`: `79420c6538035b8680edc4dc3f18bdd4fff41d024d9eee99ed55ee005361789a`.
- Normal emitted `trigger-viewport-host.js`: `5e1fe5472bbaf4737ae5fb5682d61c2966903f6c86d85706434ebe8974488aa5`.
- The sole behavioral correction is the repeated-target finalizer branch: threshold-crossing and intersect-repeat now require one unique accepted target equal to `vp-owner` and use that actual vector element. The distinct-target ordinal branch and the other case predicates remain intact. The normal output matches the frozen saved pair.
- Focused Lykn checks and lints, generated Deno check and lint passed. Normal build’s first attempt returned EPERM; the same narrow retry passed. This receipt does not characterize the first attempt as a pass.

## Staged copy and served graph

- Frozen root: `/private/tmp/lykn-p09-s05-viewport-stage25.pAZM3Al5/root`.
- Its 39-entry `root-tree.sha256` manifest is `5e7a4305a7bbe684639bf0af668a2c7a7fb1c22ca2b230a1acb0219f51fbc51a`; all entries verified. The source and emitted host match the frozen pair. The viewport server and protocol remain the iteration24 reviewed inputs (`trigger-viewport-server.lykn` `62cdba877adaef171b23ade8968eb9bf61bd8993c03cde92df52fee742c1d20b`; emitted server `37f234af7f1961ef419b8273dd0ed2c22b55eb3788308799fb696caaa70653c4`).
- Real served check: `/private/tmp/lykn-p09-s05-viewport-run25.3ug6thjC/served`. The changed host asset returned HTTP 200, `text/javascript; charset=utf-8`, 72,714 bytes, SHA `5e1fe5472bbaf4737ae5fb5682d61c2966903f6c86d85706434ebe8974488aa5`.
- The pinned Deno check of all three entry graphs exited 0 and fetched the expected 12 modules: three entries, host, controls reader, upstream module, and six candidate modules. Before and after health were both `{attempts:0, arrivals:0, controls:0, runs:0}`. The archived receipt has empty attempts/arrivals and one control entry for the receipt self-read. `entry.lock` SHA is `b20e9b3403a927746cef94a8e1bb2554bf132933bc62bd770d2deed94f3e1e23`.
- The owned process was stopped; listener absence and all 39 post-stop manifest checks passed.

## Boundary

This clears source/copy/served-graph readiness for the parent’s independent live guard. It contains no native browser action or viewport-case result. The iteration24 real protocol and all-route proof remain applicable because the server, protocol and HTML inputs are unchanged; iteration25 fixes only host-side interpretation of the already observed target vector.
