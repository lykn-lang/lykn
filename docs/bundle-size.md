# Browser bundle size check

Run the CI comparison with **Deno 2.7.7** and the committed dependency lockfile:

```sh
make bundle-size-check
```

The command exports the original DD-37 pre-pilot source from fixed commit
`4b9546cdba6bdcd4e5dd82d7cdf6cf58da9edde0` into a temporary directory, then
measures it and the current source using the same script, configuration,
dependency lockfile, and runtime. It bundles `packages/browser/mod.js` with
esbuild, minifies it, and compresses it with Deno's `CompressionStream("gzip")`.
The previous temporary 0.6.x hard cap was 112 KiB (114,688 bytes), approved
for LI-01 on 2026-12-22. The pinned C2 compiler measured 110,086 bytes.
The imported ADT reader and source checks measured 114,016 bytes, an
increase of 3,930 bytes. This left 672 bytes under that cap.
The Project21 Arc01 compiler measured 114,734 bytes and failed the 112 KiB
check by 46 bytes. The Operator approved a temporary 120 KiB cap
(122,880 bytes) for Project21 Arc01 delivery. Review the budget at Arc01
closing or before any further increase.
These numbers describe the browser compiler. They do not measure a
compiled application or a single imported module.

The previous cap of 108 KiB (110,592 bytes) was approved for the private
L3 Slice 02 close. The historical L2 cap was 96 KiB (98,304 bytes). During L3
Slice 01 the approved cap was 98 KiB (100,352 bytes), and the source measured
99,803 bytes on 2026-12-21. The Slice 02 candidate measured 100,530 bytes with
the pinned gate on 2026-12-21. That was 178 bytes above the historical 98 KiB
cap and 10,062 bytes below the approved temporary 108 KiB cap. The packaged-size audit
is queued to inform the longer-term budget. The L1 checkpoint measured 92,144
bytes. The check still reports growth from the historical source.

The historical commit must be available locally; CI fetches full history. A
missing baseline or failed measurement fails the check. The temporary source
export is removed on exit. `make bundle-size` remains available to measure only
the current working tree. Setting `BASELINE_GZIPPED` adds a comparison
against that value and enables the same absolute budget check.

The bundle CI job pins Deno and rebuilds both revisions because compression
output depends on the runtime and platform. Other CI jobs test current Deno. The Make target uses a frozen
lockfile so dependency resolution cannot silently change the measurement.

## Historical calibration and runtime upgrades

The earlier policy warned above 2,048 bytes of growth and failed above 5,120.
A controlled comparison under that policy on macOS arm64 on 2026-09-06 used
the same source, esbuild 0.27.4, and astring 1.9.0 with two Deno versions:

| Source | Minified bytes (both runtimes) | Gzip, Deno 2.7.7 | Gzip, Deno 2.9.6 |
| --- | ---: | ---: | ---: |
| DD-37 baseline, `4b9546c` | 105,439 | 27,630 | 27,906 |
| Before Arc16 implementation, `c58c82c` | 119,918 | 31,422 | 31,766 |
| Before planning reorganization, `ba48a24` | 123,436 | 32,438 | 32,808 |

The unchanged baseline itself grows by 276 compressed bytes on Deno 2.9.6.
Comparing both source revisions on Deno 2.7.7 gives 4,808 bytes of growth; on
Deno 2.9.6 it gives 4,902. Both remain below the unchanged 5,120-byte limit.
Comparing the new runtime's output against the old runtime's stored number
instead produces a false failure. Linux CI on Deno 2.9.6 reported 32,807 bytes
for the current source on both Deno 2.7.7 and 2.9.6. Pinning the runtime alone
therefore did not repair the comparison: the baseline must also be measured
on the same platform. The historical 27,630-byte observation remains evidence;
it is not a portable compression constant.

Before upgrading the measurement runtime or bundler, reproduce both the
historical baseline and current source with the proposed tools. Record the
versions, platform, and raw/minified/gzipped sizes. Any baseline recalibration
uses the original source. The absolute release budget is a separate policy
decision.
