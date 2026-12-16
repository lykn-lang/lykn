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

HF-02 — bounded Lykn interop feasibility. In the `@fixture/htmx-fixture`
member, use `fixture/native-interop.lykn` and the real `fixture/server.lykn`
for four native specimens: mutable Headers/FormData reference identity plus a
real POST receipt; wrapper/child currentTarget and callback removal identity;
pending-fetch AbortController rejection/finally order while response headers
remain withheld; and an ack-gated C3/A9 ReadableStream boundary consumed by a
Lykn async generator/decoder with reader-lock release. The handoff specifies
routes, receipt fields, actions, timeouts, cleanup and wrong outcomes. Keep
these separate from root/SSE/helper marker exports. Both prove only current
compiler/host feasibility, never an htmx runtime or SSE host implementation.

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

Use one disposable root `/absolute/probe`. `compiler-source/` is the exact
c12e0da source archive. `source-workspace/` has `project.json` workspace
members `./lib/htmx` and `./fixture`; sibling `source-broken/` has the isolated
missing-sibling package; siblings `consumer-good/` and `consumer-broken/` each
own their `deno.json`, Lykn consumer sources, staged `target/packages/` copy
and `target/lykn/` outputs. Do not nest either consumer in a source workspace.
Use exactly the same package names, metadata, cwd and config paths in the
handoff tree. `consumer-good/deno.json` workspace is
`./target/packages/htmx-feasibility`; `consumer-broken/deno.json` workspace is
`./target/packages/htmx-broken-sibling-control`. Compile, graph, run and bundle
from the corresponding consumer root using that root's config.

The handoff gives the owned Cargo command, source-workspace `lykn build` and
`lykn dist`, narrow loopback server command, each good and broken consumer
invocation, expected output paths and failure route. The source README guidance
for cold ESM, browser.js global and Deno IIFE is local
`lib/htmx/README.md` in `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x` at
commit `c12e0da7373079be16b7f06a6cf45687a486242c`, not upstream documentation.
No current GitHub tracking ref contains c12e0da. An external maintainer needs
an accessible immutable source artifact/ref or a CDC/Operator-approved re-pin
and source comparison before compiler proof; this plan authorizes neither push
nor implicit re-pin. Upstream behavior controls use only the frozen dist files
listed in the Slice01 handoff.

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
