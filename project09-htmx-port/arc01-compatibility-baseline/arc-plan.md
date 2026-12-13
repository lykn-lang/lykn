---
project: project09-htmx-port
status: closed
version: "1.3"
---

# Compatibility baseline

Turn "full port" into a finite, versioned contract and a repeatable comparison.
The first slice freezes the upstream surface and the Canopy control. The second
proves an allowed way to run both implementations against the same real browser
and HTTP fixtures before the core implementation starts.

| Slice | Outcome | Required input |
| --- | --- | --- |
| [01 Upstream contract](slice01-upstream-contract/slice-plan.md) | Exact source, distribution, documentation, tests and license manifest; full parity matrix; open compiler/package questions and clear owners | Selected upstream line, Canopy's vendored files, current Lykn source |
| [02 Reference and feasibility proof](slice02-reference-and-feasibility/slice-plan.md) | Reproducible upstream-only browser control plus a bounded Lykn interop/build sentinel, with a documented plan to cover the full oracle | Reviewed matrix and explicit scope for executing probes and using any harness dependencies |

The first slice can read the official source, dist, docs and test definitions
before there is a product source branch. Arc01 distinguishes source inspection
from actual proofs of import graph, build, browser compatibility and timing.

The second slice should prove a same-origin GET with a native trigger, response
selection and DOM replacement, then one real EventSource connection and close.
Use the actual upstream assets as the control. Separately check the Lykn
compiler's ability to express required browser interop, callback receivers,
events and cleanup, export shapes and classic script distribution. Treat a
missing capability as a concrete compiler or package finding. Transfer any
necessary change to its owning scope before depending on it. Use a served
fixture with real HTTP and browser APIs, and pin browser versions and the
harness. This proof is an entrance to the port, with no claim of full parity.

At close, compose the upstream inventory, actual reference runs and interop
proof. Record whether `lib/htmx/` can use existing build, dist and generated
export paths as-is. Record the compatibility decision for distribution forms,
the accepted browser matrix, and which upstream tests need equivalent
real-substrate cases. The [arc ledger](ledger.md) owns those conclusions.
## Real lib/htmx build and dist gate

Arc01 Slice02 must exercise a real `lib/htmx/` member with the actual pinned
Lykn CLI and its generated package. Put it in an owned scratch workspace or
authorized task checkout, using the intended member path and source layout.
Build a small functional fixture with a compiled sibling import (initially
`./helper.js` in Lykn source), the core root, and an independent `./sse`
entrypoint. Use distinct observable exports so a mislabeled or missing
entrypoint fails. The SSE fixture exercises real browser EventSource on the
separately specified loopback route.

1. Run the supported `lykn build` and `lykn dist` on that workspace. Record
   the pinned compiler, workspace files, commands, exit statuses, emitted
   modules and generated manifest. Inspect the root and `./sse` export map
   and the emitted sibling reference. The exact `lib/` path is part of the
   oracle.
2. In a fresh consumer, resolve the staged package as a package and exercise
   both entrypoints. The consumer imports through the generated export map
   outside the source and build tree. Assert the two distinct results and
   the relative helper resolution; direct imports of individual generated
   files do not establish this acceptance.
3. Observe the actual resolved and retained module graphs with no import,
   core only, and core plus SSE. Keep the package present in all three
   conditions. The no-import case carries neither entrypoint; core only
   carries no SSE; core plus SSE observes both. Preserve required
   initialization. Repeat with the chosen application packaging route in
   Arc05. If the graph tool cannot expose the evidence, record an open gate
   and resolve the proof route before claiming success.
4. Record a failing control for one broken export target or unresolved
   sibling in the owned fixture. Keep this distinct from positive package
   staging and from full upstream browser parity.

HB-04 gates Arc01 exit and Arc02 entry. First try the established `.js`
source spelling. If it succeeds, #11 can finish in its own lane. A remaining
plan requirement for `.lykn` specifiers makes #11 an explicit prerequisite.
A failure specific to `lib/`, generated exports or consumer resolution gets
its own identified owner and fix or approved contract decision. Preserve the
fixture, observed inputs, both package graphs and the fresh consumer recipe
for independent reproduction.

## v1.2 execution checkpoint

The operator approved the complete arc on 2026-12-13. The coordination setting
is Sol/high, with independent Luna/high paths for implementation and review.
The inventory lives in S01 as a single slice. S02 uses read-only release
source and a dedicated disposable fixture workspace for browser, compiler and
package research. Its findings go to the existing issue owners as appropriate.
The exact Lykn source pin under test is release/0.6.x
`2d0470ea3ecddfe63bad77eeb062815021bf7314`. The assigned inventory author is
`/root/htmx_inventory_cc`. The separate reviewer and proof contributors are
recorded with their evidence.

## v1.3 closure — 2026-12-13

Both slices were accepted and the [composition gate](closing-report.md) passed.
The baseline identifies htmx 2.0.11 and SSE 2.2.4 as the frozen contract,
with Canopy's older core and same SSE bytes as its consumer control. Arc02
has a working Lykn/Deno source/build path using `.js` sibling specifiers.
The first port target is ESM with separately selectable SSE plus classic
browser delivery. Final classic global registration, distribution adapters,
test-runner reconciliation and acceptance browser coverage retain their
downstream gates. See the [reproduction evidence](slice02-reference-and-feasibility/artifacts/reproduction.md)
and [independent composition check](crc-verification.md).
