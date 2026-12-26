# S01 independent comparison verification

Sol CDC, 2026-12-26. **The bounded CT-01–04 comparison is supported, with
the implementation and proof limits below.** This accepts the research
evidence within the assignment; it does not implement generalised operators,
accept the parent GC requirements or authorize compiler work.

## Source and independent method

The clean source task is `lang/.worktrees/p21-a02-composition`, branch
`codex/p21-a02-composition`, at
`692c6bdd68af301194035b292abb9db9dd527d0e`. Final status remains clean.
Only ignored scratch and assigned planning records were written by CDC/CC.
No source, Book, Git, compiler, package, shared build/stage or external changes
occurred. All new helpers and fixtures are Surface Lykn.

Luna implemented the CT-01/02 reference in `target/p21-cc/contexts` and
reported it in `verification.md` there. CDC read the actual final program,
both CC scorers and report, then copied its input into separate
`target/p21-cdc/contexts` and reran native check, checked, stripped, Public
and browser execution. The final control input hash is
`3dca25d44bd769eb5f13c493a78a98ac750cac808c85b5278e388ac01b6e9ba6`.

Private compiler/package copies match release CLI
`66cb5cf1fdf951e60843c5ccce263efb2f03e5f422abbd94646efd627fa6b05c`
and expander `4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63`.
Actual runtime is Deno 2.9.6, separate from the future pinned budget gate.
The lead supplied the typed/static witnesses and the durable
[selection comparison](artifacts/selection.md), all reviewed independently
as bounded below. The record does not substitute the lead's verdict for
CDC execution or treat earlier S05 gates as new Arc02 validation.

## Row dispositions

| Row | Independent disposition |
| --- | --- |
| CT-01 | Reproduced. One program contains owner-local Option, Result and Writer joins with one common explicit `join-using` and `compose-using`. No text/tag/reflection switch or registry selects the implementation. Trace arrays are local to `run` and only observe behavior. The common `:any`/`:function` boundary is explicitly an execution control. |
| CT-02 | Reproduced on all four routes. Construction traces are `0 0`; Option yields `Some:2`, `Some:5`, `None`; Result retains original Err identity, yields `Ok:0`, `Ok:8`, and later `Err:range`. Exact traces skip failed continuations. Direct join gives `Some:7`. Writer produces `8:first,second`, `2:first,second`, with reversed stages `10:second,first` and exact per-input call trace. A separately compiled one-expression wrong-notes implementation still runs on all routes and is rejected by the same full-output predicate on all four. |
| CT-03 | Bounded typed comparison reproduced. All twenty contract source variants were reviewed against the complete base or as distinct full programs; twelve requested programs across contract/linear/special/alternatives were freshly replayed: 48 observations, 22 executions and 26 relevant compile rejections. Wrong input owner, payload, fixed error and continuation output reject in the checked explicit shape. The three-owner precise join and fully typed family-specific saved functions pass all routes. Backend differences and captures remain explicit below. |
| CT-04 | Comparison reviewed and named boundaries reproduced. Ten collision/lexical programs give 40 observations: 28 executions, eight compile rejections and four expected unbound-Kleisli ReferenceErrors. Five import/bridge consumers give twenty executions. Provider rebuilt privately matches the lead's generated JS exactly. The proposed opt-in lexical, owner-authorized static-evidence boundary is a recommendation for review, not delivered resolution. Project03 owns compiler/evidence design; Project21 retains consumers and Project11 owns public Option/Result packages. |

There are **116 fresh route observations over 29 consumer programs/native
checks**. The provider is a separate producer compilation. Four rows are
intentional wrong-output runtime counterexamples, not compiler rejections or
successful requested operations. Four other rows are expected runtime errors.
All four CDC score JSONs report zero unexpected discrepancies. No full Make,
Cargo, browser-size or whole-Book gates were required or claimed for these
private prototypes. No product implementation correction was commissioned.

## What the typed evidence establishes

