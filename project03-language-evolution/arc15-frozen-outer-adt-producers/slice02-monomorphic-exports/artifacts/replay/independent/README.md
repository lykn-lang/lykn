# Independent F1.2 replay

All helpers and orchestration are authored in Lykn. prepare.lykn writes actual
JS and strict TS consumer inputs; no mock or replacement compiler is involved.
Run from this directory. Use a new LABEL for each replay: package destinations
must be new. DENO is the real cached Deno executable; BASELINE is accepted
e286159c, CANDIDATE and CONFIG identify the exact immutable candidate/stage.
Keep DENO_DIR set to the already populated real compiler cache and its directory
on PATH so native macro support can find Deno. No network or Python is needed.

```sh
"$BASELINE" compile bootstrap.lykn -o target/bootstrap.js
"$DENO" run --no-config --allow-read --allow-write --allow-run target/bootstrap.js "$BASELINE"
"$DENO" run --no-config --allow-read --allow-write target/fingerprint.js "target/$LABEL-before.json" "$CANDIDATE" "$STAGE" "$BASELINE" "$BASELINE_STAGE"
"$DENO" run --no-config --allow-read --allow-write --allow-run target/verify-exports.js "$CANDIDATE" "$CONFIG" "$LABEL-default" default
"$DENO" run --no-config --allow-read --allow-write --allow-run target/verify-exports.js "$CANDIDATE" "$CONFIG" "$LABEL-frozen" frozen-outer-v2
"$DENO" run --no-config --allow-read --allow-write --allow-run target/verify-edges.js "$CANDIDATE" "$CONFIG" "$LABEL"
"$DENO" run --no-config --allow-read --allow-write --allow-run target/compare-default.js "$CANDIDATE" "$CONFIG" "$BASELINE" "$BASELINE_CONFIG" "$LABEL"
"$DENO" run --no-config --allow-read --allow-write --allow-run target/verify-package.js "$LABEL" "target/$LABEL-frozen"
"$DENO" run --no-config --allow-read --allow-write --allow-run target/verify-sequence.js "$CONFIG" "$LABEL"
"$DENO" run --no-config --allow-read --allow-write target/fingerprint.js "target/$LABEL-after.json" "$CANDIDATE" "$STAGE" "$BASELINE" "$BASELINE_STAGE"
cmp "target/$LABEL-before.json" "target/$LABEL-after.json"
```

verify-package uses actual node from PATH and actual Deno. Optional arguments
three/four choose a fresh output label and explicit Node executable. It installs
the three compiler-produced package files unchanged in scratch node_modules.
Direct-file TS controls use an explicit link to the actual emitted declaration;
bare package TS controls contain no such hint and prove conditional resolution.

For planning, copy this README, bootstrap.lykn and the eleven source helpers named
inside it. Keep only these decisive JSON receipts: LABEL-before/after.json,
LABEL-default/observations.json, LABEL-frozen/observations.json,
LABEL-edges/observations.json, LABEL-fresh/observations.json,
LABEL-package/observations.json, LABEL-sequence/observations.json and
LABEL-sequence/api-results.json. Preserve selected checked/stripped mod.js,
mod.d.ts and package.json products when the owning evidence protocol requires
artifact inspection. Other generated consumers are reproducible from prepare.

For acdde5f2 use acdde5f2-replay-edges/observations.json as the final edge
receipt. The first edge run had an incorrect check-route expectation; source
and actual behavior show check supports explicit selected exports. The driver
was corrected and all 35 route observations passed. The six initial failures
were harness expectations, not product failures.

Final pin is 9ff3fcae3b6c2fdd9c71709a4d5db5c321b7e4cd, using LABEL=9ff3fcae.
The complete final functional replay passed with identical245-file manifests.
The cleanup-only correction was also checked by independently executing the
actual compiler test binary copied from parent's exact main.rs unit-test build:

```sh
"$DENO" run --no-config --allow-write --allow-run target/verify-cleanup.js "$CLEANUP_TEST_BINARY"
```

Require exactly one passed test, not a zero-test exit. Retain
target/cleanup-observations.json and target/cleanup-test-binary.json. CDC did
not rebuild Rust or rerun parent's full suite. The first copied lib.rs test
binary contained no such test and its zero-test result was not counted.

Also retain 9ff3fcae-portable-package/observations.json for the separately tested
portable Node command. Final root reports link here from their slice root as
artifacts/replay/independent/README.md.

The initial bare package receipt used /opt/homebrew/bin/node. A separate
9ff3fcae-portable-package receipt verifies the portable PATH command `node`
with the same actual compiler products. acdde5f2's functional counts remain
in the final verification report, with its lockfile caveat. Its stage acquired
only a generated deno.lock; all final child config calls now use --no-lock.
