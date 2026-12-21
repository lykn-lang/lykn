# L1 final independent verification design

Own only CDC scratch. Start execution only after the arbiter supplies a frozen
compiler/Book pair and matching real build/binary hash. Preserve the baseline
in `target/baseline.json`; write candidate outputs to a fresh target directory.
Use the actual real routes and Lykn helpers, not a second implementation of
resolution. No product edits, build contention, mocks or Python.

## Pin and routes

Record exact clean/dirty source identity, binary hash, Public/built/embedded
consistency and Book commit. Run all sources through native reader/formatter,
native check, checked/stripped compile and fresh-process strict Public/browser
compilation. Execute every successful generated program in a fresh Deno
process. Treat non-strict Public as its own legacy-mode contract: preserve
the real flat control and do not claim qualified namespace support there.
Reuse `compile-public.lykn` for process isolation and the baseline probe method,
supplying the actual candidate binary/config. Preserve unexpected statuses,
diagnostics and runtime errors as observations rather than changing the oracle.

## Discriminating schema population

Keep malformed-schema tests declaration-only. A module-level executable-use
barrier must not substitute for binder/field/application/recursion diagnosis.

| Property | Positive control | Negative / actual distinguishing reason |
| --- | --- | --- |
| Ordered identities | Result<T,E>; two owners each bind T; exact-spelling binders a-b/aB; phantom unused slot | Duplicate T, owner collision, builtin/keyword/qualified/wildcard binders and empty head rejected at the binder/head |
| Shadowing | Book monomorphic T plus Box<T>/Parcel<A>; binder-only U and full alpha-renamed U variants | Sibling parameter capture/free U must name the unresolved field type, not a generic module failure |
| Forward owners | Acyclic later generic owner in a nested field application | Unknown owner must be distinguished from a present owner with wrong arity |
| Proper kinds | Nested Result<Option<A>,string>; supported primitive leaf arguments including symbol/bigint/promise | Primitive/parameter applied as constructor; :void field; bare generic owner; empty/missing/extra arguments. Require relevant owner/count/kind in the diagnostic |
| Regular recursion | List<T> tail List<T> | Changing Bush<Option<T>>, swapped Pair<E,T>, cross-owner cycle; reject for recursion/cycle, not an unrelated head error |
| Field/case shape | Ordinary typed fields and zero cases | Missing field type/name, duplicate/normalized collision, reserved tag field; preserve monomorphic compatibility separately |

Use real native analysis tests to inspect owner handles and ordered binder slots
before erasure. Alpha-renaming or same-spelling examples alone cannot prove the
internal identity representation. Require native span assertions and real
native check/compile diagnostic locations. Public reader lacks native spans;
do not invent a location guarantee for that API.

## Stage and syntax-role population

Begin each unsafe-use specimen with a schema independently proved valid, then
add only the one unsupported use. Require an intentional staging/use diagnostic
across check, both native modes and strict Public/browser, with no output file
from rejection:

* Direct Box:Wrap call and phantom singleton access.
* Alias `(bind wrap Box:Wrap)`; dynamic `(get Box "Wrap")`; bare Box value;
  namespace/type/case exports; bind/parameter/return applications.
* Generic declaration inside a function, class method, branch or other nested
  code position, with and without an unrelated monomorphic ADT in the module.
* Source-preserving and generated macros: assess against the arbiter's explicit
  direct-module staging policy. A generic type-name error or QKEY keyword loss
  cannot stand in for the agreed stage reason. Preserve ordinary existing
  macro behavior and do not infer support from a malformed expansion.

Contrast actual data and monomorphic programs: quoted `(type (Box T) ...)`,
the existing `(type "number")` raw-object macro fixture, class method named
type, let binding named type, shadowed ordinary type call, kernel escape,
legacy unknown field name, real monomorphic owner T, old keyword/named returns
and L0 unsupported list-return/function-name controls. Fail only genuine code
declarations; do not broaden spelling-based recursive scanning.
For quotation or other historically unsupported execution forms, preserve the
actual baseline result rather than introducing new quote/runtime support.

## Output and Book checks

For each standalone generic schema compile with `-o` to a **fresh** output path
in both checked and stripped modes. Inspect actual JS and any `.d.ts` sidecar:
no generic constructor implementation, runtime owner/parameter variable,
unjustified value/type export, or stray declaration-file body may appear.
Absence of runtime use is insufficient: the compiler can accidentally emit
invalid TypeScript even when JS is empty. Run real `deno check --no-config
--cached-only` on any declaration output when appropriate, and inspect content
even if there is no sidecar. Existing monomorphic outputs and package exports
remain separate positive controls. Do not mistake a stale sidecar for fresh
emission; never prepopulate output paths.

Extract exact Book lisp fences from the frozen §10.2/§10.8 source using a Lykn
helper. Keep the explicit skip negative separate from runnable schemas and
concrete programs. Verify full source equality, correct incomplete-Result
rejection and repair, binder-only/full alpha rename, regular recursion and
concrete outputs. Reinspect actual final HTML/EPUB if the Book changes after
b5bf4d1. Retain `book-review.md` content evidence only if unchanged and applicable.

## Gates and row walk

Inspect actual final repository/Book/package/bundle gate logs, selected-test
counts, warnings and exact candidates. The browser budget remains 92,160 gzip
bytes with the established measurement. Do not rebuild concurrently with the
arbiter. Reproduce focused native/API/runtime claims independently and clearly
attribute full gate execution to its actual runner. Walk LT-01–05, distinguish
retained original observations from fresh candidate checks, and leave all L2,
producer, imported-interface, human and promotion/publication gates separate.
