# Composition provenance preparation

The producer and schema test harnesses now accept the same five explicit
arguments as the read harness. Both forward the compiler source ID to the
real producer. The two guide commands use `COMPILER_SOURCE`. The producer
harness's deliberately invalid tool and manifest arguments were adjusted to
retain the intended negative controls.

The [four-path inventory](compose-provenance-source-sha256.txt) records the
source proposed for freeze. The pinned Arc01 compiler and approved esbuild
were used for both successful harness replays. Formatting, source checks and
whitespace checks passed. The [allowed replay](cdc-compose-provenance-replay-allowed.log)
contains exact commands and exits. The [initial sandboxed attempt](cdc-compose-provenance-replay.log)
failed on native compilation with OS operation not permitted. Native
subprocess access allowed the subsequent replay. The harnesses retain their
individual runtime receipts under the printed target workspaces.

This is pre-composition evidence. Replay with the actual composed compiler
and its source identity remains required.
