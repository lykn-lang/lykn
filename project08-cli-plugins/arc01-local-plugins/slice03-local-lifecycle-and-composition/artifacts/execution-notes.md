# S03 CC execution notes

## Intake and source-cited readback

2026-12-08, before source edits. Assignment `cc-prompt.md` and its full
manifest, `slice-plan.md`, nine-row `ledger.md`, repository/planning/project
instructions, parent project authority/DoD and Arc01 platform record were
loaded. I read the contract's product boundary, core ownership/failure
isolation, Invocation v1 and local-provider sections; accepted S01/S02
verification and closure; actual `plugins.rs::launch`,
`launch_lykn_project`, `wait_for_plugin`; the accepted executable/project
harness patterns; current README, CLI guide and repository skill. `examples/`
exists, but `examples/plugins/` is absent at the accepted source baseline. Installed
collaboration-framework Two-Contributor/Autonomous, testing, work-verification
and Rust process/ownership guidance remain as applied in the prior slices.
No design, scope or source-defect conflict was found.

Source identity was revalidated as clean `codex/cli-plugins-local`,
`c8251a68d1cec21aa2d99bf375db35a0e5437252`, tree
`25f3729a2ccbb8582a879ed8d73df6ce5c7ff351`; release ref remains
`82f1b65b92529979afd6c624183912ca31453927`. Planning was clean on `planning`
at issue `22e2d8782cb9d708d7793aeba46894487954cd75`. CDC assigned source/index
and this slice's evidence to CC; no unrelated changes or generated output were
found. No code or example edits preceded this readback.

### Binding design readback

- **S03-01/03; contract Invocation v1 and slice plan lifecycle boundary:**
  `plugins.rs::launch` starts the executable child with `Command` and
  `launch_lykn_project` builds synchronously then starts Deno directly. Both
  inherit I/O, context and foreground process group; `wait_for_plugin` returns
  numeric completion or the existing named abnormal-child error. Add a real
  Rust harness that reads stdout/stderr concurrently, waits for a distinct
  ready event while the process is alive before sending stdin, then asserts
  echoed bytes and numeric status for both providers. A separate selected-child
  SIGTERM witness must target only the reported direct child PID and assert the
  waiting CLI's command-specific exit1.
- **S03-02:** Unix signal fixtures install the Deno SIGINT listener before
  reporting readiness/PID and keep the event loop active using a timer. Start
  the CLI in an owned process group, signal only its negative group ID using
  validated native `kill` arguments, observe cleanup and bounded termination,
  and reap/terminate only known owned PIDs on harness failure. Unix-only checks
  are visibly `cfg(unix)`; no unsafe code, signal dependency, timeout/retry or
  descendant-tree guarantee is added. The automated group check is distinct
  from CDC's actual macOS PTY Ctrl-C witness.
- **S03-04:** one integrated consumer combines actual executable and project
  providers with a cross-kind duplicate, core collision and malformed
  unrelated entry. Public list/help, disabled/escaped selection, valid
  invocations and invalid core arguments must prove core ownership and no
  provider launch on core parse failure.
- **S03-05/06:** add a tracked paired `examples/plugins/local-provider` and
  `local-consumer`, with a named authored `.lykn` export, helper, concise
  help/command/long-running mode, explicit scoped consumer runtimeArgs and
  runnable README. In an owned fixture copy, exercise list/help/run/edit-rerun,
  exact context/tail/cwd, real broken consumer build and permission deny/allow.
  Link the example and accurate inherited lifecycle limits from existing
  README/guide/skill. No generated output is tracked.
- **S03-07:** local macOS witnesses can be attested here; no VM, image pull,
  workflow, remote branch or CI action is authorized. The exact-candidate Linux
  runtime population remains required and open pending separate Operator
  approval. No acceptance or waiver can be claimed from this local slice.
- **S03-08/09:** named focused suites plus unchanged `make check`, committed
  citation gate, explicit-path source/planning commits, preserved failed
  fixtures and a nine-row attested/open return are required. CDC independently
  reviews; doer evidence does not close rows.

No production change is indicated by the inspected process boundary. Work
remains within the issued test/fixture/example/docs allowlist. Linux is the
known external witness pending approval; all other design paths are resolved.

## CC implementation and gate return

The implementation remains within the issued allowlist. Source commits on
`codex/cli-plugins-local` are `76d4c4fb1ea8761673c720d0347a0564ffa6075f`
(lifecycle harness, Lykn fixtures, paired example, guide/README/skill links)
and two README-only accuracy commits `e8e3e7a60a9e1d2c27e876cd6702557546969b51`
and `dacb3a7968c367995a6ed15f0cfff75694019cb8`. Final source HEAD is
`dacb3a7968c367995a6ed15f0cfff75694019cb8`, clean; release ref remains
`82f1b65b92529979afd6c624183912ca31453927`. All source commits used explicit
paths and verified contiguous real-LF Codex/Billo trailers. No generated
output is tracked.

On final product/test content at `76d4c4fb`, the six focused commands passed:
binary207, lifecycle5, project8, executable4, permissions16, scaffold1;
0 failures. `make check` passed exit0 with release build, Clippy, format,
Lykn syntax and lint, Rust workspace tests, JS/Lykn 1,578 tests/67 steps,
documentation482, and cited-paths64 documents/601 historical citations.
The original gate output is retained at `target/lykn/s03/make-check.log`.
The two subsequent changes are documentation-only accuracy edits to the
example README; the exact final HEAD reran `make check-cited-paths`, which
passed64/601. The CC full gate is attributed to `76d4c4fb`, not claimed as a
rerun on final documentation HEAD; CDC's exact-final-candidate independent
gate is pending.

Focused lifecycle observations: both adapters delivered READY and live stderr
before input, echoed `LIVE_PAYLOAD`, then returned23; both group-SIGINT
launches printed cleanup, terminated the provider, and the host status was
Unix signal2 on this macOS execution host. Selected-provider SIGTERM yielded
the exact named stderr diagnostic and host exit1 for each adapter. The copied
example ran help and normal invocation with exact five-field context/tail,
edit-rerun observed only the new helper marker, ungranted read returned
`NotCapable`, an explicit scoped read grant succeeded, and a deliberately
broken consumer build failed without blocking provider invocation. The mixed
catalogue showed valid commands in list/help while duplicate, malformed and
core-collision names were disabled with diagnostics; valid providers ran,
escaped core selection and invalid core args stayed core-owned.

During iteration, the first compiled signal fixture exposed an empty callback
that emitted invalid JavaScript; the callback now returns0. The source export
was corrected from invalid target `.` to the explicit public target
`./main.lykn`; readiness output parsing was corrected to read the yielded
property. An initial assumption that SIGINT listener setup needed `--allow-sys`
was disproved by the permission-free fixture; the tracked example now grants
only `LYKN` and `LYKN_PLUGIN_CONTEXT`. These were fixture/document corrections,
not production changes or remaining failures.

All nine ledger rows remain **open** pending independent review. S03-07 remains
open: CDC macOS PTY Ctrl-C and the exact-final-candidate Ubuntu/Linux runtime
population have not been performed by CC; no VM/remote action was authorized.
No external population is claimed. The source candidate is returned for CDC
reproduction, independent gate and PTY witness; acceptance/closure remains
CDC-owned.
