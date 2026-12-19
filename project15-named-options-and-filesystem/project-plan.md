---
project: project15-named-options-and-filesystem
status: closed
version: "1.4"
planned-release: unassigned
depends-on: []
blocks: []
related: [project07-core-library-research, project03-language-evolution, project13-pluggable-runtimes, project14-lykn-runtime]
---

# Named options and optional filesystem library

Duncan authorized this dedicated project on 2026-12-19 in a fork of
the JSON/YAML research conversation. The desired outcome is an opt-in
Lykn filesystem interface whose named literal options select the
appropriate direct host operation at compile time. Prove it through
actual authoring, package and emitted deployment evidence. Hand off the
accepted interface and examples to Project07 and its JSON-library authoring
conversation ("Investigate Deno JSON YAML support").

## Agreed direction and design questions

```lykn
(bind raw (fs:read-file :mode :sync :path source-path))
(bind raw (fs:read-file :mode :async :path source-path))
```

The explicit async mode denotes the awaited expression at the current
lexical call site. It does not infer a mode from the surrounding syntax
or silently convert the caller to an async function. The sync mode
denotes its blocking counterpart. Both text expressions deliver text.
The temporary proof mapped text/bytes and sync/awaited modes to four
direct Deno operations and evaluated a path expression once. During
design, treat text and awaited async as proposed defaults and record
the exact contract before the package is authored. Existing direct
Deno interop retains its meaning and access to first-class promises.

Generalize the named-option parser, schema/default validation and
compile-time selection so the mechanism can be reused by more than
one operation. Opt-in macro calls are the first solution; broader
direct first-class named arguments, dynamic/dependent return types,
automatic await or implicit effect inference require a subsequent
language-design decision. Preserve exact lexical identity, argument
evaluation order and single evaluation; do not infer a universal
keyword-pair interpretation for existing calls. Current typed object
destructuring remains supported. Prefer Lykn-authored compile-time
helpers, use the existing macro facilities, and prove actual
composition across modules before committing to a helper package
layout. If a new language feature is necessary, size and design it
from the reproduced gap. The package lives under lang/lib/fs in the
language repository, follows the existing opt-in JSR package convention
and introduces no mandatory runtime, Node/npm dependency or publication.

## Roadmap

| Arc | Useful result | Dependency and gates |
| --- | --- | --- |
| [Arc01 macro import parity](arc01-macro-import-parity/arc-plan.md) | Portable explicit exported macros, qualified aliases and preserved module/cache behavior | Exact observed native/public divergence; existing consumers and source delivery gates |
| [Arc02 await-context validation](arc02-await-context-validation/arc-plan.md) | Both source compilers reject await in a synchronous region and admit correct async functions and module top-level use, including macro expansions | Actual source/kernel boundaries, lexical function/async contexts and prior completion behavior; no inferred async |
| [Arc03 named options and filesystem proof](arc03-named-options-fs/arc-plan.md) | Reusable validated compile-time mechanism; real opt-in @lykn/fs read and write operations, exact emitted effects, actual installed/staged consumer and no-library baseline | Arc01/02 delivery; frozen named-option schemas, provisional defaults, existing packaging and build gates |
| [Arc04 research handoff and closure](arc04-handoff-and-composition/arc-plan.md) | Current-source API and guide impact, human-readable examples, independent composition and handoff to Project07 | All previous gates, precise supported source/release status, remaining policy and human-review obligations |

The first concrete slice is Arc01 S01. Open later slices from actual
accepted evidence; keep their preserved obligations visible.

S01 independently closes the explicit export/alias checkpoint at
source `26d98639`. [S02 surface macro instance identity](arc01-macro-import-parity/slice02-surface-macro-instance-identity/slice-plan.md)
owns an isolated existing same-name module collision. Arc02 preflight
reproduces the nine await cases on the previous release; the Book
census records exact likely affected lessons. All project rows remain
open until their own composition gates.

