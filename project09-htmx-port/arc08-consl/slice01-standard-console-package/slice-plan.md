---
project: project09-htmx-port
arc: arc08-consl
slice: slice01-standard-console-package
status: closed
version: "1.3"
planned-release: null
---

# Standard console package

Deliver a reviewable, locally committed `lib/consl` workspace member exposing
one default `@lykn/consl` namespace with the 19 standard native pass-throughs.
A fresh external consumer must import the actual staged package by name in
Deno 2.9.6 and the ChatGPT in-app browser. Integration, publication and release
remain Operator-owned future actions.

## Authority and current preflight

Duncan authorized Arc08 Slice01 in Autonomous Mode on 2026-12-14,
America/Chicago, explicitly selecting GPT-6.1 Sol/high for CDC and GPT-6
Luna/high for implementation and independent review. The execution endpoint
for this assignment is Slice01; do not automatically start Slice02.
The arrangement is CDC coordination plus one CC and one distinct read-only
reviewer. CDC owns all planning mutations and records the actual reviewer
return in `cdc-verification.md`; that record attributes the review context.
Root separately owns actual in-app browser observation.

| Actual context | Role and requested configuration | Ownership |
| --- | --- | --- |
| `/root/consl_cdc` | Operator-selected GPT-6.1 Sol/high CDC | Planning, assignments and closure |
| `/root/consl_cdc/consl_cc` | Explicit `gpt-6-luna`, high, fresh context | Sole source/index/build mutation owner |
| `/root/consl_cdc/consl_reviewer` | Explicit `gpt-6-luna`, high, distinct fresh context | Read-only independent review; owned temporary replay clone/output |
| `/root` | Browser observer; no substitute runtime identity claim | Actual ChatGPT in-app CUA/native dev.logs receipt |

Contributor launch requests used the exact approved settings; no unreported
backend identity is inferred. Reviewer may replay in its own fresh local clone
of the stable candidate so Git-aware gates and outputs do not collide with CC.

- Planning: `.worktrees/planning`, branch `planning`, initial Arc08 plan
  v1.1 at `3f03d3f0`; existing Project09 layout remains authoritative.
- Source: `.worktrees/project09-arc08-slice01`, branch
  `codex/project09-arc08-slice01-consl`, created clean from
  `release/0.6.x` at `78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`.
- CC exclusively owns source edits/index/build outputs during implementation.
  The reviewer gets stable source only after CC returns a candidate commit.
  No other source worktree or concurrent Arc07/Project10 file is owned here.
- Real Deno: `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno`
  (2.9.6). Build the real `bin/lykn` at this source pin before using it.
- No mocks, replacement consoles, fake services, handwritten JS helper logic,
  Python execution, host global writes, Git identity changes, remote actions,
  rebase, merge, publication or release. Narrow sandbox escalation is permitted
  through the actual tool approval flow; rejected checks stay explicit.

## Binding scope and implementation decisions

Allowed source changes: root `project.json` workspace/import wiring;
`lib/consl/deno.json`, `lib/consl/mod.lykn`; focused Lykn tests under
`test/lib/`; narrowly necessary owned fixture Lykn files under ignored
`target/` and the slice's evidence home. No compiler/Rust, htmx, SSE,
book, guide, README or surface-example rollout in this slice.

The exact standard surface is `assert`, `clear`, `debug`, `error`, `info`,
`log`, `table`, `trace`, `warn`, `dir`, `dirxml`, `count`, `count-reset`,
`group`, `group-collapsed`, `group-end`, `time`, `time-log`, `time-end`.
Lykn spelling maps to native camelCase keys. Default export is binding
Operator authority and a deliberate exception to the named-export preference
in source guide 01 ID-07 and JS skill. No helpers/extras yet; those remain
Slices02/03, and documentation rollout remains Slice05.

