---
project: project08-maintenance
slice: slice01-dependency-add-reconciliation
status: planned
planned-release: null
depends-on: []
---

# Dependency-add issue reconciliation

Owner of [GitHub #5](https://github.com/lykn-lang/lykn/issues/5). This is planned,
not assigned. Apply the [programme delivery contract](../project-plan.md).

## Useful result and inputs

Resolve the gap between the old feature request and the already-accepted
command without reimplementing it. The existing
[P02 Arc06/S03 plan](../../project02-language-toolchain-alignment/arc06-cross-project-dep-ergonomics/slice03-lykn-add/slice-plan.md)
and [arc acceptance ledger](../../project02-language-toolchain-alignment/arc06-cross-project-dep-ergonomics/ledger.md)
are direct delivery evidence, including host-reproduced add/resolve behavior.
DD-63 exact pins supersede the ticket's speculative caret-default example;
they do not automatically promise unprefixed `@std/path`, range syntax or dry-run.

## Scope and verification

At a fresh explicitly authorized source pin, compare CLI help, implementation,
current guides and the issue checklist. Exercise real JSR/npm additions in owned
scratch projects: latest/given exact pin, import pairs, preserved unrelated
configuration and ordering, idempotent update, macro/runtime behavior and cache
validation. A malformed/unknown package must fail without corrupting project.json;
network unavailability is an unrun check, not a passing negative test.

Account explicitly for every proposal: unprefixed shorthand, supplied ranges,
cache defaults, output, dry-run and lock integration. Preserve accepted syntax
or request an explicit change; do not infer that all illustrative spellings were
approved. New feature requests get their own retained disposition rather than
expanding this reconciliation into a replacement dependency manager.

Out: project-wide locks (#7), a cache command (#6), version-DSL/update work,
publication and automatic issue closure. The existing
[resolve-error discovery D-2607-9PLC](../../backlog/discoveries.md)
is a separate residual, not erased by acknowledging that add exists.

## Re-entry and exit

CDC prepares a source-ready evidence assignment when this ticket is selected.
No independent investigation or CC prompt is issued here. Artifacts, if needed,
go in this slice's `artifacts/`; link existing evidence rather than duplicate it.
Exit requires all [AD rows](ledger.md), an independent review of applicable
current behavior and the scope disposition, affected documentation, and an
Operator-authorized GitHub resolution recommendation. No new implementation is
required if the accepted contract already satisfies the agreed request.

## Version history

- 2026-12-13 v1.0: Took primary #5 reconciliation ownership; preserved P02 acceptance.