Arc01 closes independently on source `ee3ee6e4` with FS-01 done.
Both compiler paths support the portable explicit export/alias and
module-instance registration contract at the accepted pin; existing
legacy/cache/browser differences are explicit. Arc02 opens native
lexical await validation with the prior nine-case evidence. FS-02–06
remain open, including reusable companion bundling, library/package
proof, source examples/guides, Book work and JSON handoff.

## Autonomous scope and ownership

Duncan selected Autonomous Mode with Luna 6 High CC and independent
Sol 6.1 High CDC across this project through the handoff. The root
coordinator owns integration judgment, planning and Git sequencing.
Use the collaboration-framework 3.2.0. Source work is on
`codex/named-options-fs`, .worktrees/named-options-fs, initially
`44630d6c93f9e0a162894435f075a72b386a495e` from release/0.6.x.
Canonical planning is .worktrees/planning. Re-fetch before each
commit/integration; all branch integration is rebase or fast-forward
only. Existing unrelated planning edits and other projects' work
remain outside this ownership. Independently validate each
substantive checkpoint. Source publication/release propagation
follows the operator's standing linear-history/synchronization
workflow and any separate release authority required. No JSR publishing
or Book deployment is authorized by this plan.

Lykn for all research logic and authored package examples; existing
Rust and canonical JS are compiler implementation languages.
No Python, new Node/npm dependencies, manual generated-output fixes,
or unreviewed library APIs. Current compiler dependencies are pinned
inputs. Retain every genuinely failed attempt and exact runnable
evidence; characterize any inability to reproduce. Guide and Book
accuracy and human code shape are project inputs. Project07 keeps its
remaining JSON/YAML research and library plans, Project03 its other
compiler/ADT/tree-shaking work, and projects13/14 their larger runtime
research. The handoff describes the actual accepted fs API; do not
advance another chat's source work here.

2026-12-19 scope amendment from Duncan. Provide working, idiomatic
new or updated `examples/surface` programs covering the portable macro
import syntax, named-option defaults, checked diagnostics, actual
async/sync filesystem workflows and read/edit/write composition as
applicable. Validate them through the real user-facing entry points.
Update the affected `docs/guides` and repository Lykn skill where
existing syntax, assertions, usage or best practices change. Read the
Lykn Book thoroughly across its relevant macro, module, function,
async, filesystem, JSON, errors, project/build and interop lessons,
record exact chapter/fence dispositions, and make warranted additions
and corrections in a dedicated Book task checkout on the current
published Book baseline. Validate all affected examples and rendered
HTML/EPUB according to the Book's own gates. The package authoring and
Book docs remain coordinated with their verified compiler pins; Book
publication and deployment are separate integration actions.

## Completion

All project ledger rows receive independent evidence and a composed
candidate, with explicit release/publishing disposition and an actual
handoff document addressed to the JSON authoring context. Record any
remaining operator design/code-shape choice. The first usable file
workflow must not wait unnecessarily on unrelated compiler projects.

## Version history

- 2026-12-19 v1.0 — Opened from the approved forked-chat direction and
  the four-way macro prototype, with compiler prerequisite work before
  package proof and a separately scoped JSON handoff.
- 2026-12-19 v1.1 — Explicitly include runnable surface examples,
  updated Lykn authoring guidance and a thorough Book audit with
  warranted edits and actual independent render/execution proof.
- 2026-12-19 v1.2 — Arc01 S01 independently accepts the portable
  explicit macro-import checkpoint and opens S02 for distinct surface
  registration identity. Retain original broader project gates.
- 2026-12-19 v1.3 — Arc01 S02 and composition are independently
  accepted, closing FS-01 and opening native await validation in Arc02.
- 2026-12-19 v1.4 — All four arcs independently complete. Source
  746202ca and Book 33abd069 task branches published. Final
  [Project07 handoff](arc04-handoff-and-composition/slice04-composition-handoff/project07-handoff.md)
  and [project closing report](closing-report.md) record actual
  complete scope, verified literal controls, separate release/
  registry/Book publication and remaining Project07 ownership.
