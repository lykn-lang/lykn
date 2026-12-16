---
project: project14-lykn-runtime
status: planned
version: "1.1"
planned-release: null
depends-on: []
blocks: []
related: [project13-pluggable-runtimes, project12-language-workflow-hardening, project08-cli-plugins, project07-core-library-research, project03-language-evolution]
---

# Project14 — A runtime for Lykn

**What would we want a Lykn runtime to do even if Deno were maintained indefinitely?**

Duncan wants to spend the coming year exploring that question together. A Rust
compiler that emits ECMAScript gives us an interesting choice of where to put
the boundary between compiler and host. We can ask how much of Deno Lykn uses,
what we would gain from owning that boundary, and what we would be willing to
maintain for years. Start with the [Arc01 research plan](arc01-runtime-research/arc-plan.md)
and its [reading guide](arc01-runtime-research/artifacts/reading-guide.md).

One possibility worth exploring is a small compile-time environment for
user macros and a richer environment for applications. They could reuse Rust
code while keeping different lifetimes, permissions and state. Arc01 will
[compare the alternatives](arc01-runtime-research/arc-plan.md#one-engine-two-environments)
and recommend a host for each job independently. Either could come first.

## Release ideas and division of work

| Horizon Duncan suggested | Question for planning | Owner |
| --- | --- | --- |
| 0.7.0 | Could applications choose Node or Deno while ordinary authoring stays in Lykn? Which promises would leave room for another host? | [Project13](../project13-pluggable-runtimes/project-plan.md) owns selection, adapters and the portable API proposal. |
| 0.8.0 | Would a first Lykn host earn its place alongside those two? What is the smallest useful program it could run, and what would still require external tooling? | Project14 owns this inquiry and a possible later host design. |

These are release ideas. Both release assignments remain open. Research can
start from the [Project13 proposal](../project13-pluggable-runtimes/artifacts/runtime-selection-and-portable-api.md)
at planning commit `3684c432` before either adapter exists. Return suggested
changes to its owner for discussion. Keep the ordinary ESM path useful even
if a future Lykn host offers additional facilities.

## Roadmap and completion

1. **Arc01, planned.** Read code, technical writing and papers together.
   Produce a map of Lykn's actual host requirements and a comparative decision
   record on the planning branch. The first useful result is a list of which
   workflows would still need Deno if Node could run applications tomorrow.
2. **Possible follow-up, unplanned.** If the decision turns on an unanswered
   empirical question, propose the smallest way to settle it. If the evidence
   already favours an option, discuss a design brief. Continuing with external
   hosts or revisiting the question after a stewardship change are valid outcomes.
   No follow-up work starts automatically.

The current project goal is met when Duncan has reviewed a defensible choice
or a specific reason to defer it, the consequences for Project13, and the
maintenance responsibilities that choice would entail. See the [project
ledger](ledger.md). A shipping runtime would require a revised plan.

## Scope and people

The 2026-12-16 request covers research planning and preparation for shared
reading. Duncan sets priorities and makes design decisions. Sophie curates
sources, traces claims and records disagreements. This is collaborative
planning under the usual CDC + CC convention. No execution contributor is
assigned. Future assigned work retains independent review in
`cdc-verification.md`. No independent acceptance is claimed here.

Keep this work in `.worktrees/planning/project14-lykn-runtime/` on `planning`.
Arc01 is read-only with respect to source. No fork, dependency changes, code,
builds, benchmarks, release assignment or publication are part of this plan.

## Version history

- 2026-12-16 v1.1 — Add Duncan's request to explore separate macro and
  application environments, including what they could share.

- 2026-12-16 v1.0 — Record the 2027 inquiry and Duncan's two release ideas.
