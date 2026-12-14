# S08 delivery 08 — native binding declarations and admitted case resolution

Continue [delivery 07](cc-prompt-iteration07.md) with the established Luna
6 High CC and separate Sol 6.1 High CDC. The source checkout is
`.worktrees/contract-predicate-lowering`, branch
`codex/adt-native-owner-consumers`, initial pin
`2fe1a7f996806aa3c779dba681c02d47bbd39784`, tree
`3a2d628755d729f0955d3b026054f4421b31e6d7`. The two prior accepted
patches have equal range-diff patches on fetched GitHub release `fede5999`.
Root owns GitHub and integration. The shared local release has divergent
plugin work owned by another session. Build only after lease handoff.

## Read and establish

Read this prompt, the [slice outcome and current obligations](slice-plan.md),
the [five NO rows](ledger.md), the [accepted original owner design](artifacts/native-owner-case-design.md),
and the [bounded nested-region verdict](artifacts/native-nested-region-cdc-verification.md).
Use source `AGENTS.md`, Rust and testing guidance, and the repository Lykn guide.
Inspect `crates/lykn-lang/src/analysis/{mod,lexical_owners,local_types,type_registry,match_check,pattern}.rs`
and `crates/lykn-lang/src/emitter/{dts,forms}.rs` at the named pin.
Confirm source status, intended changes and polarity of the tests before editing.

## Implement

1. Use the original per-pair lexical frontier for the named type in a
   native module-level scalar or grouped `bind`. Reuse the exact owner
   lookup and builtin precedence already shared by headers and type fields.
   Capture only admissible scalar annotations before introducing that
   binding. This includes selected inline exports. Store the private
   result at the module form/pair locator, then give native module DTS
   the owner's declared name via the owned `AnalyzedUnit`. A missing
   owner retains today's declaration spelling and destructuring/inference
   behavior. Preserve the public detached DTS helpers, JS, kernel JSON,
   runtime guards and all evidence routes. Nested bind annotation guards
   have no native DTS consumer and keep their separate activation scope.
2. Let native checking of already admitted flat constructor patterns read
   a unit-owned `CaseRef` and owning `OwnerRef`. The registry continues
   choosing which exact bare spelling is admitted, including prelude
   handling and short-name duplicate rejection. Carry the case reference
   with the projection from the existing `LocalTypes` table; use the
   reference to compare local owners during mixed-root-pattern checking.
   Preserve name-based prelude and standalone-registry behavior including
   current diagnostic order/text. Keep the compiler's recursive constructor
   and payload lookup on the same admitted projection. Prefer extending the
   existing registry entry over a second spelling index or a second AST
   traversal. Keep the public Rust registry and DeconPattern signatures and
   current emitted flat tag/field behavior. A private case handle may never
   select a constructor from another unit. No new qualified syntax,
   diagnostics for previously admitted nominal candidates, or runtime
   namespace/pattern/guard activation follows.

## Verify

- Exact baseline `check` and file compile succeed for the red declaration
  fixture below. Its declarations contain `direct: owner` and `next: grouped`;
  a real Deno TypeScript consumer with `// @deno-types="./aliases.d.ts"`
  fails twice with `Cannot find name`. The fixed file must give both values
  the actual `Packet` type, permit reading `size`, and reject a nonexistent
  field. Compare checked and stripped JS, kernel JSON and warning-line
  multisets with the baseline. Ensure the control actually loads the sidecar.
  This static alias fixture is compile-only under the legacy flat runtime.
  Execute a separate supported flat ordinary runtime fixture.
- Add discriminating private/consumer checks for source-ordered groups,
  aliases before/after a shadow, builtins, relevant export forms, an
  ignored non-value occurrence and unit isolation. Use a real native mixed
  root constructor match, recursive fielded matches and a prelude or
  prelude-shadowed case. Verify actual check/compile agreement and retained
  mixed, incomplete, unknown and duplicate diagnostics on applicable routes.
  A same-unit case resolves its original source payload. Two same-shaped
  units must reject foreign handles. Preserve the currently rejected
  equal-short-name, fielded macro and qualified pattern boundaries. Counts
  should distinguish present compiler behavior from private case facts.
- Run focused tests for owner facts, local types, DTS and native match/CLI
  routes, plus standard-workspace `make check` and committed citations.
  Preserve attempts, exit statuses, scoped differences and exact evidence.
  CC proposed-done awaits separate Sol review. NO-03/04/05 dispositions
  require the whole current slice, beyond a passing test command.

```lykn
(type Packet (Packed :number size))
(bind owner Packet)
(export (bind :owner direct (Packed 41)))
(bind grouped Packet :grouped next (Packed 42))
(exports next)
```

Before any source commit, give root the validated candidate tree and
proposed paths. Root fetches GitHub again. Refresh the source base if
release moved, then revalidate the composition before committing. Commit
only named paths with both contiguous required trailers. Return the clean
source/build lease after the exact green commit. Keep scratch evidence on
both attempts if a refresh is required. All authored research/evidence
tooling uses Lykn. No Python execution is permitted. Do not use Ruby,
Fennel, handwritten JS/Node or other substitute scripting.
