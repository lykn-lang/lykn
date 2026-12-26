# S01 retrospective

Sol CDC, 2026-12-26. Luna authored the private explicit-implementation reference;
the lead authored the typed/static selection comparison. CDC read the actual
sources and reproduced the bounded semantic, typed, collision and import
witnesses. The delivered result is an executable comparison and a scoped
design handoff. It is not a shipped language-level join or shared library API.

## What helped

Separating execution from static proof was essential. The broad common control
could show one mechanism across Option, Result and Writer, original Err identity,
deferred calls, zero and meaningful noncommutative outputs without claiming
generic dispatch. The precise lead reference then established checked explicit
implementation passing and the family-specific saved alternative independently.
The cross-family bridge exposed a remaining design obligation: a typed M→N
adapter can be valid while failing the fixed-context contract for monadic bind.

Writer's distinct arithmetic and note order made the continuation useful.
Adding a separate Writer call trace before freezing the reference covered all
three owners' construction behavior. CDC's single-expression reversed-notes
mutant ran successfully yet failed the exact-output oracle on every route.
That is stronger than treating a successful exit as semantic proof.

The operator collision controls turned an abstract naming concern into actual
consumer behavior. Unbound shifts and assignment remain real JavaScript
operations, including silent `0` when functions are shifted. Imported aliases
work lexically. The non-operator lexical alias control reproduced the same
native/JS difference, preventing a false operator-specific diagnosis. These
findings support the proposed opt-in boundary while leaving its implementation
mechanism for the appropriate design owner.

## Difficulties and calibration

Prototype attempt01 and attempt02 were both working; attempt02 improved
observability. No substantive implementation correction was issued. CC's
negative scorer deliberately failed, as specified, and is not product failure.
CDC nevertheless repeated a previously known helper mistake: using a computed
receiver form before binding the intermediate split array. The generator
failed native compilation, its attempt/log were retained, and the local binding
repair succeeded. This recurrence is in tooling syntax, not evidence of a
compiler defect or an implementer model limitation.

The separate control and typed references must not be composed into a stronger
claim than either supports. In particular, CT-02 preserves the original Err,
but the checked generic Result reference reconstructs its Err case. Missing
and duplicate names are admission controls, not an implemented resolver's
missing/ambiguous evidence checks. Raw arithmetic import success does not
establish imported ADT/type-owner capability. CDC made these qualifications
explicit in review and verification rather than silently accepting broader
wording.

## Follow-through

Earlier slices recommended complete outputs, distinct attempts and scoped
evidence. This comparison retained complete stdout/stderr, meaningful failures,
wrong-output controls and actual backend differences. The exact runtime and
proof shapes remain visible. The planned consumer of this evidence is the
Project03 design and Project21 implementation decision; later use remains to
be observed rather than presumed. No full-gate or publication claims were
borrowed from the preceding release.

For the next bounded design, preserve a three-way distinction: what the source
means, how an implementation is selected, and what the checker proves. Carry
fixed context/error identity, imported owner authority, ordinary lexical
shadowing and unchanged shifts into its discriminating tests. Use the working
typed family-specific closure as a real control rather than assuming a larger
type system is necessary. This is a recommendation to the lead/design owner;
it grants no compiler work.

For CDC tooling, use the already verified intermediate-binding pattern rather
than reintroducing a known unsupported form. Keep source-review population,
fresh replay population and lead-only supplements separate in the manifest.
The cost of review was bounded to the named programs; the final raw-import
supplement was explicitly excluded from CDC replay instead of inflating the
independent denominator. There is no framework amendment, benchmark result or
provider recommendation from this one comparison.
