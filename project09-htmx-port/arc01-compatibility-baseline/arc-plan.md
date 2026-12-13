---
project: project09-htmx-port
status: planned
version: "1.0"
---

# Compatibility baseline

Turn "full port" into a finite, versioned contract and a repeatable comparison.
The first slice freezes the upstream surface and the Canopy control. The second
proves an allowed way to run both implementations against the same real browser
and HTTP fixtures before the core implementation starts.

| Slice | Outcome | Required input |
| --- | --- | --- |
| [01 Upstream contract](slice01-upstream-contract/slice-plan.md) | Exact source, distribution, documentation, tests and license manifest; full parity matrix; open compiler/package questions and clear owners | Selected upstream line, Canopy's vendored files, current Lykn source |
| 02 Reference and feasibility proof | Reproducible upstream-only browser control plus a bounded Lykn interop/build sentinel, with a documented plan to cover the full oracle | Reviewed matrix and explicit scope for executing probes and using any harness dependencies |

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
