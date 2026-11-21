---
project: project03-language-evolution
arc: arc05-binding-semantics-and-hygienic-emission
slice: slice11-public-catch-grammar
status: closed
version: "1.0"
depends-on: [slice06-public-generated-name-hygiene, slice07-native-exact-source-binding-emission]
blocks: [slice08-public-exact-source-binding-emission]
---

# Public catch grammar parity

Closed at `83050baf`. Separate Sol verified the final evidence and passed
CG-05 at planning `5112da09`. All five rows and BS-11 are accepted.
The source/build handoff is terminal. S08 may take the clean pin.

Independent review holds `8898b5ee` on whole-Source expansion of catch
default and computed-key operands. The [second correction](cc-prompt-iteration02.md)
extends the existing Source value expansion to those positions.
All acceptance rows remain open, with two of five refinements issued.

Independent review holds `996c3cf9`. The [first correction](cc-prompt-iteration01.md)
addresses raw scalar and assignment binder roles. The [hold](artifacts/cdc/initial-hold.md)
retains concrete opening and candidate behavior. Every acceptance row remains
open, with one of five refinements issued.

Luna returned `8898b5ee` with focused, cold-package, full repository and real
browser checks passing. [Proposed evidence](artifacts/cc/correction01/handoff.md)
is retained. Separate Sol review owns independent acceptance at that pin.

The operator approved this prerequisite and the subsequent public exact binding
work. Run in Autonomous Mode with Luna 6 High as CC and Sol 6.2 High as CDC.
Root owns planning and source handoffs. CC owns source and builds until
handback. CDC then validates the pinned commit independently. Five formal
refinements are available for this slice, with zero used at opening.

The source pin is `698a6ecea1319e94df70a8cf22434384bf113992` on
`codex/qualified-adt-core` in the existing contract-predicate-lowering
worktree. The planning predecessor is `073fa16a`. The local release line
remains at `82f1b65b`.

## Scope

Fix the public writer's catch parameter grammar. As established in the
[design baseline](../artifacts/s08-readiness.md), the accepted native writer
emits legacy catch array and spread operands as expressions. Its structural
`rest` operand and `default` left side switch to ordinary patterns, so
nested object aliases preserve the property key and bind the specified local.
The public writer rejects three native JSON inputs at this same boundary. A
collision-free Source case also fails.

Preserve legacy arrays, pair values, computed keys, spread, raw identifier
roles and ordinary pattern behavior. Include Source discard lowering at the
same structural pivot if a concrete admitted case requires it. Keep exact-name
allocation and early catch form selection under their existing owners.

## Verification

The [ledger](ledger.md) covers actual pinned native JSON, Source, fragment,
browser and cold materialized consumers. Independent review must reproduce the
original failures and runtime outputs, the unchanged spread and dispatch
controls, and repository and embedded checks. Retain commands, statuses,
generated modules and fixture provenance. Record the root retrospective and
S08 handoff before closing BS-11.
