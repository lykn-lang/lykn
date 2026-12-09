# CC correction — Project08 / Arc01 / Slice01 / iteration01

Issued 2026-12-08. Execute this refinement and return to CDC /root/cdc_arc01.
Predecessor: cc-prompt.md; current source candidate
2d8de1b3d5560fb9c5d8bfcd9a9482d94c258b61. Initial planning return:
09d13f6a707cbc2d510d9abf0a6c2aeff2a71a45. This is correction 1 of at most 5.
Operator-authorized whole-Arc01 Autonomous Mode; CC requested OpenAI
gpt-6-luna/high, CDC requested OpenAI gpt-6.1-sol/high, no fallback. Local
commits authorized; no push/merge/publication/remote CI or later-arc work.

## Scope and ownership

Repair F01–F04 in cdc-verification.md against the existing nine-row contract.
No row is accepted yet. Preserve working catalogue/argv/context/status behavior,
all prior failures and the issued initial prompt. Do not implement S02 here.

Source home remains /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x on dedicated
codex/cli-plugins-local. Check branch/HEAD/status. release/0.6.x remains at the
original baseline. Source mutation is limited to the same nine allowed paths
listed in cc-prompt.md; only existing fixture paths are needed. No Cargo,
lockfile, toolchain, core config/compiler/stager or root-instruction changes.
Planning home remains /Users/oubiwann/lab/lykn/lang/.worktrees/planning on
planning. CC owns source/index and this slice's ledger, assignment status,
execution-notes and closing report while implementing. CDC suspends planning
mutation until explicit handback. Do not edit this prompt, the original prompt,
CDC review or parent plans. Return both worktrees for independent review.

## Required-reading manifest / intake

Load before dependent edits; recover truncation and record loaded extents plus
a source/row-cited contract readback in the existing execution-notes.md.

| Category | Input/extent | Purpose |
|---|---|---|
| Required-full | This prompt; slice-plan.md; ledger.md; cdc-verification.md | Exact repair, nine rows, current source and failed review |
| Required-full | Source/planning/project AGENTS.md | Mutation, language, Git and authority policies |
| Required-section | cc-prompt.md: source allowlist, Lykn-first policy, test/gate and commit/return sections | Retained initial constraints; no new scope |
| Required-section | Project and arc plans: current authority/preflight, scope, verification | Whole-arc authorization and slice boundary |
| Required-section | plugin-contract.md: Slice01 schema; Core ownership/failure isolation; Invocation v1 | Binding behavior being repaired |
| Required-section | closing-report.md and execution-notes.md: current candidate, initial failures, validation and row walk | Preserve provenance; distinguish attestation/reproduction |
| Required-section | Installed collaboration-framework roles/Two-Contributor/Autonomous; engineering-methods prompt intake; work-verification correction evidence; testing discipline/validation gates; rust-guidelines CLI-10, EH-04, AP-02/AP-09 | Same named installed skills and quality floor; exact routed sections |
| Required-section | main.rs parse_core_only/core_command_names/dispatch; plugins.rs discovery/validation/tests; full plugins_executable.rs and three Lykn specimens; changed docs | Actual cause and affected evidence |
| Required-section | Pinned Clap builder4.6.0 Command::external_subcommand_value_parser, allow_external_subcommands, get_external_subcommand_value_parser and _build's external_value_parser rule | Reset both interacting parser state inputs, rather than treating symptom |
| Conditional | Repository Lykn skill/philosophy and relevant source guide before changing the probe | Valid source syntax and Lykn-only specimen authoring |

Existing required material can be retained in this context only if reliably
available; revalidate identities and reload lost contracts after recovery.
Coherent intake permits execution without another approval.

## Concrete repairs / falsifiable oracles

**F01 / S01-02.** Build a genuinely core-only Clap definition by clearing its
external value parser AND disabling external subcommands before parsing. A
verified available builder shape is external_subcommand_value_parser with a
None ValueParser reset, then allow_external_subcommands(false); use the pinned
API's exact reset type. Command::_build otherwise turns external capture back
on. Preserve original argv; remove the compensating removal of the initial
--. Unknown test:unit must exit2 with Clap's actual suggestion for test, not
merely text containing test. Assert a suggestion phrase plus the proposed core
name; assert absence of the custom escape diagnostic. A private parser-state
check after build can establish external parser is actually absent. Keep
ordinary build --help positive, invalid compile negative, generated help/plugin
reservations and an escaped core name with no provider sentinel. Do not force
escaped input to succeed: the real core-only parser's rejection is valid and
must retain original parser semantics. Register compile as a collision too so
the invalid-compile sentinel control can catch an external retry.

