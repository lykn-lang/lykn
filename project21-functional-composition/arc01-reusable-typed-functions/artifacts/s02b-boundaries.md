# Local signatures after the shadowing repair

[Assignment](../slice02b-local-stored-signatures/slice-plan.md) · [New cases](s02-local-binding-controls.md)
· [Original observations](s02-functional.md)

Source review at 6f6a68bb in lang/.worktrees/p21-a01-callbacks,
codex/p21-a01-callbacks. Book main at 34fc7670. These are follow-up
boundaries for LS-04 through LS-06. The first native repair can settle
the pattern cases without making this wider claim.

## Native pattern baseline

The [57-entry supplement](s02b-shadow-baseline.tar.gz) has SHA-256
`3c13b5fbb9b8d9ae3225d80ca8dee6a9eb357e5ec15953f47a11cffe2d6dc790`.
Extract it beside the [S02a packet](s02a-installation.tar.gz) to extend
the installed/ capture from 444 to 484 records. Five further cases
produce `40tea` under both native modes and fail proof on Public and
browser. These cover a nested object, rest, both group positions and
an unrelated generic declaration. The two prior destructuring cases
bring the total to seven. Three controls retain 42 on all four routes.
The checker compares the original 16 extras and eight pattern programs,
including all 96 route records. It requires exactly 28 changes to the
repeated native check field, 14 changed native emissions and stable
Public/browser diagnostics. Feeding it the original capture twice
fails on do-array.lykn-native. Its first compilation command omitted
the relative executable path. That command failed before compilation
and the corrected command used the verified installed CLI.

The remaining two programs read the same name in its own initializer.
All eight executions raise ReferenceError before initialization. The
emitted declaration is `const [by] = [by]` in the direct read. This is
consistent with docs/guides/01-core-idioms.md lines 72–75. Preserve that
runtime outcome even though the analysis visits the initializer before
installing facts. Revisit the broader ID-12 claim in Guide 06 during
the teaching pass. Keep successful runtime examples on distinct names.

## Three independent questions

1. **Is the checker activated?** In packages/lang/expander-core.js,
   validateParametricTypeModule around 3350–3379 recognizes top-level
   exact binds, generic definitions and imports. A nested bind alone
   can miss that selection. Compare the same local function with and
   without an unrelated generic owner. Keep quoted data, bound form
   heads and type annotations in separate roles. A recursive string
   search for a keyword cannot establish an executable binding.
2. **What is installed?** classifyLocalBindings around 4549 handles
   generic owner annotations. An exact function annotation needs its
   own signature proof and erasure to a function guard. Reuse the
   checked signature for a local alias and handle lexical shadowing.
   A bare broad callable cannot justify a narrower type. Compare a
   known literal offset with an ordinary number parameter, which can
   be infinite. A binding-arity error is not proof of rejecting an
   incompatible call.
3. **Which uses and results are checked?** parseAppliedFunction around
   5147–5196 intentionally filters for applied declarations. Do not
   turn ordinary functions into generic owners or apply the single
   expression restriction universally. The ordinary path needs an
   ordered environment for the body, a check even for a statically
   skipped invalid call and a comparison with a known return annotation
   when the stored signature establishes a result. Native likewise has
   a dedicated body visitor around lines 1460–1635 of
   crates/lykn-lang/src/analysis/parametric_construction.rs. A runtime
   exception on one path and success under stripping are not parity.

Measure the first meaningful public change before considering wider edits.
The S02a artifact leaves just two bytes. Keep the normal browser route
and the existing 112 KiB check.

## Teaching impact

The example in docs/guides/06-functions-closures.md near line 59 and
Book src/part2/chapter7/1-func.md near 116 store a specialization of a
named generic identity. Those examples remain valid. Neither teaches
an exact ordinary lambda with a locally captured finite value. The
repository skill skills/lykn/SKILL.md also needs a checked example or
a pointer once coverage is settled. Keep examples/surface/stored-functions.lykn
observable from the CLI when revisiting the lesson. Its current final
array is visible to an evaluator but produces no console output.
Keep the Book's generic definition constraints separate from the
ordinary local-binding lesson. These are teaching recommendations,
not approval to document pending cases as supported.