`contract/three` passes one checked generic join with explicitly specialised
implementation values for Option, Result and Writer. It prints `n=0`, `r=7`,
`w=5fg`. This is stronger than the deliberately broad CT-01 control and is
still explicit caller selection. `linear/combined` has precise family-specific
saved stages, without broad callbacks, and prints `n=0`, `missing`, `r=0`,
`early`, `later`, `w=5fg`. `alternatives/continue` succeeds through an internal
continuation-first helper. It does not change the settled value-first API.

`contract/named`, `special/option-chain` and `alternatives/scalar` pass native
checking and native execution but Public/browser reject their unproved callback
shapes. The scalar relay witness demonstrates the proof boundary is not
specific to ADTs or the symbolic spelling. `contract/generic-capture` rejects
the generic closure factory on stable-scalar-capture evidence across all four;
`contract/applied-output`'s explicit closure works on all four. These are
observed shape/evidence boundaries, not a diagnosis of their compiler cause.

The checked `imports/cross` bridge passes Option<number> into an explicitly
selected implementation yielding Writer<string>, printing `w=5g` on all four.
It is a valid checked adapter. Because generic `M` and `N` represent whole
types independently, this does **not** prove fixed context F for monadic bind.
The proposed owner/payload-slot/fixed-argument relationship addresses that
missing obligation without pretending it already exists.

Another separation matters: the typed reference `join-result` reconstructs
`(Result:Err problem)`, whereas the CT-02 broad reference returns the original
wrapped Err. The fresh CT-02 identity observation cannot be attached to the
different typed reference. Preserve original-case identity as an explicit
future proof/owner-contract obligation; this pass does not repair it.

## Lexical and import boundaries

All four inspected assignment emissions contain `box.value >>= 1;` and print
`4`. Unbound `>>=` with a property and function operand retains JavaScript
assignment behavior, printing `8` twice. Unbound `>>>` applied to two functions
returns `0` through JavaScript coercion, not a saved function. Unbound `>=>`
emits a missing `GTEQGT` reference and fails at runtime. Ordinary imported
arithmetic exports aliased to `>>>`, `>>=` and `>=>` instead print `9`, `8`
and `7`; the ordinary-name import control also prints `9`. These establish
lexical name resolution only, not owner dispatch or imported ADT capability.

`selection/lexical` and its non-operator `lexical-control` both fail native
construction-evidence checking and pass Public/browser execution. Therefore
that difference is not evidence of an operator-specific failure. Duplicate
`>>=` definitions are rejected as ordinary duplicate/invalid callable heads;
an unbound typed `>>=` initializer lacks construction evidence. Neither is a
test of an implemented ambiguous/missing capability resolver. The proposed
resolver's negative gates remain future obligations.

## Evidence, exclusions and ownership

CDC's exact-source population and diagnostic/stdout oracles are in
`target/p21-cdc/contexts/SCORE.md`, `typed-cases.json` and
`collision-cases.json`. Raw observations preserve every command/exit and
stderr without warning normalization. The twenty contract sources were
reviewed by reading the complete shared base, the complete diffs for each
derived variant, and the distinct short programs in full. Only the eight
contract programs named in `typed-cases.json` were independently executed;
the remaining lead routes are not promoted to CDC reproduction. Likewise
the final `fixed/` raw-import supplement remains lead-only and excluded.

CC attempt01 is retained as a working preview; attempt02 adds Writer traces.
CC's deliberately wrong expected reversal produces four FAILs/exit 1 as a
negative oracle check. CDC independently used a wrong implementation instead.
CDC's first counterexample generator failed compilation on a computed-receiver
form; the preserved attempt/log and repaired intermediate binding remain in
scratch. This is a tooling failure, not a runtime or compiler product finding.

The lead owns the canonical archive, ledger statuses, design reconciliation
and Git. CDC supports the narrow research handoff in `artifacts/selection.md`.
No higher-kind system, grammar, public import path, registry, compiler repair,
Project11 delivery, release or parent acceptance is inferred. Subsequent
implementation must have its own bounded design/authority and preserve the
legacy shift, fixed-context, error identity, lexical and backend obligations.
