---
project: project08-maintenance
arc: arc02-source-map-debugging
status: planned
planned-release: post-0.6.0
depends-on: []
related: [project01-mvp, project02-language-toolchain-alignment, project03-language-evolution]
---

# Source-map debugging

## Capability and provenance

Primary owner of [#4](https://github.com/lykn-lang/lykn/issues/4): compiled JS
can be debugged at truthful original Lykn locations through supported compiler
and build paths. This is a finite multi-slice capability in the ongoing
[maintenance programme](../project-plan.md), not a one-context infrastructure
patch. Post-0.6.0 intent is retained; no specific later release/date is promised.

[DD-20](../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0025-dd-20-rust-surface-compiler-architecture.md)
left maps undesigned. [DD-49](../../project01-mvp/arc12-identifier-mapping/artifacts/design/06-final/0049-identifier-mapping-lykn-js.md)
connects future mapping to diagnostic name bridging. These are direct intent
and compatibility inputs, not delivery acceptance. Existing source spans and
bundler source-map forwarding do not prove original-source mapping.

## Roadmap: useful increments, detailed only at re-entry

| Candidate | Useful delivered increment | Inputs / dependencies |
| --- | --- | --- |
| S01 native single-file debugging | Compile one supported source file with valid map output and resolve actual thrown locations back to Lykn | Approved mapping/origin/artifact policy, source pin and a suitable existing map writer; design plus source/tests/docs in one usable increment |
| S02 public compiler parity | Public JS compilation and supported browser compile-to-ESM consumers expose equivalent truthful maps without breaking existing return/API defaults | S01's agreed origin/map contract; actual JS generator and public API compatibility review, not a new browser loader |
| S03 project and package debugging | Multi-file build/dist maps and any selected optimized/bundled outputs remain usable in a fresh consumer | Actual S01/S02 mappings and supported source/output import contract; bundling consumers only when an explicit product route exists |
| S04 compatibility and debugger composition | Named supported debugger/stack-trace consumers work, and DD-49 error bridging has an evidence-backed retained/changed disposition | Accepted affected routes and original-source/name coverage; no removal of bridging from unproved contexts |

These are roadmap candidates, not issued slice open sets. Split by actual source
and tool complexity at re-entry; preserve all requirements and accepted behavior.
The first increment must deliver working maps, not merely an inventory or an
unconsumed span table. Native/public order can change with an explicit plan update.

## Contract decisions before implementation

CDC and Operator must settle source-map v3 encoding and a proven writer/library,
per-file versus inline/external modes and defaults, sourceMappingURL/file naming,
sourceRoot/path privacy/sourcesContent, original names, generated helper spans,
and macro expansion origin policy (call site/definition/unsupported distinctions).
Preserve spans through expansion/classification/emission; do not invent precise
source locations where provenance was lost. Define multiline/Unicode column
units, unmapped generated regions and transformed source behavior.

Define compile stdout/file behavior, public API shape and compatibility, build/
dist packaging, fresh-consumer paths, and any chosen bundler map chaining. Keep
standalone versus project execution and browser compile versus eval/loader/CSP
policies distinct. New dependencies and any investigation need their own approval;
no research run or engine adoption is commissioned by writing this roadmap.

## Acceptance and boundaries

Require valid independently consumable v3 maps plus runtime stack traces and
breakpoint/location checks against exact source lines/columns. The finite fixture
matrix must cover multiple files, nested forms/functions, macro-generated code,
Unicode/multiline sources, generated helper regions, and supported optimized
output. Validate native/public agreement where supported and truthful documented
limits elsewhere. Copying built files to an independent consumer must preserve
mapping behavior without relying on the repository cwd or leaking private paths.

Source maps alone do not make bridged diagnostic names redundant: prove name
and source recovery in each affected error consumer before amending DD-49 Rule7.
Retain the bridge where maps are absent/disabled/unsupported. Full LSP, editor
plugins, REPL redesign, general debugger implementation and mandatory bundling
are out of scope. No effect/size/runtime semantics changes may be hidden in map
generation. Existing no-map compile behavior remains a compatibility control.

## Owner, re-entry and closure

CDC owns preparation when the Operator selects post-0.6.0 debugging work.
Refresh actual source/backend/CLI/bundler dependencies and agree the supported
matrix before issuing the first prompt. P03 AOT plans and maintenance source
imports supply contracts where consumed, not blanket all-project prerequisites.
Future evidence defaults to each actual slice's artifacts/. No prompt, new
worktree, source changes or experiment is issued now.

The [SM ledger](ledger.md) spans the whole issue. Child acceptance and independent
arc-level debugging/package composition are required before a closure
recommendation. Bubble API/guide/book/bridging changes to P01/P02/P03 owners with
dated amendments; do not rewrite historical error rules as if maps always existed.

## Version history

- 2026-12-13 v1.0: Converted #4's unowned future mention into a finite source-map
  arc with usable increments, explicit decisions, composition proof and re-entry.
