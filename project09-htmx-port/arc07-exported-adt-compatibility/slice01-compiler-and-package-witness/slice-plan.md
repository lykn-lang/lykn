---
project: project09-htmx-port
arc: arc07-exported-adt-compatibility
slice: slice01-compiler-and-package-witness
status: closed
version: "1.1"
---

# Compiler and package witness

Verify issue #9 at the compiler selected for the next htmx port work, and prove
that its owner-module pattern survives a real `lib/htmx` build, dist and fresh
consumer. This is a verification candidate, not integration or a release.

## Current preflight and authority

The Operator authorized Slice01 only in Autonomous Mode on 2026-12-13:
“Let's commit the Arc07 plan, then kick off Slice 01 in Autonomous Mode with
Sol 6.1/high and Luna 6/high. Verify #9 on the port's compiler pin and through
the real lib/htmx build/dist gate.” Stop after this slice; do not open Slice02.

CDC is the explicitly selected Sol 6.1/high context. CC and the subsequent
fresh independent reviewer are OpenAI gpt-6-luna/high contexts, as selected by
the Operator. Two-contributor arrangement with an additional fresh independent
review context for reproduced acceptance. Its reviewer writes
`cdc-verification.md`, identifying its actual context; CDC owns coordination
and retrospective, and does not claim that review as its own execution.

Actual CC context is `/root/slice01_cdc/slice01_cc`; independent reviewer is
`/root/slice01_cdc/slice01_review`, both explicitly dispatched Luna 6/high.
Reviewer begins with the frozen six pair/helper sources and immutable compiler
tree in a separate scratch/Cargo target while CC finishes package/browser
inputs. CC confirmed those six files frozen. Reviewer does not traverse mutable
package/browser fixtures until an explicit final handoff; review and source
outputs have distinct ownership. Its final verdict covers the whole stable
candidate after that handoff, not a prefilled success record.

Planning is `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
`planning`, starting at `fe85f5c4d80620fad6fd57119238c31abc696a79`.
Dedicated source is `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc07-slice01`,
branch `codex/project09-arc07-slice01-adt-witness`, starting clean at
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`. CC owns its mutable build outputs
and the slice evidence subtree while executing; CDC waits for its handoff before
mutating that subtree. All other worktrees and unrelated changes are protected.
Local scoped commits are authorized; no merge, rebase, remote push, publication,
remote CI, or Slice02 work is authorized.

Arc01's recorded compiler was `2d0470ea3ecddfe63bad77eeb062815021bf7314`.
Project09 has no later active compiler pin or implementation branch. This slice
therefore establishes `72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830` as its explicit
port verification pin, selected from current release/0.6.x. It is not a claim
that the historical fixture used those bytes. Project08's `9e67f980` pass and
`1a1cb052` regression source remain distinct historical evidence.

## Scope and engineering route

Reuse the exact committed issue forms and stronger paired fixtures from
Project08 `1a1cb052`, without using its compiler binaries. The only difference
between paired source fixtures must be the export wrapper. Build the native
CLI from the selected clean pin and import the public compiler from that same
pin. Both original forms print `42`; both stronger forms print
`[42,["getter-text",29],["a","b"],"guard-fallback"]`.

Copy Arc01 Slice02's actual `lib/htmx` workspace fixture to a new scratch home.
Add a separate owner module containing an inline exported typed ADT and local
match, expose an ordinary function through the root, and call it from a fresh
consumer of actual `lykn dist` bytes. Keep root and opt-in SSE entrypoints and
sibling-helper positive controls. Compile that fixture owner with the native
and public paths. Check generated JavaScript and required `.d.ts` paths without
hand-editing generated files. Imported-constructor typed matching is excluded.

Build both the ESM and classic browser delivery forms from the actual staged
fixture and exercise owner matching through the ordinary function. Use a tiny
Lykn-authored HTTP server and browser page, with original #9 output and stronger
fixture output visible. Root owns in-app browser interaction when supplied a
ready loopback URL, expected values and hashes. Deno execution of a browser
bundle alone must not be reported as an in-app browser observation.

