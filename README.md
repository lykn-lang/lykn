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
- [project16-zip](project16-zip/project-plan.md) — read a single archive member, write reproducible archives and keep extraction explicit.
- [project17-xml](project17-xml/project-plan.md) — query, edit and stream namespace-aware XML while preserving musical labels.
- [project18-wav](project18-wav/project-plan.md) — inspect, split and analyse PCM and floating-point audio by frame.
- [project19-dawproject](project19-dawproject/project-plan.md) — map Harmony clips to a bounce and create a separate arrangement with relative media links.
- [project20-midi](project20-midi/project-plan.md) — preserve controller and note events across file interchange and derive pedal-aware durations.
- [project21-functional-composition](project21-functional-composition/project-plan.md) — reusable typed functions, partial application, fallible composition and a bounded transducer decision. [Baseline](project21-functional-composition/artifacts/inventory.md).

- [Planning status dashboards](status/status.html)
- [Cross-project backlog](backlog/README.md)
- [Library projects 16–20](#library-projects-1620) and [standard library wishlist](backlog/stdlib-wishlist.md)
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

## Library projects 16–20

The [wishlist](backlog/stdlib-wishlist.md) gives the original examples and
first tests. The five plans apply the following delivery and review rules
individually. Each project has its own ledger. All five are **planned**.
No arc is active. Package names, inclusion in the standard library, ownership,
licence, third-party dependencies and releases remain open. Duncan's request covers
planning only. It does not start investigations, implementation or publication.

For Harmony Slices, start with the ZIP and XML readers in parallel. The
DAWproject reader can then replace the external tools. WAV can proceed
independently and supply the audio for the companion arrangement. MIDI has
its own migration test. This is one workflow's suggested order. Revisit
authoring conventions as [Project07](project07-core-library-research/project-plan.md)
reports back. Its JSON and YAML work remains separate.

### Delivery and review

- Follow [AGENTS.md](AGENTS.md) and Project07's opt-in package direction.
  Each proposed `lang/lib/` home is relative to the Lykn workspace. Confirm
  the source branch, commit and package layout when opening an arc. Record
  licence and dependency decisions before adopting external code. Use
  surface Lykn for libraries, examples, fixture generators and research
  tooling. No Node/npm bridge or required external
  format utilities. Keep generated output under ignored `target/` paths.
  Use redistributable synthetic fixtures. Keep private sessions, recordings
  and plug-in state out of Git.
- Design against a pinned format reference and explicit support table.
  Record the chosen API and limits with the owning arc. Exercise typed
  boundaries, error locations, resource exhaustion and permission failures
  where applicable. Record compiler gaps in the [backlog](backlog/README.md)
  and coordinate ADT and module findings with
  [Project03](project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md).
  No assumption of a new ADT, runtime or compiler feature.
- With each increment, run the public example and tests through the Lykn
  CLI. Exercise both compiler paths where supported. Check actual local
  staging with `lykn dist` and a clean consumer, selective application imports,
  preserved effects, intact public exports and zero library payload without
  imports. Run the contributor `make check` gate on the candidate. Record
  versions, failures, unrun cases and exact coverage of interoperability
  claims. Local JSR staging and registry publication are separate outcomes.
- Update relevant guides and runnable examples with the feature. Check
  Lykn skill and separate Book impact, validate warranted changes in their
  owning homes and record Duncan's source and API review. Track integration,
  release and publication decisions separately.
- Default two-contributor workflow. The planning context acts as CDC.
  Assign a separate CC for implementation when authorised. CDC independently
  reproduces slice evidence in `cdc-verification.md`. Open arc and slice plans
  with their ledgers when next up. Retain evidence in the owning slice's
  `artifacts/`. Escalate scope and architecture changes to Duncan. Project
  close requires an independent rerun of the composed workflow, a row walk
  in `closing-report.md`, disposition of findings and Duncan's acceptance.

The source reference for these proposals is `.worktrees/0.6.x` on
`release/0.6.x` at [36da0b14](https://github.com/lykn-lang/lykn/tree/36da0b1496e1ffd2024b519e9530421993cda201).
See the [language guidance](https://github.com/lykn-lang/lykn/blob/36da0b1496e1ffd2024b519e9530421993cda201/skills/lykn/SKILL.md)
and [filesystem guide](https://github.com/lykn-lang/lykn/blob/36da0b1496e1ffd2024b519e9530421993cda201/docs/guides/19-filesystem-macros.md).
Project15's file macros cover whole-file operations. ZIP and WAV need a
bounded range reader. Start with a caller-supplied length and read-at
operation, test short reads and cancellation, and compare the two consumers
before proposing a shared package or an extension to `@lykn/fs`.
