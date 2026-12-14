# Lykn planning

Planning authority lives on branch `planning` in `.worktrees/planning`. Source docs are for users and developers.

- [project01-mvp](project01-mvp/project-plan.md)
- [project02-language-toolchain-alignment](project02-language-toolchain-alignment/project-plan.md)
- [project03-language-evolution](project03-language-evolution/project-plan.md)
- [project04-c-lang](project04-c-lang/project-plan.md)
- [project05-hardware](project05-hardware/project-plan.md)
- [project06-planning-reorg](project06-planning-reorg/project-plan.md)
- [project07-core-library-research](project07-core-library-research/project-plan.md): JSON, YAML, Deno, and Lykn authoring research; Expedited Mode.
- [project08-cli-plugins](project08-cli-plugins/project-plan.md): [Arc07 CLOSED9/9, children16/16](project08-cli-plugins/arc07-command-catalogue/closing-report.md), delivered af817. [Arc08 authorized/open](project08-cli-plugins/arc08-developer-command-plugins/arc-plan.md): native lint → new → test; first lint packet root-review PASS, issued on commit handoff after GitHub refresh/rebase to d5/6ee; execution awaits explicit root GO. Project11done22open33; humanUAT/Arcs09–12/book stay held, Arc04 open. No new acceptance from planning.
- [project08-maintenance](project08-maintenance/project-plan.md): ongoing small/cross-project maintenance; finite issue slices, dependency lifecycle/source-map arcs and [Arc03 CLI-cleanup intake](project08-maintenance/arc03-cli-cleanup/arc-plan.md). [Issue ownership map](project08-maintenance/project-plan.md#issue-ownership-and-roadmap); CLI conversion delivery belongs to the CLI plugins project.
- [project09-htmx-port](project09-htmx-port/project-plan.md) — Full Lykn port of htmx core and the SSE extension.
- [project11-adt-research](project11-adt-research/project-plan.md) — ADT capability audit, deferred-work inventory and optional library research.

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
