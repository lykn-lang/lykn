---
project: project09-htmx-port
arc: arc01-compatibility-baseline
status: closed
version: "1.1"
depends-on: [slice01-upstream-contract]
---

# Reference and feasibility proof

This is the closed v2 assignment. For the reopened Arc01, the
[current arc plan](../arc-plan.md) defines the v4 feasibility boundary and
[Slice01](../slice01-upstream-contract/slice-plan.md) supplies the next
inventory and probe handoff. A v4 Slice02 amendment follows that inventory.

Exercise the upstream core and SSE scripts and a small Lykn interop specimen
against the same real loopback server in the in-app browser. Independently
prove that a real `lib/htmx` source package can be built, staged and consumed.
This slice establishes feasibility and a reusable comparison, with the complete
port remaining on the later roadmap.

The operator authorized the full arc in Autonomous Mode with Sol/high
coordination and Luna/high implementation and review. The coordinator owns the
in-app browser. `/root/htmx_feasibility_cc` owns the scratch implementation.
`/root/htmx_baseline_review` independently reproduces selected package cases and
inspects exact browser receipts. Authoring and generated outputs live in an
owned disposable workspace. Source for the native CLI build is the exact
`release/0.6.x` tree `2d0470ea3ecddfe63bad77eeb062815021bf7314`. Use the
observed Deno 2.9.6 runtime. Record the exact binaries, configured Rust version
and the actual installed Rust version used to build. No product source edits
are part of the deliverable.

## Same substrate and discriminating checks

- Serve both pages and exact asset bytes from one real loopback Deno server,
  authored in surface Lykn. Use a shared fragment response with a selected
  target and a distinct sibling that must stay outside the replacement.
  A visible native click performs the same GET and selection on each page.
- Use real browser EventSource and a named message followed by a terminal close.
  Each page shows the received message and a closed state. Observe the request
  and exact terminal result. Exercise a callback receiver or event target,
  lifecycle cleanup, and a classic-script delivery proof or concrete tooling
  gap. The Lykn specimen is an independent bounded implementation for
  feasibility. The original upstream scripts remain the behavior control.
- Satisfy the [real package gate](../arc-plan.md#real-libhtmx-build-and-dist-gate).
  Use `lykn build` and `lykn dist` against `./lib/htmx`. Exercise the
  generated sibling and both distinct exports from a fresh staged consumer
  using real package resolution and the generated export map. Use an isolated
  broken-export or unresolved-sibling control.
- Keep the staged package present for no-import, core-only and both-entrypoint
  cases. Compare the actual resolved graph, compiled or bundled retained
  bodies, and runtime results. A source-map source name alone establishes
  neither dead nor retained output. Record a blocker if the available build
  tools cannot expose an adequate retained-output observation. Do not infer
  general tree-shaking support from the bounded fixture.

The artifact home is `artifacts/`. Preserve the source fixture recipes, real
tool outputs, sanitized browser evidence, relevant hashes and reviewer
dispositions. Record failures and corrections with their evidence. Reconcile
the consumer's frozen asset versions as source inputs, without issuing requests as an application
principal during this baseline.

### Dispatch boundary

The independently checked source identities, case corpus and upstream
request/swap/SSE control already supply the inputs for this bounded proof.
S01's remaining source-surface and downstream application crosswalk review continues alongside
the proof. The narrow proof uses the frozen inputs above. S01 acceptance and
the complete Arc01 composition gate still stand.

## v1.1 closure — 2026-12-13

The [closing report](closing-report.md) and [independent review](crc-verification.md)
confirm HF-01–04. Reproduction evidence distinguishes the actual in-app
browser run from independently reproduced Deno package and comparator checks.
The `.js` sibling spelling works for the staged Deno consumer. The generated
npm-style package does not expose the SSE subpath. The callback emission
finding has a working expression-form specimen for Arc02.

## Prepared v4 amendment — unissued and unexecuted

This appended proposal preserves the closed v2 assignment above verbatim. It is
not a reopening, authorization, or claim that any v4 proof ran. Slice01 v4
candidate inputs are `../artifacts/v4-release-manifest.md`,
`../artifacts/v4-contract-matrix.md`, and
`../artifacts/v4-feasibility-handoff.md`; CRC and CDC must review and issue
this proposal before implementation. The frozen oracle is htmx v4.0.2 commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430`; the Lykn source home remains
`release/0.6.x` commit `c12e0da7373079be16b7f06a6cf45687a486242c` unless the
issued task explicitly repins it.

Proposed bounded work is four independently discriminating sentinels, each
using the same real loopback server and a visible in-app browser action:

1. **Native request/context.** The server records method, URL, headers and body.
   A config-request hook mutates live request context before encoding. Prove
   the successful fragment target changes while a distinct sibling remains
   untouched; then exercise cancellation and a genuine HTTP error. Record the
   raw Response/body-consumption boundary and lifecycle order. No fake service
   or mocked fetch is acceptance evidence.
2. **Abort/race/history.** Hold an older real response, issue a replacement,
   and prove the old response cannot overwrite the new DOM. Use browser back
   and forward, with server receipts proving a refetch rather than cache-only
   restoration. Keep history restoration distinct from ordinary request
   cancellation.
3. **Stream and ownership.** A finite POST stream must deliver a named message
   before EOF while request ownership has already released; a persistent GET
   SSE stream separately exercises a named message and an unnamed swap, cursor
   propagation/reconnect, and terminal cleanup. Observe indicator/queue/finally
   effects; ordinary `after:request` is not an assumed release signal because
   core cancellation skips ordinary response processing while awaiting the SSE
   extension promise.
4. **Runtime/package interop.** Tiny Lykn specimens cover live mutable host
   references, callback receiver behavior, Promise/finalization, ReadableStream
   ownership and extension registration. Build the real `lib/htmx` source
   workspace and stage `lykn build` and `lykn dist` outputs, then use a fresh
   consumer to test no-import, root, root-plus-SSE, and an intentionally broken
   sibling. Exercise guarded cold ESM, classic global, registration/order,
   repeat imports and instance boundaries. Current source Deno metadata exports
   only root `./mod.js`; existing accepted v2 root-plus-SSE scratch results are
   historical and its npm descriptor omitted SSE. Any new binary must be built
   from the pinned source. A bounded new fixture is not a source-home feature
   claim.

For every row, preserve original HF-01–04 and other v2 bytes as history; append
new v4 ledger rows rather than rewriting v2 outcomes. Map all observations to
stable V4-* rows and preserve the full denominators in the Slice01 matrix.
Keep HxLive implementation Arc10-owned while retaining required core hooks.
Use real native request/server evidence; mocks may be inspected only as test
provenance and cannot close any sentinel. Keep failures, partial outputs and
unrun checks. No external consumer identities/private paths, package install,
publication, push, source product edit or runtime claim beyond the observed
fixture is authorized. The Arc01 composition gate and all future application
and human acceptance remain open.

Do not run the prepared work until CDC issues the prompt and records the actual
assigned model, tool identity/settings and review route. The source `make
check-cited-paths` gate scans source documentation and AGENTS at committed HEAD;
it does not validate planning packets. CRC must inspect candidate planning links
and anchors directly. Planning has no Makefile.
