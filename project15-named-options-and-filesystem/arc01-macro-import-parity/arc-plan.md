---
project: project15-named-options-and-filesystem
arc: arc01-macro-import-parity
status: active
version: "1.2"
planned-release: unassigned
depends-on: []
---

# Macro import parity

The filesystem proof needs one source package with explicit exported
macro names and caller-selected qualified aliases. Public Source
already accepts `(import-macros "./fs.lykn" ((as read-file fs:read-file)))`
when the module uses `(export (macro read-file ...))`. Native currently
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
| [S02 surface macro module instance identity](slice02-surface-macro-instance-identity/slice-plan.md) | S01's isolated same-name registration collision requires bounded module-local identity and cache/dispatch repair; preserve package composition controls. Prepared pending S01 review. |

Close the arc when accepted source and actual import/package boundaries
compose, with original Feasibility observations retained and no inferred
package/library or broader macro evaluator capability.

S01 is independently accepted at `26d98639`, with EX-01–04
closed at bounded scope and the same-name surface registration
collision explicitly carried to S02. MI-01 has its explicit
export/alias and ordinary owner evidence; MI-02/03 remain open
pending S02 and actual composition. [Review](slice01-explicit-macro-exports-and-aliases/cdc-verification.md).
