# Project 08 ledger

Plan: [CLI plugins](project-plan.md). Opened 2026-12-08.

This is the initial research/design and project-outcome ledger. All rows remain
`open`: available research is attested, not independently accepted. Design rows
record decisions we must make; they do not select the options in the assessment.
The two operator requirements are retained in P08-08 and P08-09. Amend the final
composition and arc coverage openly once design and decomposition are approved.
No child arcs exist and no implementation criterion has been discharged.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| P08-01 | The project has its confirmed planning home, entrypoint, research home and ledger, discoverable from the planning index. | Inspect `../README.md`, `AGENTS.md`, `project-plan.md`, this file and `artifacts/research/initial-assessment.md`; confirm planning branch and absence of arc/slice directories. | correctness-grade | Duncan's setup approval, 2026-12-08 | open | Attested: these files; local structural and diff checks reported by the author. | Setup prepared; no independent acceptance claimed. |
| P08-02 | Initial research identifies the actual CLI/config/package behavior, owning source revisions, scoped planning search and limits of runtime observations. | Review assessment's evidence baseline, current behavior and verification sections against the pinned source and recorded commands. | correctness-grade | Initial investigation request | open | Attested: [assessment](artifacts/research/initial-assessment.md). | Prior source build/help succeeded; two unknown-command probes exited 2. Not an extension prototype. |
| P08-03 | Rebar3/Cargo models and relevant Deno/Clap behavior are compared with traceable sources and recommendations distinguished from decisions. | Review assessment's comparison, contracts and pattern-vocabulary sections, plus the follow-up Rust-mechanism assessment, against their primary references. | correctness-grade | Initial request, pattern question and Rust-mechanism follow-up | open | Attested: [initial assessment](artifacts/research/initial-assessment.md), [Rust mechanisms](artifacts/research/rust-mechanisms.md). | Core principles/experience endorsed; mechanism selections and implementation acceptance remain open. |
| P08-04 | Discovery/activation, command ownership and help behavior are explicitly agreed, including project versus user scope and duplicate handling. | Inspect an operator-approved design and corresponding behavioral examples before implementation assignment. | serious | Research design agenda | open | | Candidate manifest/PATH options remain undecided. |
| P08-05 | Provider execution/context and public host-service contracts are agreed, including arguments, roots, I/O, exits/interrupts, compatibility and permissions. | Review accepted contract with concrete Lykn and third-party author walkthroughs and failure cases. | serious | Research design agenda | open | Attested design input: [workflow thought experiments](artifacts/research/workflow-thought-experiments.md). | Process/source adapters and invocation/context remain proposals; thought experiments are not runtime witnesses. |
| P08-06 | Local development, installation/sharing, pins/offline behavior and provider/config/build ownership have explicit scope and acceptance witnesses. | Review accepted lifecycle design and recorded deferrals with re-entry conditions. | correctness-grade | Research design agenda | open | Attested design input: [workflow thought experiments](artifacts/research/workflow-thought-experiments.md); discovery-register candidate D-2612-TPKG. | Published artifacts versus local source preparation are distinguished; staging/graph/override gaps remain open. |
| P08-07 | Intended source/release home, first usable delivery, integration ownership, verification and approved arc roadmap are recorded before arcs/slices open. | Inspect an explicitly amended project plan/design, roadmap and corresponding ledger coverage. | serious | Duncan's design-before-decomposition direction | open | | Release/source home unassigned; no arcs or slices opened. |
| P08-08 | Independently authored tools can add useful `lykn <command>` behavior without a provider-specific core change or rebuild. | After design: independently demonstrate separately authored providers through the accepted public mechanism and documented installation/development route. | serious | Duncan's arbitrary-command requirement | open | | Future capability; exact supported provider forms remain a design decision. |
| P08-09 | Plugin registration/invocation cannot conflict with core commands, including aliases, help, parser escape paths and core-name upgrades covered by the accepted design. | After implementation: independently reproduce collision and dispatch checks against the actual core parser, plus ordinary core success/error controls. | serious | Duncan's core non-conflict requirement | open | | Must not silently weaken to ordinary parse precedence alone. |
| P08-10 | Delivered increments compose into the approved extension capability, with public guidance, relevant platform/consumer witnesses and dispositioned findings. | After approved roadmap: independently demonstrate project-scale composition and reconcile every child/DoD obligation against delivered behavior. | serious | Framework project composition and provisional outcome | open | | Final witness set follows accepted design; Bitwig is the motivating consumer, not the whole plugin contract. |
| P08-11 | Duncan accepts the delivered extension capability and all remaining limitations are explicitly dispositioned. | Record Duncan's acceptance of the actual demonstrated delivery and final ledger row walk. | serious | Operator project acceptance | open | | Setup approval is not architecture or implementation acceptance. |
| P08-12 | The approved design's canonical plugin and separate consumer demonstrate public authoring, dependency activation and invocation, with maintained guidance and integration witnesses. | Once design scope is agreed: independently run the reference provider/consumer through the promised local/staged/distribution paths and reconcile the authoring guide with those artifacts. | correctness-grade | Duncan's canonical-example request; proposed delivery scope pending design | open | Attested design input: [canonical examples](artifacts/research/canonical-examples.md). | Proposed reference obligation; behavior, source home, distribution targets and fixture scope remain undecided. No example implemented. |
| P08-13 | The selected `lykn plugin create` workflow generates an ordinary plugin that builds/stages and runs as `lykn test-plugin test-command` through a separate consumer's public dependency/activation mechanism. | After design/implementation: independently execute the real generator in an empty temporary destination, build/test/stage its output, activate it normally in a separate consumer, invoke the child and assert distinctive output/context and exit status. | correctness-grade | Duncan's recursive scaffolding proposal, 2026-12-08 | open | Attested design input: [bounded scaffold witness](artifacts/research/canonical-examples.md#one-bounded-generation-and-consumption-witness). | One generation then consumption; no internal registration shortcut or public publication assumed. Bootstrap, namespace ownership, activation and template details remain open. |

## Version history

- **v0.1 — 2026-12-08:** Established eleven open rows for preparation,
  design decisions, the two operator requirements, composition and acceptance.
  Research evidence is attested; no closure or implementation readiness claimed.
- **v0.2 — 2026-12-08:** Linked the requested Rust-mechanism follow-up to
  P08-03 and distinguished the endorsed direction from unsettled mechanism
  choices. All eleven rows remain open.
- **v0.3 — 2026-12-08:** Attached workflow/counterexample analysis to P08-05/06;
  preserved open design acceptance and cross-project staging candidate
  D-2612-TPKG. No runtime witness, source repair or row closure is claimed.
- **v0.4 — 2026-12-08:** Added P08-12 to preserve the canonical-example
  requirement for design, supported by official precedents and a proposed
  provider/consumer delivery. All twelve rows remain open.
- **v0.5 — 2026-12-08:** Added P08-13 for Duncan's generated-plugin invocation
  witness; retained P08-12's broader reference obligation. All thirteen rows
  remain open, with no implementation or runtime acceptance claimed.
