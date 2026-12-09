---
project: project08-cli-plugins
status: research-and-design
version: "0.5"
planned-release: null
depends-on: []
blocks: []
related:
  - project02-language-toolchain-alignment
  - project03-language-evolution
  - project07-core-library-research
  - bitwig/project01-foundations
---

# Project 08 — CLI plugins

Enable independently authored developer tools to provide `lykn <command>`
entrypoints without modifying Lykn's core command list or conflicting with
core commands. Bitwig controller tooling is the first motivating consumer;
the extension contract should serve unrelated domains too.

## Authorization and current status

Duncan requested research into CLI extensibility on 2026-12-08, naming rebar3
as an inspiration. He then explicitly approved `project08-cli-plugins/` and
the initial `artifacts/research/` home, and requested the project entrypoint
and ledger. He directed that we work through the design before opening arcs
or slices. This is the project entrypoint during that preparatory stage,
not an approved implementation roadmap.

Planning lives on branch `planning` in `.worktrees/planning`. See the local
[project instructions](AGENTS.md) for the confirmed artifact-home override.
[Initial research](artifacts/research/initial-assessment.md) is saved, including
the existing CLI assessment, external models, candidate architecture, runtime
observations and unresolved decisions. Evidence is doer-attested.

Release and implementation source branch are unassigned. No arcs, slices,
implementation assignments or independent acceptance records are open.

Duncan subsequently endorsed the outlined core principles and developer
experience, including independent tooling integrated through a public contract.
The [Rust mechanisms assessment](artifacts/research/rust-mechanisms.md) answers
his follow-up about host-language facilities. That endorsement establishes
design direction; concrete discovery, execution and compatibility choices remain
under discussion.

At Duncan's request, the [workflow thought experiments](artifacts/research/workflow-thought-experiments.md)
trace an independent tool author and consumer through dependency declaration,
published compilation, invocation, local development and adversarial cases.
They distinguish proposed behavior from source-attested primitives and record
packaging, graph ownership and preparation gaps. These are thought experiments,
not runtime witnesses or accepted implementation contracts.

Duncan also requested canonical plugin/reference precedents and identified the
need for a Lykn counterpart. The [canonical examples assessment](artifacts/research/canonical-examples.md)
recommends a small public-contract reference plugin with a separate consumer,
authoring walkthrough and CI witnesses. P08-12 tracks that proposed delivery;
the example's behavior, source home and exact coverage await design.

