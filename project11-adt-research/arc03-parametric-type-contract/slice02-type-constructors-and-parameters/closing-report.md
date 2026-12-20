# Type constructors and parameters

2026-12-20. **Option A and typed bind accepted.**
The [operator decision](artifacts/syntax-decision.md) supersedes the
pending status in the research record below. The [future constraint
note](../../artifacts/where-constraints.md) reserves the design space only.
The [independent review](cdc-verification.md) accepted the evidence for
[all four rows](ledger.md) at `9fb8ee0c`. See the [retrospective](cdc-retrospective.md).

## Decision for the reader

Where does the error type come from if this expression only constructs a
success? The recommendation is to use an ordinary typed binding when the
surrounding code cannot answer that question.

```lisp
;; Proposed syntax
(type (Result T E)
  (Ok :T value)
  (Err :E error))

(bind (:Result :number :string) answer (Result:Ok 42))
```

Here the answer is a number on success and a string on failure. The
binding tells us what `42` cannot. If the same expression also has an
alternative `(Result:Err "missing")`, the two branches together supply
both arguments. A throw supplies neither. Leaving the error type
unresolved should produce a diagnostic that names E and shows the
binding above. No implicit `:any` or later use fills the gap.

* [Syntax and precedents](artifacts/precedents.md) explain the choice of
  annotation slots and the cost of adding a new expression keyword.
* [The contract](artifacts/contract.md) defines lexical parameters, full
  application, substitution, regular recursion and nominal identity.
* [The 24 proposed outcomes](artifacts/construction-matrix.md) cover four
  cases in six contexts. They describe expected future behavior.
* [Release probes](artifacts/release-controls.md) and [independent
  checks](artifacts/independent/replay.md) cover 23 existing inputs and
  four additional controls. D-2612-RLST records the current native and
  Public disagreement for unsupported list-shaped returns.
* [Delivery](artifacts/delivery.md) assigns checks, paired lessons and
  explicit limits. PT-02 awaits operator review. PT-03–07 remain open.

## Historical contributor proposal · 9fb8ee0c

The following return predates integration and independent acceptance.
Its references to outstanding evidence describe that earlier checkpoint.

<details>
<summary>Original proposal and delivery notes</summary>

### Proposed close · Slice 02 type constructors and parameters

**Draft for planning integration · 2026-12-20.** This is a design return,
not an accepted language decision or an implementation close. The assigned
artifacts are ready for independent review and arbiter integration.

## Recommendation

Adopt the declaration shape `(type (Result T E) ...)`, with `T` / `E` as
owner-local proper-type binders and `:T` / `:E` as their field references.
Write type applications only in type positions, such as
`(:Result :number :string)`. Use typed `bind` for a complete constructor
instance when the surrounding expression does not determine every argument:

```lykn
(bind (:Result :number :string) outcome (Result:Ok 42))
```

The grammar fits the existing annotated-binding family, leaves constructor
calls unambiguous, and makes an omitted argument visible. A generic
application is not an optional suffix on a value constructor call. Existing
`the` is not repurposed as a general expression ascription form.

## Deliverables and disposition

| Concern | Proposed disposition | Evidence / next owner |
| --- | --- | --- |
| TC-01 grammar and compatibility | Proposed; owner decision and comparison remain for arbiter | [Contract](artifacts/contract.md); guide surface precedents and release hazards are in the arbiter's supporting artifacts. |
| TC-02 owner and parameter identity | Proposed nominal owner identity, exact lexical binder identity, proper-type kind, exact arity, simultaneous capture-free substitution, nested types, and regular same-argument recursion | [Contract](artifacts/contract.md), with positive and rejected recursion examples. |
| TC-03 constructor inference | Proposed four-case × six-context matrix: return annotation, parameter, branch join, explicit complete instance, no context, and conflict | [Construction matrix](artifacts/construction-matrix.md). No implicit `:any`; explicit dynamic evidence remains distinct. |
| TC-04 edge cases and routing | Proposed same-spelling owner separation, shadowing, nullary singleton typing, invariance, erased runtime arguments, conflict locations, and a minimal dynamic-boundary handoff | [Contract](artifacts/contract.md); S03 callable/effect rules, S04 interfaces, Project03 implementation, and paired Book/Guide delivery remain open. |

The matrix uses the intended source call syntax `(Result:Ok 42)` and the
existing qualified case names. Type applications are structural syntax in
type slots, not currently executable generic features.

## Evidence and verification status

Read the assigned S02 plan, prompt and ledger, S01's current-type and
selected-case controls, Arc10's promotion receipt, and the release-pinned
Lykn skill plus Guides 00, 05 and 06. The contract separates the actual
release substrate from proposed semantics. Existing native and Public
behavior does not establish generic field relationships or inference. A
list-shaped generic return annotation is not treated as supported merely
because it parses: the current observed routes disagree and do not establish
the requested contract. The arbiter's [release-controls](artifacts/release-controls.md)
will carry exact current probes and route those observations.

No source, compiler, package, guide, Book, planning tree, Git metadata or
commit was changed by this design work. No mock, fake harness, Python,
implementation, or new slice was created. The four-by-six rows are
contractual outcomes to test later, not results of running a generic
implementation. This scratch return has not yet received the assigned
independent Sol review or the arbiter's current-evidence and comparison
integration; do not mark canonical TC rows closed from this report alone.

## Receiving work

- S03: rank-1 callable signatures, parameter inference, callbacks, branch
  joins, explicit dynamic boundaries and mutation invalidation / revalidation.
- S04: trusted module declarations, import identity, versioning, erased
  arguments and any case for runtime reification.
- Project03: concrete compiler ownership and implementation gates, with
  actual positive and negative probes in both maintained compiler routes.
- Paired Book and independent reviewers in the receiving implementation
  slice: revise the assigned Book chapters and Guide 05, then verify checked
  and stripped output, diagnostics, rendered HTML and EPUB, and reader-facing
  explanations.

Do not broaden this recommendation to higher kinds, higher ranks, GADTs,
type classes, whole-program inference, arbitrary inline ascription, or
implicit generalization of unrelated bindings without a concrete consumer
and reviewed scope change.

</details>
