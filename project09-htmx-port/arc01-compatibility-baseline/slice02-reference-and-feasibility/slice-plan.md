---
project: project09-htmx-port
arc: arc01-compatibility-baseline
status: draft-unissued
version: "1.2-candidate"
depends-on: [slice01-upstream-contract]
---

# Reference and feasibility proof — prepared v4 amendment

This is a proposed, unissued Slice02 amendment. It does not authorize execution.
The historical v2 assignment and evidence remain in the original S02 planning
tree at immutable commit de2887e21e4e5aac691347bd1ec2e509fea11df4. The accepted
v2 HF-01–04 results are historical;
this draft reuses the four HF IDs for current v4-open rows in the accompanying
ledger.

The exact v4 reference matrix, assets and static source constraints are in
[Slice01 artifacts](../slice01-upstream-contract/artifacts/v4-release-manifest.md),
[contract matrix](../slice01-upstream-contract/artifacts/v4-contract-matrix.md)
and
[corrected feasibility handoff](../slice01-upstream-contract/artifacts/v4-feasibility-handoff.md).
That handoff is the source for the four sentinel routes. Slice01's issued
iteration01 and corrective iteration02, first rejected candidate and CRC
findings remain preserved history.

## Scope and ownership

The pinned upstream behavior control is the unmodified htmx 4.0.2 core/SSE
distribution. The actual htmx behavior work is a real same-origin HTTP and
in-app-browser control. A separate bounded Lykn source fixture uses markers to
test CLI/module/package feasibility only. It must not implement a fake htmx
host or fake SSE extension and must not be reported as the v4 port. The current
release/0.6.x lib/htmx package remains root-only and v2-bounded.

Current source candidate is the clean local release/0.6.x checkout at
c12e0da7373079be16b7f06a6cf45687a486242c. This is a source pin, not a claim
that an executable is already built. A new worker, actual compiler identity,
and review context must be recorded when CDC issues this draft. Keep generated
files and fixture inputs in their owned scratch/workspace homes. No product
source edit, package install, publication, push, release, external consumer
identity or private application data is in scope.

## Four bounded sentinel families

HF-01 — upstream native reference controls. Exercise real ordinary request
context, request headers, cancellation, status/error, selected fragment and
sibling control (Sentinel A); v4 hx-sync replace abort race and native history
back/forward refetch (Sentinel B); finite POST and persistent GET Fetch/
ReadableStream dispatch, cursor/reconnect and cleanup (Sentinel C). Use the
exact release assets and one real Lykn-authored loopback server. Capture actual
server receipts and browser DOM/event state.

HF-02 — bounded Lykn interop feasibility. Use small surface-Lykn specimens
for live host references, callback receiver, Promise/finalization, stream
ownership and marker module imports. This proves only current compiler/module
feasibility; it proves no htmx runtime or SSE host behavior.

HF-03 — real build/dist and fresh package consumer. Build the CLI from the
exact source pin with locked Cargo and actual configured toolchain. In a
separate fixture workspace containing lib/htmx, run actual lykn build and
lykn dist. Stage that generated package in a third fresh consumer and exercise
root and SSE-shaped marker exports, a real sibling helper, and a broken-sibling
control. Keep package staged for all import comparisons.

HF-04 — retained contribution and delivery forms. Compare no-import, root and
root-plus-SSE marker outputs with actual resolver graph, runtime markers and
bundled bodies. Test broken wiring, cold ESM, actual browser ESM/classic
activation, upstream SSE registration/load order, duplicate/repeat/instance
boundaries and generated declaration/notice contents. These remain bounded
fixture feasibility cells; Arc05 repeats the gate for the assembled product.

The four precise actions, sequences, exact upstream hashes, wrong behaviors
rejected, source witnesses and Arc05 minimum cells are in the corrected Slice01
handoff. The table in the current ledger maps these families to HF-01–04.
Do not weaken those criteria if a tool, browser behavior, compiler or fixture
fails.

## Concrete homes and commands proposed for later issuance