**F02 / S01-01/03/05.** Retain every extracted valid command claim even when
entry decoding fails. A selected invalid registration must emit its indexed
validation diagnostic and exit2 without spawning; a truly unknown name still
uses F01's parser. Keep duplicate counts across all claims, including a valid
and invalid claimant of the same name. Make entry diagnostics indexed and
stable in source order instead of sorting duplicate names after malformed
entries. Container diagnostics may remain unindexed. Recommended flow: count
raw names, then enumerate registrations once, assigning rejection diagnostics
and disabled-name membership while accepting only fully valid, nonreserved,
unique candidates. Retain enough index on validated candidates for collisions.
Duplicate diagnostics may identify each claimant; no first/last-wins behavior.
Use an opposing-order fixture (reserved, duplicate, malformed, duplicate with
lexical names opposed to indices) and assert index order plus valid isolation.

Add bounded table-driven cases for the existing schema oracles not yet covered:
missing config/namespace; non-object container/non-array commands; unsupported
version/kind; malformed entry/name/summary/program/args; unknown registration
and provider fields. These are unit cases through the same discover path, not
a new reusable validator or exhaustive mutation census. Keep named selected
malformed entry and valid-unrelated provider through the actual CLI.

**F03 / S01-04/06 and preservation controls.** Add an actual Deno.cwd()
observation to the existing executable-probe.lykn and assert its exact consumer
root from nested invocation cwd. Keep v1 context's exact five fields unchanged.
For the broken consumer, declare a real workspace member with valid deno.json
and invalid Lykn source. Positively run core build and assert a source compile
failure attributable to that file, then prove precompiled plugin/help/list still
work. This rejects a test whose bad file is outside the workspace. Put the
no-project CLI check in a directory whose ancestor chain actually lacks
project.json; the current target descendant discovers this repository's config.
An empty temporary directory outside the checkout is sufficient for read-only
help/list and produces no generated JS outside target. Preserve fixture-owned
target output on failures, clean only owned successful output.

**F04 / portable source preservation.** Apply cfg(unix) to the Unix import and
the whole non-UTF-8 encoding test that calls from_vec, as already done for the
native-tail test. Leave platform-neutral catalogue tests available everywhere.
This is source-level gating; do not claim a Windows run or weaken existing
platform support. Current runtime witnesses are macOS only.

## Language and validation policy

All authored helper/probe/orchestration/validator/evidence-processing/JSON or
command-construction logic must be Lykn. Product and native integration harness
Rust remains Rust. Process specimens are .lykn; no authored Python, handwritten
JS/Node, Ruby/Fennel or shell helper logic. No Python execution is permitted;
no parity exception applies. Direct native CLI/simple filesystem lifecycle is
allowed. Generated output stays in owned ignored target paths. Do not repurpose
HOME/system variables, add hidden permission grants or bypass flags.

Finish source/test self-review before running the full gate. Run from source:

    cargo test --locked --offline -p lykn-cli --bin lykn
    cargo test --locked --offline -p lykn-cli --test plugins_executable
    cargo test --locked --offline -p lykn-cli --test run_permissions
    make check

The exact full gate needs narrow network permission because existing macro
tests create isolated caches and fetch pinned astring1.9.0. Use the supported
tool approval route; do not repeat a known sandbox failure just to rediscover
it, skip tests, widen runtime permissions or change dependencies. After the
scoped source commit, run make check-cited-paths against committed HEAD.
No duplicate docs target, snapshot auto-acceptance or weakened gate.

## Return

Commit the corrected candidate with git commit --only and an explicit changed
path list, then the allowed planning return paths separately. Both require the
contiguous trailers:

    Co-authored-by: Codex <noreply@openai.com>
    Co-authored-by: Billo AI <ai-engineering@billo.systems>

Append iteration-labelled current results to closing-report/execution-notes;
preserve initial evidence and failed CDC verdict. Walk all nine rows, identify
F01–F04 repairs and exact commands/exits/counts, warnings, failures/unrun checks,
source/planning commits and artifact inventory. No giant duplicate exports or
reconstruction exercise. Keep ledger acceptance open for CDC; no self-review
as independent verification. Return source/planning ownership explicitly and
wait for CDC review; do not start S02.
