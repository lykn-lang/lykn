---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
status: planned
version: "1.1"
planned-release: unassigned
depends-on: [arc01-macro-import-parity, arc02-await-context-validation]
---

# Generalized named options and @lykn/fs

Prove a reusable compile-time named-option mechanism, using the optional
filesystem library as its first actual consumer. The temporary proof
already parsed raw AST keyword/value pairs, validated options and removed
the macro wrapper from four host calls. The selected approach preserves
ordinary direct JS interoperability. Package options appear in the
structured macro protocol, and dynamic runtime data remains ordinary Lykn.
The general facility is opt-in; no universal change to call parsing.

| Candidate slice | Outcome |
| --- | --- |
| S01 schema and compile-time composition | Design the reusable schema/default/required/static-value parser, duplicate/unknown/omitted/malformed errors, order and once-evaluation contract. Prove actual compile-time sharing between two distinct operations and both engines; select a feasible Lykn source/module packaging design after inspection. Avoid hand-authored JS/extra dependencies. |
| S02 read-file | Real @lykn/fs package with text/bytes, sync/awaited choice, required :path, explicitly selected defaults, suitable typed boundaries and host permission/error semantics. Check parameter evaluation, omitted/invalid options, top-level and nested async use, actual direct emitted Deno call and no runtime wrapper. |
| S03 write-file and optional deployment | Apply the same mechanism to a complete read/edit/write JSON consumer. Set explicit creation/replacement and format contracts; reading/parsing before writing remains the caller's sequencing. Preserve native errors and no added atomicity or durability claim. Real staged/installed package consumers, config/lock, browser/no-import baseline and emitted application size evidence. |

Use lang/lib/fs and existing macro-module package metadata where supported.
A compile-time helper's location and API depend on actual module
composition evidence; avoid mandatory runtime objects or compiler-owned
global registrations. Default choices are provisional until the actual
schema is reviewed. A general first-class named-argument feature remains
outside the first proof, even if the proposed sugar inspires it.

The [companion preflight](artifacts/lykn-companion-preflight.md)
demonstrates Lykn-authored typed helpers and registered callbacks
compiled/staged using the existing macro-module builder. It also
demonstrates two separate authored macro modules reusing one
Lykn source helper, after bundling their generated companions with
the already approved source-built native esbuild 0.25.5. Both actual
compilers emit and run only the consumer expression. Deno's bundle
command attempted an npm tarball download despite --no-npm, so use
the pinned native build tool direction. No new application runtime
dependency or general compiler macro interpreter is required by
this evidence. A clean-clone and explicit opt-in macro companion
build/staging contract (including native build tool availability)
is the first Arc03 engineering design question. Keep it bounded
to compiling self-contained macro companion scripts; coordinate
general application bundling/tree-shaking with Project03.

As explicitly requested by Duncan, each delivered operation includes
runnable `examples/surface` examples and an idiomatic guide update,
with real native/source and package consumer execution. The final
example performs a distinct-file JSON read/edit/write using the
accepted macro interface and contextual error handling. Carry the
actual accepted source/behavior into Arc04's Book work and handoff.