1. **Owned compiler source/build home:** first confirm shared source
   /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x remains clean at exact commit
   c12e0da7373079be16b7f06a6cf45687a486242c. From the disposable fixture root,
   archive that exact commit into owned `compiler-source/`; this leaves the
   concurrent release checkout untouched. Its rust-toolchain.toml pins 1.97.0.
   Record `rustup show active-toolchain`, `rustc --version` and `cargo
   --version`, then after issuance build with an owned Cargo target:

       mkdir -p compiler-source
       git -C /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x archive --format=tar c12e0da7373079be16b7f06a6cf45687a486242c | tar -xf - -C compiler-source
       CARGO_TARGET_DIR=/absolute/fixture/workspace/target/lykn/compiler-c12e0da cargo +1.97.0 build --offline --manifest-path compiler-source/Cargo.toml --locked -p lykn-cli --bin lykn

   Expected binary is
   target/lykn/compiler-c12e0da/debug/lykn. If offline Cargo reports an
   uncached dependency, record it and after issuance retry the same locked build
   with normal Cargo retrieval. Record direct SHA-256 and `lykn --version`. Do
   not install or switch toolchains; preserve any failure and return toolchain
   provisioning/re-entry to CDC/Operator.

2. **Separate source fixture workspace:** owned scratch fixture root with
   lib/htmx source package and fixture consumer tree. Use package name
   @fixture/htmx-feasibility, source mod.lykn, sse.lykn and helper.lykn, and
   proposed exports . → ./mod.js and ./sse → ./sse.js. Source imports its
   real helper with the established ./helper.js spelling. Root/SSE files expose
   distinct marker functions only. The broken control imports a missing
   generated sibling from Lykn source; generated JS and package descriptor
   are compiler-owned. From this fixture workspace root run separately:

   /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn build
   /absolute/fixture/workspace/target/lykn/compiler-c12e0da/debug/lykn dist

   Inspect outputs under target/lykn/build/htmx-feasibility/ and
   target/lykn/dist/htmx-feasibility/, including exports and declarations.
   The source package currently has only root ./mod.js; this fixture does not
   change that source feature or prove v4 host behavior.

3. **Fresh consumer home:** fixture/consumer with authored package resolver
   configuration pointing at a direct staged copy under
   target/packages/htmx-feasibility/. Keep it present for no-import,
   root-only and root-plus-SSE consumers. Compile each Lykn source to its own
   target/lykn/consumer/*.js path with the pinned CLI. Invoke the actual
   available Deno resolver, runtime and browser bundler separately for each
   case, after recording Deno version/binary identity and confirming the
   command exists. Do not install Deno. Required observations are actual graph,
   runtime markers, complete bundle bodies and a broken-sibling resolution/
   execution failure with phase and output, not source-map filenames alone.
   No shell loops or non-Lykn processing helpers are allowed.

The current source guidance for the existing cold ESM, browser.js global and
Deno --format iife recipe is
[lib/htmx/README.md at the assigned source commit](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/lib/htmx/README.md).
Do not attribute these Lykn delivery forms to upstream README. Upstream browser
controls are the actual frozen dist files listed in the Slice01 handoff.

## Stop and return rules

Keep failed and incomplete attempts, command exits, actual tool/browser identity,
exact asset hashes, server receipts and generated paths. Stop the affected HF
row when a required tool/host/API or supported output is unavailable. Record
owner and concrete re-entry; do not substitute mocks, hand-written JavaScript,
copied binaries or a simpler success criterion. No install or permission
broadening is authorized. Full core/SSE parity, useful declaration quality,
all package formats, full browser matrix, docs/book, maintainer and Operator
acceptance remain open for their owning arcs/gates.

Planning has no Makefile. The source check-cited-paths target only scans source
docs/AGENTS at committed source HEAD and does not validate planning. CRC must
inspect changed relative planning links and anchors directly. This draft and
its iteration01 prompt are prepared only; CDC must issue a reviewed assignment
before any Slice02 action.