Duncan endorsed the generic-reference plus Bitwig approach, then proposed
`lykn plugin create test-plugin` and an integration test that runs the generated
child as `lykn test-plugin test-command`. The [recursive scaffold discussion](artifacts/research/canonical-examples.md#duncans-follow-up--a-scaffold-that-creates-a-runnable-plugin)
records this desired experience and its bounded generation/consumption witness.
P08-13 tracks it. The scaffolder could itself fill the generic reference role;
`project-report` remains an unselected example. Core namespace ownership,
bootstrap/bundling and activation syntax remain design questions.

## Requirements and provisional project outcomes

The two operator requirements are:

1. User/developer-provided tools can integrate as arbitrary Lykn CLI commands.
   Adding such a tool must not require a core change for each provider.
2. Plugin commands must not conflict with core Lykn commands.

The design must turn these requirements into an implementable public contract
for command ownership, invocation and useful integration. Candidate outcomes
include predictable registration/help, independently authored Lykn tooling,
optional executable providers, command groups as well as flat names, local
development and reproducible sharing. Exact support, sequencing and acceptance
checks remain to be agreed; these candidates are not silently approved by
appearing in the research or ledger.

The eventual project definition of done will include a demonstrated third-party
command, core conflict protection, documented public authoring/invocation,
integration evidence and Duncan's acceptance. Final composition requirements
will be amended explicitly after design, preserving the two requirements above.

## Design agenda

| Decision | Concrete question | Current state |
|---|---|---|
| Discovery and activation | Explicit project/user manifests, Cargo-style executable lookup, or both? How does each provider opt in? | Research recommends explicit metadata; undecided |
| Provider contract | Lykn source, executable process, in-process callbacks, or an extensible combination? Which context and compatibility promises are public? | Research recommends child processes with first-class Lykn authoring; undecided |
| Naming and dispatch | Flat commands, optional groups, aliases, duplicate ownership and core-name upgrades; treatment of `help`, `--` and invalid core arguments | Core non-conflict required; detailed behavior undecided |
| Host services | Which build/project services must providers use, and through which stable public interface? | Prefer public CLI orchestration until a concrete API need is established |
| Project/provider boundaries | Which root/config/import map/lockfile owns compilation and execution? How are local edits and permissions handled? | Undecided; current `run` primitives are evidence, not a ready plugin runner |
| Distribution | Local development, installed/global tools, version pins, offline behavior and compatibility negotiation | Undecided; no registry or installer assumed |
| Delivery scope | First useful increment, intended source/release home, cross-platform witnesses and documentation | Unassigned; decide before decomposition |
| Scaffold and bootstrap | How does `lykn plugin create` obtain/invoke its generator, and how does the generated plugin enter a separate consumer through the public mechanism? | Desired experience recorded; core ownership, distribution and activation details undecided |

Use illustrative `lykn bitwig build` / `lykn bitwig deploy` commands and an
unrelated command to walk through these decisions. The names do not assert
existing commands, a settled manifest format or accepted Bitwig host behavior.

## Arc roadmap

Intentionally not decomposed. Duncan requested design before arcs or slices.
Once project definition and design are agreed, record the roadmap and update
the [project ledger](ledger.md) before opening implementation work. Do not
invent investigation arcs or synthetic handoffs for this initial preparation.

## Relationships and source context

- Bitwig's separate `project01-foundations` is the motivating consumer, with
  a proposed later development loop. Its host, bundle and deployment decisions
  remain owned by that repository. This project is not declared a blocker for
  early Bitwig experiments; explicit `lykn run` tooling can precede integration.
- Projects 02/03 own adjacent toolchain and language work. Project 07 contains
  related authoring and core-library research. No whole-project dependency on
  their completion has been established here.
- Source evidence is from `release/0.6.x` at
  `82f1b65b92529979afd6c624183912ca31453927`, worktree `.worktrees/0.6.x`.
  The assessment identifies the separate 0.7.x/0.8.x and Bitwig revisions.
  Do not infer branch parity, integration authority or an implemented future
  standard library from these relationships.

## Workflow, evidence and next action

This chat acts as CDC for research framing and design with Duncan. No CC or
CRC is assigned. The framework's default for future implementation is the
Two-Contributor Workflow, subject to the eventual plan and assignment. Neither
Autonomous nor Expedited Mode is selected. Self-checks cannot independently
accept their author's implementation or close project composition criteria.

The initial investigation is bounded to the CLI/planning inspection, named
Rebar3/Cargo comparison, relevant Deno/Clap contracts and a design assessment.
It has reached its reporting point. This setup preserves that work; it does
not renew or expand the investigation into a prototype, ecosystem census or
Bitwig host trial. Additional investigations need an agreed question, consumer,
scope/resource bound and stopping condition.

Duncan's subsequent questions authorized two bounded design follow-ups: the
available Rust mechanisms, and author/consumer workflow thought experiments.
Both stop at a source/documentation-backed assessment and recommendations;
they commission no prototype, publication, full packaging audit or host trial.
No additional time/cost budget was supplied or inferred. Findings requiring
implementation or broader investigation return to the design discussion.

The subsequent canonical-example question authorized a bounded comparison of
official examples/templates and a Lykn reference-delivery recommendation. It
does not commission implementation of those examples or a wider ecosystem audit.

The recursive-scaffolding follow-up selects a desired creation/testing experience
for design and tracking, without authorizing source implementation or decomposition.

Next action: Duncan and CDC discuss the extension contract, settle consequential
choices, then define delivery and decompose it. Keep accepted decisions distinct
from recommendations in the research. Final implementation, independent review,
composition and human acceptance remain future work.

## Version history

- **v0.1 — 2026-12-08:** Opened the operator-approved project home, preserved
  initial research, established the entrypoint and open ledger, and recorded
  design-before-decomposition. No architecture, release or implementation
  authority is inferred from the setup approval.
- **v0.2 — 2026-12-08:** Recorded Duncan's endorsement of the core principles
  and developer experience, and added the requested Rust-mechanism assessment.
  Kept mechanism selection, release assignment and decomposition open.
- **v0.3 — 2026-12-08:** Added Duncan's requested author/consumer workflow
  analysis, including compilation ownership, explicit activation, executable
  graph/lock preparation, local overrides and counterexamples. Recorded
  cross-project staging candidate D-2612-TPKG without authorizing a repair.
- **v0.4 — 2026-12-08:** Added official reference/scaffolding precedents and
  proposed canonical plugin/consumer delivery, tracked as P08-12. Detailed
  behavior and implementation scope remain for design; no arcs opened.
- **v0.5 — 2026-12-08:** Recorded Duncan's `lykn plugin create` direction,
  generated-child invocation test and generic-reference plus Bitwig endorsement.
  Added P08-13, preserved bootstrap/namespace/activation decisions, and kept
  the witness explicitly bounded to generation plus normal consumption.
