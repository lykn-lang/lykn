# Lykn planning

Planning authority lives on branch `planning` in `.worktrees/planning`. Source docs are for users and developers.

- [project01-mvp](project01-mvp/project-plan.md)
- [project02-language-toolchain-alignment](project02-language-toolchain-alignment/project-plan.md)
- [project03-language-evolution](project03-language-evolution/project-plan.md)
- [project04-c-lang](project04-c-lang/project-plan.md)
- [project05-hardware](project05-hardware/project-plan.md)
- [project06-planning-reorg](project06-planning-reorg/project-plan.md)
- [project07-core-library-research](project07-core-library-research/project-plan.md): JSON, YAML, Deno, and Lykn authoring research; Expedited Mode.
- [project08-cli-plugins](project08-cli-plugins/project-plan.md): [Arc08 CLOSED9/9](project08-cli-plugins/arc08-developer-command-plugins/closing-report.md), children24/24; native lint/New/Test deliveredc659, fresh finalPASS/Ubuntu6of6/canonical own-bin workflow0. Project12done21open33; P08-18/remaining conversions/book/humanUAT stay open/held, Arc04 open. Stop08.
- [project08-maintenance](project08-maintenance/project-plan.md): ongoing small/cross-project maintenance; finite issue slices, dependency lifecycle/source-map arcs and [Arc03 CLI-cleanup intake](project08-maintenance/arc03-cli-cleanup/arc-plan.md). [Issue ownership map](project08-maintenance/project-plan.md#issue-ownership-and-roadmap); CLI conversion delivery belongs to the CLI plugins project.
- [project09-htmx-port](project09-htmx-port/project-plan.md) — htmx 4.0.2 core and SSE for Lykn users and downstream applications, with hx-live following in Arc10.
- [project10-surface-examples](project10-surface-examples/project-plan.md) — LFE-inspired surface examples and the reference corpus for formatter issue #10.
- [project11-adt-research](project11-adt-research/project-plan.md) — ADTs, the [parametric type contract](project11-adt-research/arc03-parametric-type-contract/arc-plan.md), optional Option/Result APIs and [future `:where` constraints](project11-adt-research/artifacts/where-constraints.md).
- [project12-language-workflow-hardening](project12-language-workflow-hardening/project-plan.md) — full-stack language/toolchain feedback and a bounded related audit: four arcs, twelve planned delivery slices, with a Lykn Book update for every change. Implementation unopened; Mycelium retains app/renderer/Chapter39 ownership.
- [project13-pluggable-runtimes](project13-pluggable-runtimes/project-plan.md) — design proposal for configuration/CLI runtime selection, Deno and Node backends, and an opt-in portable host API. Implementation unopened; release unassigned.
- [project14-lykn-runtime](project14-lykn-runtime/project-plan.md) — [Arc01 research plan](project14-lykn-runtime/arc01-runtime-research/arc-plan.md) and [reading guide](project14-lykn-runtime/arc01-runtime-research/artifacts/reading-guide.md) for comparing external hosts, a Deno fork and Rust embedding options. Research only.
- [project15-named-options-and-filesystem](project15-named-options-and-filesystem/project-plan.md) — portable macro imports, lexical await validation, generalized named options and opt-in `@lykn/fs` proof, with Project07 handoff.

- [Planning status dashboards](status/status.html)
- [Cross-project backlog](backlog/README.md)
- [Migration provenance](project06-planning-reorg/arc01-history-and-import/slice01-migration/artifacts/migration-manifest.json)

Projects use planned-release YAML metadata; numeric IDs do not define release scope or dependency order. Historical source-root snippets are read against the source commit in the migration manifest. Current source work runs in its release worktree. Original implementation commits remain ancestors of selective imports solely to preserve file history; never merge planning into source.

## Release integration cadence

At each independently accepted source slice, check whether the target release
branch contains the accepted changes. When integration is authorized, fetch the
target, integrate the accepted checkpoint, and validate the resulting release
checkout before opening the next implementation slice. If integration is
pending, record the accepted commit and the reason in the owning plan. Record
the local and remote release tips separately so local integration and
publication stay visible.

The [2026-12-13 compiler integration](project03-language-evolution/arc05-binding-semantics-and-hygienic-emission/artifacts/release-integration-2d0470ea.md)
records the current local catch-up through Arc05 S11.
