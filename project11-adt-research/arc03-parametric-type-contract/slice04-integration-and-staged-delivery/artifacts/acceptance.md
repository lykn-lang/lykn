# What must remain true when the pieces meet

**Expected outcomes for future implementation.** Use the original
inputs intact, with the following integration cases added. A row passes
only on the actual receiving compiler and its real clients. Keep the
[release controls](../../slice03a-immutable-adt-defaults/artifacts/controls.md)
as a separate population.

## One identity, two calls, three independent questions

Given a single evaluated owner and the following design-preview forms,

```lisp
(type (Result T E) (Ok :T value) (Err :E error))
(func (identity A) :args (:A x) :returns :A :body x)
(bind (:Result :number :string) first (Result:Ok 42))
(bind (:Result :string :number) second (Result:Ok "tea"))
(bind n (identity first))
(bind s (identity second))
```

1. **Which family?** Both results belong to this Result. In a complete
   match, both cases are admissible. Omitting Err must diagnose the missing
   sibling wherever only full-family membership is known. Carry the same
   check through a proved local binding, direct call and a verified imported
   call. Crossing a barrel changes no owner. A second installation does.
2. **Which instance?** The two calls solve A independently. An Ok pattern
   selects a number from n and a string from s. Cross those expected types
   and require an error at the incompatible use. Keep one emitted namespace,
   token and factory per evaluated declaration. A token cannot solve A.
3. **Which facts remain?** Replace the first success with a mutable sensor
   object at the matching type. An opaque callback can change its reading.
   A frozen slot still holds that sensor. Require current validation before
   treating a previously tested nested reading as a number. In the writable
   control, even the field itself can be replaced. Repeat with a pre-call
   numeric snapshot and a retained reference.

An identity function needs a proved **argument** to pass family membership
back to its caller. For a generic callback returning its type parameter,
track the callback obligation too. A verified generic body cannot turn an
unproved argument or callback result into closed data. For example, when
`map-result` constructs Ok around a foreign output, the outer constructor
can prove Result while its success field remains dynamic. A helper that
forwards an unchecked foreign Result gains no such outer proof. Reject an
unsatisfied static relationship or keep an explicitly dynamic result open.
Test the same paths after removing assertions.

## Required populations

| Gate | Positive control | Change one fact and require a different result |
| --- | --- | --- |
| L0/L1 | Old named returns and ordinary functions survive. Regular `List<T>` recurs at T. | List returns never silently disappear. Malformed heads never panic. Reject duplicate binders, free parameters, arity drift and expanding or swapped recursion. |
| L2 | Replay all [24 constructor contexts](../../slice02-type-constructors-and-parameters/artifacts/construction-matrix.md), including a joined Ok and Err, nested Option and the same None at two types. | An isolated Ok cannot choose E. A conflicting annotation reports the incompatible payload. Retain the typed-bind repair. |
| L3 | Replay [Arc10](../../../../project03-language-evolution/arc10-adt-subject-evidence/closing-report.md) aliases, joins, all four mutation forms, captures and escapes. Compare expression, statement, tail and nested matches, including guards. | A different owner, uncertain join or open JS value gets no closed proof. A guard that can fail cannot cover a whole case. Keep direct `:any` fallback enforcement and runtime defenses. Do not widen current diagnostic coverage claims. |
| F1 | Frozen before escape, including monomorphic, generated and exported cases. Replace a reading with a constructor. | Reject even a same-type write. Contrast extension, deletion, descriptor changes, prototype replacement, strict assignment, silent failure and an ordinary extensible JS control. `assoc` loses owner evidence. |
| C1/C2 | Run the [definition and helper matrix](../../slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-matrix.md), including threaded and explicit calls. | Reject a constant identity even uncalled, incompatible skipped callbacks, widened instances, polymorphic storage and a changed error without conversion. Compare invocation counts and selected handlers on real success and error paths. |
| M1–M3 | Use a direct constructor, a body-verified helper and its renamed re-export, including a mixed graph with both producer profiles. | A declaration-only JS return, erased assertion or stale proof cannot close the subject. Reject invalid required interfaces before evaluation. Preserve the foreign fallback and explicit validate-and-rebuild repair. |
| R1/R2 | Compare explicit matches and eventual helpers on the [unchanged file control](../../slice01-current-types-and-consumer-witnesses/artifacts/file-replay.md) and [typed application](../../../arc06-option-result-and-propagation/arc-plan.md#reference-application). Carry one web response through fetch, decoding and display. | Distinguish missing, null, invalid, HTTP failure and transport failure. Preserve error causes, path and field. Earlier failure skips later effects and leaves destination bytes untouched. Never translate every exception into the same error. |

Run each claimed Source path in native and Public, including native
checked and stripped. Where a mode is unavailable, name the gap. Public
non-strict is a distinct route. Compare diagnostic category, location,
repair, emitted shape and actual execution. Preserve kernel escape and
ordinary JS controls. A delivered release needs real package, strict TS,
JS, browser and applicable embedded evidence in addition to local examples.