Use a separate façade with enumerable getter descriptors for those 19 keys.
Recommended getter: read `globalThis:console` once into a local binding,
read its native method by the current key, and return `(js:bind member host)`.
This is a design sketch, not a claimed compiled specimen. It gives live
member lookup, native receiver, no authored invocation frame, and unchanged
argument count/identity/order, return value and thrown error. Do not cache
native methods at import, wrap/format/coerce arguments, create separate
counter/timer/group state, assign to the native console, or introduce runtime
dependencies. Missing host-standard behavior follows the native lookup/bind
failure; no polyfill. Only the separate façade receives descriptor writes.

The package root is `mod.lykn`, runtime kind, version `0.6.0`, scoped
name `@lykn/consl`. The initial `exports: "./mod.lykn"` declaration is
superseded by `exports: {".": "./mod.js"}`: root inspected the first real
dist and found the string unchanged while runtime staging includes only JS.
The manifest's actual export must exist; derive fresh consumer import maps
from that generated export instead of bypassing it with a handpicked JS path.
Use native `lykn build` and `lykn dist`; inspect generated
manifests/ESM/declarations rather than editing them. A forwarding `.d.ts`
shim does not establish useful public types. Preserve that limitation honestly.

## Source-grounded route and guideline application

Source reconnaissance at the pin inspected `project.json` (three existing
workspace members), `packages/testing/deno.json`, `packages/browser/deno.json`,
Makefile `test-suite`, `test-lykn`, `common-checks`, `check`, and existing
`test/surface/obj_test.lykn`, `fn-lambda_test.lykn`, and `js-interop_test.lykn`.
`docs/guides/00-lykn-surface-forms.md` Modules and JS Interop show the actual
default import/export and `js:bind`; guide15 ID-04d establishes package-root
staging. `docs/host-contract.md` v2 permits reads and ordinary calls, while
protected writes remain compiler errors. JS anti-pattern ID-07 and source
06 ID-19 require explicit native receiver binding for JS interop. Source
02 ID-09 supports passive import; private façade construction has no external
effects. Source10 ID-08 supports `mod.lykn` as the root entrypoint.

Implementation sequence: wire the real member and map, implement its 19 lazy
native-bound getters, add behavioral Lykn tests, build/dist, copy the generated
package to a fresh outside consumer, compile its Lykn consumer with the real
CLI, run it under Deno, serve the same copied package via a browser import map
from a real Lykn-authored loopback server, coordinate root's browser receipt,
then run final `make check` and scoped source commit. Keep generated output
under ignored `target/` and never write another task's temporary substrate.

## Verification and durable evidence

The [ledger](ledger.md) maps every claim. Focused tests and the fresh consumer
must derive all 19 keys from the contract and exercise every method against
the real native console; no monkeypatching native members to manufacture
call receipts. Test extracted methods too. Capture native stdout/stderr for
formatting/severity/object inspection/assert/trace, counts and indentation.
Use direct native count then façade count with the same unique label: 1 then
2; reset via façade then direct count: 1. Cross native/façade timer start,
log and end. Exercise omitted labels and inspect the real host's missing-label
behavior. A real coercion object whose `toString` throws a sentinel may prove
exact error propagation where the actual native method coerces labels; compare
against the direct native call without replacing console methods.

Verify passive dynamic import and property reads by real process output and
before/after host descriptor inspection. Static generated-code inspection
supports unchanged argument identity and absence of host writes; native object
inspection adds runtime evidence. Report each method's actual return value,
and any host-specific limits of object identity/caller attribution observation.
Do not claim assertions the host does not expose.

Fresh consumer: create an owned `/private/tmp/lykn-p09-consl-*` root with
`target/consumer/package/` copied only from actual dist, a manifest import map
mapping `@lykn/consl` to copied `mod.js`, and Lykn consumers importing that
specifier. Retain manifest listings, staged/copied/served SHA-256, compiler
and source identities, actual command exits, output and `deno info --json`
graphs. A zero-import graph excludes consl; a consl-only graph includes the
copied package and excludes lang/htmx/SSE/runtime dependencies. Browser needs
ESM only for this slice, import map resolving the same package by name,
visible DOM pass/fail text, all 19 actual method calls, and real native output.
Use a noncolliding loopback port such as 8128. Root observes via in-app CUA;
CC provides exact URLs, server command/session, files and hashes first.

