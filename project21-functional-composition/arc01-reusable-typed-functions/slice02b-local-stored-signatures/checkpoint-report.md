# S02b first native increment accepted

At source `4d6dcb27cd58d5c72781bbd1d221b54d56f67768`, native pattern
bindings invalidate stale outer evidence at actual binding sites. Numeric
callbacks that would return `40tea` now reject during construction checking.
Scope exits restore hidden lexical facts through the existing invalidation
policy, retaining real effects and mutable-child taint. Initializers are
examined before their new binding sites are installed. No pattern component
proof is inferred from the whole initializer.

[LS-01 through LS-03](ledger.md) are met. CC passed 75 module tests; CDC
independently reviewed the implementation and passed 62 checked/stripped
observations using the matching CLI. The [lead](../artifacts/s02b-native-lexical.md)
passed 2,459 Rust tests / 70 groups with none ignored or filtered, 1,973 suite /
121 steps, 501 docs, post-commit cited paths for 66 documents and matching
eleven hashes. Its 560-entry proof packet retains 548 default observations,
ten private mutable-profile and six frozen-shell cases, plus controls and
replay material. Test populations overlap. DD-37 is unchanged at
842,370 raw / 388,728 minified / 114,686 gzip under the 114,688 cap.

## Retrospective for this increment

Two green full-suite candidates were rejected by stronger scoped controls.
The first lost trusted-formal state across lexical and temporary saves.
The next manually restored only stable scalar/function facts: it both
overrejected frozen applications and admitted a mutated child after discarding
wrapper provenance. Restoring the saved environment through the established
invalidation rule resolved both directions without adding another stability
definition. Explicit-return passes required the same scope semantics and all
grouped binding sites, including scalar siblings. This is the principal design
lesson: a lexical restore must preserve both accepted evidence and its taint.

Independent mutable-profile controls exposed a defect that ordinary frozen
owners masked. Positive frozen-shell scalar/untouched controls were as useful
as the negative child case. Preserve these paired witnesses and the rejected
candidate receipts when changing flow state again. CC's red fixtures and
diagnostic corrections, CDC's command/expectation failures, and lead packets
remain linked in [the independent record](artifacts/cdc-observations.md).

## Remaining boundary

S02b and S02 stay open. LS-04 local exact callable identity, LS-05 any/scoped
let and ordinary result disposition, and LS-06 teaching/Guide/skill/Book review
remain. Twenty ordinary-body differences among 24 controls and the separate
Public/browser rejection of four frozen-effect examples remain recorded;
this native repair does not claim to solve them. Same-name initializer cases
still hit the runtime temporal dead zone on all routes and are analysis-order
controls only. Guide 06 ID-12 requires later reconciliation. No source work
continues until the lead coordinates the next bounded assignment.
