---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
status: closed
version: "1.3"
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
| [S01 opt-in companion producer](slice01-opt-in-companion-producer/slice-plan.md) | A reusable Lykn-authored workflow for fresh compile/bundle/dist using the approved native tool and existing compiler staging. Prove two independent fixture companions share one helper, relocated consumers and useful failure/freshness behavior. |
| [S02 schema and compile-time composition](slice02-option-schema/slice-plan.md) | Implement the reusable schema/default/required/static-value parser, duplicate/unknown/omitted/malformed errors and raw source-order expression contract. Prove actual compile-time sharing between two independent fixture consumers and both engines. |
| [S03 read-file](slice03-read-file/slice-plan.md) | Real @lykn/fs package with text/bytes, sync/awaited choice, required :path, explicitly selected defaults, suitable typed boundaries and host permission/error semantics. Check parameter evaluation, omitted/invalid options, top-level and nested async use, actual direct emitted Deno call and no runtime wrapper. |
| [S04 write-file and optional deployment](slice04-write-file-and-composition/slice-plan.md) | Apply the same mechanism to a complete read/edit/write JSON consumer. Set explicit creation/replacement and format contracts; reading/parsing before writing remains the caller's sequencing. Preserve native errors and no added atomicity or durability claim. Real staged/installed package consumers, config/lock, browser/no-import baseline and emitted application size evidence. |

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

The [independent producer review](artifacts/companion-build-design-review.md)
selects an opt-in Lykn producer with a fresh isolated compilation
workspace, explicit pinned native esbuild, and separate dist input
workspace. Existing lykn build/dist own compiler output and package
metadata. Keep the optional producer out of the normal root workspace
and do not introduce a general builder flag or new dependency. Split
the former S01 into producer and schema slices. The producer-only
slice needs accepted Arc01; it may advance independently in a
separate checkout during Arc02. The pure schema S02 can likewise
advance on that branch after S01 accepts: the actual parser and
non-await fixture callbacks work on the accepted Arc01 compiler.
All public fs operation slices depend on the composed Arc01/02
plus accepted producer and schema checkpoints.

S01 closed at independently accepted `3bd32247`, with the
[producer closing report](slice01-opt-in-companion-producer/closing-report.md)
and published task branch. Activate S02 from that exact pin while
Arc02 public formal-origin work proceeds independently. NO-01–04
retain their original actual-library and composition gates.

S02 independently closed at corrected `5af89fb9`, completing
NO-01 via two independently authored shared-schema clients.
Producer/schema task branch is published. Actual fs read S03
awaits completed Arc02 and independently validated linear
source composition.

S03's initial implementation and positive read/source-schema
proof can advance on the isolated producer/schema branch
without the await-policy change. Actual scratch read branches
already worked on accepted Arc01. Preserve pre-composition pins
and defer all RF acceptance until the accepted Arc02/producer/
schema/read source is linearly composed and independently
validated, including prohibited lexical await sites.

S03 read closed independently at composed `52172fdf` and task
branch fast-forwarded/published. NO-02 done. Activate S04 from
that exact source for shared write schema, order-preserving
expansion and actual JSON read/edit/write composition.

S04 independently accepted at `77db2b42`, all NO rows complete.
See [Arc03 closing report](closing-report.md). Final Arc04
source document/Book/handoff obligations remain.

As explicitly requested by Duncan, each delivered operation includes
runnable `examples/surface` examples and an idiomatic guide update,
with real native/source and package consumer execution. The final
example performs a distinct-file JSON read/edit/write using the
accepted macro interface and contextual error handling. Carry the
actual accepted source/behavior into Arc04's Book work and handoff.