`make check` is mandatory on the final implementation candidate, including its
full Rust, JS/Lykn, lint and docs tests. Do not append `make test-docs` again.
Focused checks can precede it. Failed or blocked prerequisites remain open.
Independent reviewer inspects the actual diff/intake and replays focused,
staged fresh-consumer and full required gates against the committed candidate;
root's actual browser observation remains separately attributed.

Durable evidence home: this slice's `artifacts/`. It serves reproduction,
reading intake, runtime/browser identity and discrepancy review. CC may write
one `artifacts/reproduction.md` plus necessary actual logs/fixture Lykn source
there; generated evidence stays in ignored target paths until selectively
retained by CDC. CC does not edit plans, ledgers, prompts or close records.
The reviewer returns its independent evidence in its tool response; CDC
preserves it without rewriting its verdict.

## Author readiness

CDC loaded the framework/project-management/prompt-authoring, testing,
work-verification, JS/Deno and source Lykn guidance and inspected the actual
baseline and staging/test routes named above. Source grounding, design,
applicable guideline exceptions, file-level route, falsifiable real-host
oracles and packet coherence are ready. The bounded manifest in the prompt
leaves implementation headroom. Runtime/version-sensitive assertions remain
checks with explicit outcomes, not assumed success. No design gap is delegated
to CC; compiler/package gaps stop affected work and return to CDC.

## Assignment history

| Date | Assignment | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-14 | `cc-prompt.md` | none | Operator authorized first standard package increment | superseded by iteration01 after draft implementation |
| 2026-12-14 | `cc-prompt-iteration01.md` | `cc-prompt.md` | Root's real dist inspection found a nonexistent source-extension export target; repair manifest and prove generated-export-based resolution | accepted; slice closed |

Current assignment: `cc-prompt-iteration01.md`. Initial prompt is preserved.
This is the first refinement pass; the five-iteration budget is unchanged.

Current candidate is `fa6441ea9fb2ed74549586e1f4fd9b0825837b33`, tree
`0d202b2bdd288302671e194cd6f4fd94239b7cfa`, with clean source status.
Its predecessor `022c541de12ab360e40da89e7dbf5c03374a21dc` had literal
backslash-n between co-author values. Root authorized CC's metadata-only
amend using an actual multiline message file; old/new trees are identical,
and CDC independently parsed the required two physical trailers afterward.
Code/gate observations on that unchanged tree retain their original SHA
attribution. CC's final `make check` exited 0. The distinct reviewer ACCEPTED
all six rows, including its own escalated full-gate exit0, fresh Deno/error/
passive checks and exact served-byte reconciliation. See
[verification](cdc-verification.md), [close](closing-report.md) and
[retrospective](cdc-retrospective.md). Only the owned loopback server was stopped
after its byte checks. Later slices remain pending; this endpoint is reached.

Live `release/0.6.x` advanced during execution (observed
`7c61da5c94f96a2a4323e43602ffdaa422357e1f`, 13 commits beyond the assigned
baseline). This candidate stays pinned to the approved `78ffea1d` input.
Future integration requires explicit authority plus drift review/replay;
this slice does not rebase or claim validation against the newer release.

## Version history

- 2026-12-14 v1.3. Close all six rows after independent ACCEPT at fa6441ea,
  complete native/browser/byte/full-gate replay and owned-server cleanup.
- 2026-12-14 v1.2. Record the stable candidate, identical-tree trailer
  correction and concurrent release drift before independent review.
- 2026-12-14 v1.1. Root's first staged-manifest check found an unchanged
  `.lykn` export with only `.js` runtime bytes. Correct the local source
  manifest declaration and require consumer maps derived from generated
  exports; preserve initial failed staging as evidence. No scope change.

Five refinement iterations maximum. This assignment ends with independently
reviewed candidate and scoped close/retrospective, with later slices pending.
