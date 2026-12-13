# Arc05 CDC retrospective

2026-12-13. The review window spans the public discard recovery in S01 through
the independent S08 acceptance at `1081f5a7` and the final BS-09 composition
gate. This analysis draws on the slice retrospectives, issued prompts,
independent holds and accepted probes. The [independent arc verification](cdc-verification.md)
owns the disposition.

## Which evidence changed the design

- Separating admission, binding ownership and emitted property spelling
  made the existing backend differences tractable. Native and public
  agreed on the binding contract while retaining distinct raw and Source
  admissions. The S02/S03 staged discard work and S04's TypeScript consumer
  check made the limits observable. Counting discarded slots without running
  the declaration and package consumers would have missed empty exports and
  collisions with real parameters.
  [Native discard retrospective](slice02-native-binding-discards/cdc-retrospective.md) ·
  [Public discard retrospective](slice03-public-binding-discards/cdc-retrospective.md) ·
  [Declaration retrospective](slice04-discard-aware-declarations/cdc-retrospective.md)
- The affected producer and its writer slot were a better unit of
  investigation than the apparent syntax. The S06 keyword watch led to
  S10 when actual native threading emitted an executable member reference.
  S07 exposed legacy catch `spread` where the analogous `rest` cases passed.
  S11 separated that grammar boundary from the public resolver. These are
  concrete counterexamples to using one blanket rule for a form's children.
  [Public generated-name retrospective](slice06-public-generated-name-hygiene/cdc-retrospective.md) ·
  [Native exact-name retrospective](slice07-native-exact-source-binding-emission/cdc-retrospective.md) ·
  [Catch grammar retrospective](slice11-public-catch-grammar/cdc-retrospective.md)
- The S08 handoff benefited from proposing writer origins first and
  checking default Source activation separately. The initial activation
  passed broad gates and still had five independent consumer findings,
  including shared occurrence and class/label paths. The final review put
  direct opposing inputs against each finding, kept old outcomes visible
  and replayed both real browser package forms. Accumulated historical
  checks supplied coverage, while the new counterexamples determined the
  correctness disposition.
  [S08 retrospective](slice08-public-exact-source-binding-emission/cdc-retrospective.md)

## Follow-through

For Arc04 typed-owner work, assign a discriminator to each relevant operand
role before broad implementation and run the real writer or declaration
consumer where the role differs. Keep a positive and a case that would fail
under the previous or an incorrect resolution. Record which input's spelling,
lifetime or data key each probe observes. The separate nominal owner/case
contract needs its own proofs.

For Arc06, the exact revision ranges in the arc handoff give the API/document
audit a finite input. Record entry-point and output changes separately when
they have different compatibility implications. The S08 expansion-only
finding shows the value of checking returned kernel data even when normal
compilation already rejects the same source. Retain the conditional
documentation work and representative source for the operator's readability
review.

Earlier release integration and BS-09's fresh fetched baseline show why a
green task commit and the current release candidate need different pins.
Record the intended integration point with each accepted increment and base
the next merge review on the actual current branch. The aggregate evidence
does not measure the counterfactual cost of other decomposition or model
choices. These follow-through items fit the existing arc and project scopes.
