# Root IAB observation — upstream ESM ordinary parser failure

Root03, 8162, PID5622/session97286, browser tab306, case `parser-corpus`,
run `s05-uesm-t01`, nonce `s05-ordinary-uesm03`. Source
`a8b2521807f97278f910765136a98382e8960d68`, tree
`d7d20050575ba3e8c8026d2e1bb40c681c3b362f`. Upstream served ESM SHA256
`de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`.
Host SHA256 `23fbb004a68585d792e26e9122facce6633575272b02734ffcfe1a6b8b1667ec`,
selected-template prelude SHA256
`bfcdc8d956e71656d6f245b842b423c0c718dc10270912ad8127fd93f2b9a637`.
Independent release SHA256
`04b4099116614f2ee29792ec55304400967a10b6f36bcbce6f00e278b9f6f8bc`.

Exact guard originals in adjacent `root-guard/`, before/app attempts 0,
arrivals 0, controlAttempts 0, registered runs 0. Afterwards 0/0/3/1.
Real IAB startup displayed `ready: upstream-esm / 4.0.2`, fifteen reported
extension fields, actual `after-init` targeted at `trigger-on-trigger`, actual
`after-process` and readiness with bodyProcessSeen true. Read-only DOM
inspection found `trigger-on-trigger` connected, inside `#trigger-stage`,
outside TEMPLATE and intentionally disabled. Startup error/warn console [].

Root clicked `#trigger-parser-corpus` exactly once. Raw readback showed one
matching `parser-corpus-case` for `__parseTriggerSpecs.js:3 single event`,
input `click`, threw false, actual and expected `[{"name":"click"}]`, own keys
`[["name"]]`, at 8608.5ms. Then `terminal-failure` at 8608.8ms with `Error:
pinned parser corpus must accept 45 literal outcomes across 44 source
declarations`. The fixture recorded one actual, trusted, cancelable,
unmodified click targeting `trigger-parser-corpus`, defaultPrevented false,
config count zero at the click, at 8610.6ms. It reported one correlated
`terminal-failure-retired` at 8628.3ms, same identity and message. Terminal
text `FAILED: Error: pinned parser corpus must accept 45 literal outcomes
across 44 source declarations`. Error/warn console []. No onTrigger click,
Validate, reload or later case or mode. The separate CDC/CRC cutoff verifies
authoritative receipts and process retirement.

Direct root read of exact served `root-guard/06-host.body`: line 876 opens
`for (const testCase of corpus) {`; lines 940–942 run the all-counts throw
inside that loop, followed by success/real onTrigger setup through line 970;
the loop closes at line 972. Two independent `rg -o ... | wc -l` reads count
45 literal declarations in each of source and exact served emission. The
browser matched the first input before the fixture's misplaced aggregate
check. This evidence does not run or accept the other 44 outcomes or any
onTrigger callbacks. No new browser interaction followed the stop.
