# S08 correction 04 — label keys, catch writes and defaults inside rest patterns

Project03, Arc05, S08. Fourth refinement of five. Source checkout
`.worktrees/contract-predicate-lowering`, `codex/qualified-adt-core`, at
`f99740b606013ccfc4f8cad69cce55b26dfd297f`. Luna 6 High implements and
Sol 6.2 High independently reviews in the resumed Autonomous Mode.
[Correction 03](cc-prompt-iteration03.md) returned the current candidate.
The normal compiler remains dormant. All seven PI rows and BS-08 stay open.

Read source `AGENTS.md`, the [slice plan](slice-plan.md), [ledger](ledger.md),
the preceding assignment and the independent correction 03 findings and
replay named in the slice plan. In source inspect `declarePattern`,
`visitCatch`, the variable declarator/loop handlers, `allocateLabels`,
`finishOccurrences`, `hasParameterDefault`, the identifier helpers, and
the matching focused tests. Record source-cited intake and scratch proof.
Preserve existing behavior and same-exact diagnostics. Use Lykn for new evidence tooling.

## Correct the current checkpoint

1. Allocate labels against already selected **decoded emitted keys**, using
   the existing helper for emitted identifier text. Keep exact spelling
   for control target lookup. The escaped spelling in `escaped-label.lyk`
   currently aliases the outer literal `alpha`. Within the same callable
   and overlapping statement regions, test each preferred and fresh spelling
   against actual keys of assigned labels and unresolved fixed label uses.
   Fresh labels must also skip overlapping preferred suffixes, including an
   escaped suffix decoy. Keep one emitted key across a label and its
   break/continue consumers. Disjoint and cross-callable labels may reuse
   keys. Keep same-exact duplicate status visible and retain its invalidity.
2. For an initialized `var`, attach the actual declarator and syntactic
   region to each ordinary pattern binder when collecting it. Reuse the
   existing pattern visitor and carry the site through object, array,
   default and rest branches. Do not infer initialization by checking the
   identifier's immediate parent. Once lexical collection is complete, use
   each initialized leaf once. Follow its runtime lookup chain from the
   actual execution site through enclosing catches in that callable.
   Record one synthetic write with the declared var ID and the nearest
   exact target ID, which is the visible matching simple catch binding
   or the var binding. Add a constraint for each differently spelled
   intervening catch whose physical key would redirect that write.
   Couple the actual simple-catch target and its declared var key when
   exact spelling matches. Keep destructured-catch early-error constraints
   separate, including the original case without a reference. A simple
   catch and different-exact uninitialized var can retain equal preferred
   keys when no other constraint requires a split. Finalize synthetic
   write physical keys from the actual target after allocation.
3. In `hasParameterDefault`, recurse through a `RestElement` argument
   using the existing pattern-expression rules. Rest by itself does not
   split the parameter and body-var environments. A default or computed
   key inside the rest argument does. The nested-default fixture must keep
   the closure's parameter slot and the initialized body-var slot distinct
   while giving them the same selected physical key as required.

## Discriminating checks

- On the escaped label, assert distinct exact IDs, distinct decoded
  allocated keys and the expected break target. Preserve the preferred
  suffix decoy, same-exact duplicate, unresolved exact target, disjoint
  scope and distinct callable controls.
- Replay the independently retained catch fixtures. The forced-renaming
  case reports its final renamed key on the write. The destructured var
  writes 7 to the catch while the var stays undefined. The nested case
  writes once to the inner catch (7), the outer remains 11, and the var
  remains undefined. A simple uninitialized var without a capture keeps
  its preferred key. Assert declared and target IDs as well as keys and
  one-write cardinality. Retain the destructured-catch early-error and
  different-exact initialized conflict.
- Compare `rest-nested-default.lyk` (raw result `[41,7]`) with the plain
  rest and plain destructuring controls. Assert distinct parameter/body IDs
  and their selected spelling as well as closure resolution. Preserve the
  shared-identity controls.
- Rerun the 109 original assertions, independent addenda, physical-key checks,
  31 raw byte comparisons, public Source/fragment controls, focused Deno
  check/lint and product tests, full `make check`, targeted cold M6,
  cited-path gate, and bundle-size gate. Capture statuses at the exact pin.

Allowed source files are `packages/lang/binding-projection.js` and
`test/expander/binding-projection.test.js`. Ordinary writer and package
namespaces remain unchanged. Commit only those files with both co-author
trailers. Return clean source, exact tree, replay receipts and terminal
ownership to Sol. Preserve prior failure evidence and package/corpus proof.
No release changes or source activation in this assignment.
