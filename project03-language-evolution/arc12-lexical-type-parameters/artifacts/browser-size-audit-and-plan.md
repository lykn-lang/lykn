# Browser compiler size before L2

2026-12-21. Operator approved the temporary 96 KiB cap and deferred
packaged-size work to the [backlog](../../artifacts/browser-packaged-size-backlog.md).
The read-only audit and original proposal follow. Baselines are the
promoted L0 compiler `ee48ef22` and private L1 compiler `06cc2343`.
The [L1 receipt](gates.md) and [earlier retention audit](../../arc04-qualified-adts/slice12-public-adt-exports-and-declarations/artifacts/browser-retained-dependency-audit.md)
record the preceding decisions.

## Measured bundle

| Source | Minified bytes | Gzip bytes | Room under 90 KiB |
| --- | ---: | ---: | ---: |
| L0 `ee48ef22` | 315,668 | 90,946 | 1,214 |
| L1 `06cc2343` | 319,335 | 92,144 | 16 |
| Increase | 3,667 | 1,198 | |

Measure both pins on the same Apple arm64 host with esbuild 0.27.4,
astring 1.9.0, and the canonical config and lockfile. Deno 2.9.6 and the
CI-pinned Deno 2.7.7 reproduce the same totals here. The canonical
`make bundle-size-check` includes the unchanged DD-37 historical source.
The L0 comparison uses an archive of the L0 packages and the same
measurement options. Scratch instrumentation adds esbuild's
`metafile: true` and reports contributed bytes. The resulting L1
minified IIFE is byte-identical to the pinned CLI browser artifact
(SHA-256 `10282e87b147c859d55d1f5960bc68e620869015f15c9a87a9f405ae9de092bd`).
The local CI-version result does not cover Linux CI.

## What ships

| Retained input | L1 minified bytes | Change from L0 |
| --- | ---: | ---: |
| Shared expander | 57,077 | +3,635 |
| Surface helpers | 41,877 | 0 |
| JavaScript compiler | 37,728 | 0 |
| Classifier | 36,975 | 0 |
| Surface type context | 29,093 | +32 |
| Binding projection | 22,697 | 0 |
| Astring ESM writer | 15,837 | 0 |

The 36 retained inputs already exclude the Deno macro loader, the
general host-invocation bridge and the Node path shim. Astring is the
only external package in the retained graph. Browser wrappers implement
compile, run, load and automatic script processing. The measured growth
is entirely in the shared expander and type context. Metafile attribution
measures minified bytes. Gzip savings require comparing complete bundles.

The bundled type context retains the three private methods
`inspectRequest`, `inspectRequests` and `inspectOwnedCase`. The source
census finds their callers in tests. In the actual minified IIFE the
three adjacent methods, including their separators, occupy 832 bytes.
That is a promising cleanup with a small likely payoff. Shared owner
facts, request settlement and L1 validation remain live. The retained L1
graph also serves current identity tests and the planned L2 work.

Earlier request-settlement and nominal-check sharing experiments
increased gzip size by 72 and 67 bytes. The latter also regressed a
real source program shadowing `get`. The S13 downstream ADT tree-shaking
work concerns the output of the compiler. See the
[earlier experiments](../../arc04-qualified-adts/slice11-local-qualified-nominal-activation/artifacts/d12-browser-size-experiments.md).

## Proposal

1. **One optional experiment at 90 KiB.** If the inspection view can
   move behind a static private entry point, test that change alone in
   a private checkout. Keep one expanded-unit graph and one resolver.
   Preserve sealed snapshots and the current identity probes, including
   exact owner and slot references. Leave browser compile, run, load,
   automatic scripts and diagnostics available. A runtime switch alone
   may leave the unused method bodies in the bundle.
2. **Stop promptly.** Spend at most one implementation attempt on the
   inspection split. End it early if it requires threading inspection
   state broadly or changing how owner facts resolve. A proposed useful
   result is at least 1 KiB of free space under 90 KiB. The measured
   832-byte minified span gives little reason to expect that result from
   these methods alone. Verify any candidate with the unchanged complete
   gzip recipe and the actual CLI bundle. Replay the L1 schema,
   diagnostics, Public identity, legacy and shadowing controls. Before
   accepting a change, run the canonical suites, actual build/dist and
   browser API smoke checks, and verify the embedded mirror. Confirm the
   gzip result in the project CI environment when authorized.
3. **Recommended for L2.** Approve a temporary 96 KiB cap (98,304 bytes)
   and put the bounded inspection pilot first in the packaged-size backlog.
   The measured span and the earlier failed experiments make a quick
   recovery of 1 KiB at the current cap unlikely.
   This gives L1 6,160 bytes of room. It is a budget decision based on
   the measured starting point. Measure at the first L2 checkpoint to see
   how much its implementation consumes. Preserve the entry point,
   measurement tools, historical comparison and actual size reporting.
   Record the cap change explicitly and revisit it after the size work.

## Packaged size backlog proposal

Start with the inspection split and audit what else the public compiler
retains through shared object methods. Then measure nominal owner and
export planning separately, using the known shadowing and protected-host
controls. Compare real shipping entry points and their consumers before
considering different packaging. Include the browser HTTP and DOM paths
when evaluating a packaging change, along with Deno and embedded consumers.
Report raw, minified and whole gzip sizes together. Restore a tighter cap
when verified savings support it.

Sol 6.1/high checked the planning history. Luna 6/high reviewed the
retained browser graph and found no obvious small change with meaningful
gzip savings. The arbiter reproduced the full measurements and counted
the private methods in the real IIFE. Compiler, Book and cap are at their
original pins pending review of this plan.
