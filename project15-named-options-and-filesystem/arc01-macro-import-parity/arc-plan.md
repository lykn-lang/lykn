---
project: project15-named-options-and-filesystem
arc: arc01-macro-import-parity
status: closed
version: "1.3"
planned-release: unassigned
depends-on: []
---

# Macro import parity

The original feasibility baseline needed one source package with explicit exported
macro names and caller-selected qualified aliases. Public Source
already accepts `(import-macros "./fs.lykn" ((as read-file fs:read-file)))`
when the module uses `(export (macro read-file ...))`. At the baseline, native
looks up only the alias and does not register that wrapper. A native
bare macro module with its exact name works, while the public import
requires the explicit export. The tiny echo control establishes the
issue independently of filesystem handling.

The portable contract uses explicit exports, with internal and imported
helper macros available privately. Native existing bare-only macro files
need an explicit compatibility census and disposition; preserve documented
legacy native accepted use where appropriate while teaching the common
explicit form. Preserve the existing established surface-macros package
loader, module cache, runtime-import behavior and lexical binding rules.
Check original versus local alias names before registering, including
surface-macro implementation identity. Do not broaden JS interop or
browser filesystem authority. The browser's existing inability to load
file-backed macro modules is a distinct supported boundary.

| Slice | Result |
| --- | --- |
| [S01 explicit export and alias repair](slice01-explicit-macro-exports-and-aliases/slice-plan.md) | Actual native/public parity for portable explicit modules, aliases, private names and compatibility controls |
| [S02 surface macro module instance identity](slice02-surface-macro-instance-identity/slice-plan.md) | S01's isolated same-name registration collision received independently accepted module-local identity and cache/dispatch repair; package composition controls pass. |

Close the arc when accepted source and actual import/package boundaries
compose, with original Feasibility observations retained and no inferred
package/library or broader macro evaluator capability.

S01 is independently accepted at `26d98639`, with EX-01–04
closed at bounded scope and the same-name surface registration
collision explicitly carried to S02. MI-01 has its explicit
export/alias and ordinary owner evidence; MI-02/03 remain open
pending S02 and actual composition. [Review](slice01-explicit-macro-exports-and-aliases/cdc-verification.md).

Final close supersedes the earlier active checkpoints. S02 independently
accepts exact source `ee3ee6e4`; Arc01 composed verification accepts
all MI-01–03 on that source. [Closing report](closing-report.md),
[arc verification](cdc-verification.md), [retrospective](cdc-retrospective.md)
and slice receipts retain the actual source and staged/embedded controls,
compatibility policies, Rust API change and Book follow-through.
Project FS-01 closes at this bounded scope. Arc02 receives the accepted
prerequisite; further source/release promotion and library gates remain
separate.

## Version history

- 2026-12-19 v1.0. Open portable macro import parity and S01.
- 2026-12-19 v1.1. S01 finds distinct surface registrations colliding;
  prepare S02 using the retained exact witness.
- 2026-12-19 v1.2. Independently accept S01 and open S02.
- 2026-12-19 v1.3. Independently accept S02 and close the arc on the
  current composed source with actual package/cold replay.