Use a deliberate expected-value mismatch through the same real comparator as
the positive result (or reuse the real historical failing native compiler).
No compiler repair is authorized: a same-module failure returns to Project08
with exact pin and witness; a delivery discrepancy is classified separately.
This bounded verification stops at acceptance, an identified real failure, or
unavailable prerequisite requiring Operator resolution.

## Proof and artifacts

Artifacts live in `artifacts/` because reproducible witness source and distinct
command/runtime receipts are needed for review. Generated outputs stay in
ignored `target/` directories under disposable scratch/source homes. Preserve
significant failed attempts and their true exits. Record versions, source pins,
commands, output, consumed artifact hashes and limitations in
`artifacts/reproduction.md`; do not manufacture a log per trivial command.

Required gates are native/public pair, stronger fixture, negative comparator,
real fixture `lykn build` and `lykn dist`, both staged entrypoints, fresh
consumer, generated declarations where emitted, browser ESM/classic compilation
and real in-app execution. Run source `make check` if source implementation or
tests change; otherwise exact-pin native build plus the explicit behavioral and
package gates establish this evidence-only slice, not a full compiler audit.
Independent reviewer reproduces every newly proposed done row.

## Applied guidance and readiness

Testing 1.3.0 Validation Gates, Proportionate Proof and Execution substrate:
use real compiler/stage/runtime paths, a rejected expected value through the
same comparator, and distinguish source, package and browser observations.
Collaboration Framework 3.2.0 Independent Verification: CC evidence remains
attested until a fresh reviewer replays it. Lykn skill Types & Pattern Matching
and project AGENTS: keep owner-local typed matching, ordinary function exports,
source-root packages and generated output untouched. Existing Arc01 fixture
and Project08 exact paired witness are inspected and supply executable shapes.
Consequential choices are resolved; local helper names and port selection are
CC discretion. No new library API or compiler behavior is authorized.

## Assignment history

- 2026-12-13: `cc-prompt.md`, initial Slice01 assignment, superseded as current
  assignment by iteration01. No predecessor.
  Endpoint is independent Slice01 acceptance; five corrective iterations maximum.
- 2026-12-13: `cc-prompt-iteration01.md`, accepted refinement of `cc-prompt.md`.
  Correct inaccurate intake extents and recover partially read README before
  dependent behavior work. Behavioral/package scope is unchanged; initial
  prompt is preserved and remains binding. Native build already exited 0.
  Closed assignment: `cc-prompt-iteration01.md`; initial prompt superseded as
  current assignment, retained as its binding implementation contract.

## Accepted result

The fresh Luna reviewer accepted all five scoped criteria in
[cdc-verification.md](cdc-verification.md). CDC reconciled the ledger and
closing metadata after that independent review. Native/public pairs, real
`lib/htmx` build/dist and fresh consumers, owner-local matching and ESM/classic
browser delivery passed on the selected exact pin. The same real comparator
rejected a wrong expectation. Source remains unchanged at `72c7e3e5`.

The later observed `0ad98903` is a test-only child of that pin; this record does
not claim a build on it. Build declarations contain the owner signature, but
dist declarations are forwarding shims and no staged typed consumer is proven.
`make check` was not run for this evidence-only, unchanged compiler source.
The temporary server is stopped. All five rows are done; none is deferred or
silently dropped. Slice02, Arc07 composition and Arc05 remain unstarted/open
under their own authority. See [closing-report.md](closing-report.md) and
[cdc-retrospective.md](cdc-retrospective.md).

## Version history

- 2026-12-13 v1.0 — Open the Operator-authorized Slice01 witness and record its
  selected pin, ownership and mandatory real gates.
- 2026-12-13 v1.1 — Close after fresh independent native/public/package replay,
  byte-identical browser rebuild and root's in-app observation. Preserve the
  intake correction and subsequent disclosed checksum reconciliation.
