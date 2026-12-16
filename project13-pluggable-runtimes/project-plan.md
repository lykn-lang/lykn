---
project: project13-pluggable-runtimes
status: proposed
version: "1.0"
planned-release: null
depends-on: []
blocks: []
related: [project02-language-toolchain-alignment, project03-language-evolution, project07-core-library-research, project08-cli-plugins, project12-language-workflow-hardening]
---

# Pluggable runtimes

## Mandate and current status

Duncan requested a design proposal on 2026-12-16 covering configuration and
CLI runtime selection, a backend interface, and an initial portable API for
Deno and Node. **Design only; no implementation is authorized or opened.**
The [design proposal](artifacts/runtime-selection-and-portable-api.md) records
recommended contracts, alternatives, outstanding decisions and future checks.
Its illustrative commands, configuration, imports and APIs are not available
features or accepted implementation contracts.

Planning lives on branch `planning`, worktree `.worktrees/planning`, under
`project13-pluggable-runtimes/`, following the existing repository convention.
This project-level design belongs in `artifacts/`; future durable slice evidence
belongs in its owning slice's `artifacts/`. No arcs, slices or CC prompts are
opened by this capture. The GitHub planning pull fast-forwarded f5f479ae to
504a9f93 on 2026-12-16; the refreshed index contained Project12 as its highest
integer, so this proposal uses Project13. Existing duplicate Project08 homes
retain their historical identities.

## Intended outcome and boundaries

The proposed end state lets a developer choose Deno or Node through Lykn,
author portable host operations in Lykn, and obtain a target-specific ESM
application without manually managing generated JavaScript. Deno stays the
default. A program that never imports the portable module gains no runtime
library dependency or payload.

The first usable increment is the same source reading a UTF-8 text file and
writing its result under both `lykn run --runtime deno` and `--runtime node`,
with explicit host permission behavior, consistent imports and isolated build
outputs. Selection covers application execution; macro evaluation and Lykn
command-provider execution remain separate host responsibilities.

Initial scope is a versioned built-in backend boundary for Deno and Node and
a finite portable API. Third-party backend installation, runtime autodetection,
per-module runtime switching, transparent Deno-to-Node rewriting, HTTP servers,
subprocess APIs, workers, watchers, native addons, a portable test framework,
and release/publication are outside the proposed first scope. Capability checks
are feature checks, not a sandbox. Unsupported operations and target-specific
options must fail explicitly rather than fall back or widen access.

## Tentative capability roadmap

These are proposed increments, not opened arc directories or assignments.
Each future delivery includes appropriate tests, documentation and a paired
Lykn Book update; design approval and explicit implementation authority come
first. Intended source delivery is the language repository; the release branch
and dedicated task checkout must be selected before implementation.

| Proposed arc | Useful result and delivery home | Actual prerequisite inputs | Status |
| --- | --- | --- | --- |
| Arc01 — Select and run a portable file program | CLI/config selection, launcher contract, opt-in adapter binding, text-file read and stdout through the real workspace graph; source and paired Book lesson | Accepted selection/permission/import contracts, adapter delivery/version decision, selected source baseline and supported runtime versions | Unopened; first usable increment |
| Arc02 — Complete portable API v1 | Bytes/text writes and reads, args/env/cwd, stdin/stderr, graceful status, stable errors and capabilities; source and paired Book worked CLI example | Arc01 accepted path; exact v1 operation semantics and conformance fixtures | Unopened |
| Arc03 — Relocatable consumers and workflow composition | Both selected-target staged artifacts run outside source ancestry, imported portable libraries agree on the target, existing Deno tooling remains coherent, and support/limitations are taught; source and paired Book deployment/module lessons | Accepted v1 adapters; Project12's applicable import/dependency/export staging contracts and fixes, assessed at the then-current baseline | Unopened |

Project12 supplies specific staging prerequisites where applicable; whole-project
closure is not assumed necessary. This proposal does not move its findings or
close its ledgers. Before opening Arc01, reconcile any overlapping CLI, config,
module-graph or staging work and record exact accepted inputs.

## Definition of done and verification

For a future implementation, the [project ledger](ledger.md) requires real
same-source behavior under both runtimes, explicit failure paths, target-isolated
outputs, zero payload without an import, staged consumers outside source ancestry,
and source/Book composition. Child acceptance alone will not prove composition.
Supported Node/Deno versions and operating systems must be pinned before those
claims can be made. Source presence or metadata snapshots alone are insufficient.

Every future implementation slice must name its Lykn Book sections, reader
outcome and matching source revision; verify its examples and commands on the
applicable runtime routes and read rendered prose in context. Edition and human
acceptance remain separate from passing examples. Existing Deno-only test macros
and command providers must retain truthful runtime requirements.

## Workflow and authority

This session captures the design in the existing planning checkout. No
implementation contributors are assigned; Autonomous Mode and a separate review
role have not been selected for this project. The default future workflow is
CDC + CC, with CDC independently verifying implementation in
`cdc-verification.md`; no independent verification is claimed for this authored
proposal. Design acceptance, release assignment, source/Book execution and
integration/publication authority remain pending. Other projects' permissions
and contributor settings do not transfer here.

## Version history

- 2026-12-16 v1.0 — Capture Duncan's runtime-selection/backend/portable-API
  proposal after refreshing GitHub planning and allocating Project13. Preserve
  design-only status and unopened execution work.
