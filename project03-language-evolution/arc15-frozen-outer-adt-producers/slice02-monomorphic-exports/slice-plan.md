---
project: project03-language-evolution
arc: arc15-frozen-outer-adt-producers
slice: slice02-monomorphic-exports
status: complete
version: "1.0"
planned-release: null
---

# F1.2 · monomorphic v2 exports and declarations

[Verified privately](closing-report.md) on compiler `9ff3fcae` and
Book `f7a2d1e`. The [ledger](ledger.md) records the six completed gates.

Start from [F1.1](../slice01-monomorphic-producer/closing-report.md) at
compiler `e286159c` and Book `68939ec`. The Operator opened this
slice on 2026-12-21. Ship one local trial producer that real ESM
and TypeScript consumers can load. Use the same selected defining
owner for checking, JS emission, declaration generation and the
package's adjacent export metadata.

Select the declaration with the existing trial options and export
it via `(exports (type Outcome))`. The namespace keeps its source
name. Generate `__lykn_adt_v2_owner_Outcome` and
`__lykn_adt_v2_case_Outcome_*` bindings for that owner. Reserve
v1 ABI names for ordinary producers. Resolve name collisions using
the same spelling rules in checks, the two JS emitters and declarations.
Keep the existing hidden owner key and per-evaluation token. Declared
v2 payload fields are readonly at the outer level, and nested typed
references keep the behavior of their own declared types.

Use `compile --adt-producer-out-dir NEW_DIR` with the existing
producer profile and owner pair. The new directory contains `mod.js`,
`mod.d.ts` and a private `@lykn-trial/frozen-outer` manifest with
`types` and `import` targets. Compile and validate the pair before
creating a fresh directory. Refuse an existing destination and keep
the package unavailable if emission fails partway. A package install
in test fixtures uses a scratch consumer and the emitted files. The
ordinary build, dist and publish entrypoints retain their existing
producer profile. Managed v2 import evidence and compatibility selection
remain with M1/M3.

| Verification | Oracle |
| --- | --- |
| Emitted v2 package | Native check and both assertion modes agree. Real ESM exposes the exact v2 owner and case bindings, with the namespace projecting the same values. Candidate isolation covers existing directories and rejected inputs. |
| Ordinary and mixed producer | Default output and ordinary readonly/mutable distinctions survive. A single unit can expose an ordinary v1 owner alongside the selected v2 owner. Source names cannot collide with generated exports in either lane. |
| Raw JavaScript | Direct and bare-package imports construct and inspect actual values. Strict field assignment and reflective replacement fail on v2, while aliases and forwarding preserve constructor/token/singleton identity. Independent module loads give independent identities. |
| Strict TypeScript | Actual generated sidecar narrows on the case tag, permits use and reconstruction, and rejects outer assignment. Verify a positive program and distinct negative programs, including assigning across defining modules, using Deno's real checker. A mixed-profile test keeps v1 payload writes valid. |
| Public and browser | The strict Public and built browser module expose the same v2 runtime surface. Verify a real classic browser product, no change in default behavior after profile compilation and the unchanged 96 KiB gate. Native remains the declaration producer. |
| Book | Pair the same `Outcome` with typed reads, construction of a replacement, and one intentional readonly diagnostic in Chapter 16.6. Link it from §14.4, keep ordinary runnable fences and inspect HTML and EPUB. |

Compiler branch `codex/p03-a15-frozen-outer-exports`, Book branch
`codex/p03-a15-frozen-outer-exports-book`. Use Sol 6.1/high CDC and
Luna 6/high CC in Autonomous Mode. Keep native and Public ownership
separate. Reproduce from committed pins and run the full compiler
gate before close. F1.3 remains the applied-type composition gate for L3.
