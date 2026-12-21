# Independent L2 CDC preflight

2026-12-21. Reviewer context `/root/l2_cdc`, independent of the implementers.
Owned output: `/private/tmp/lykn-pt-l2.20yrFqgr/cdc` only. No compiler or Book
edits, shared builds, commits, promotion, Python, foreign helper language,
mocks or replacement implementations. Research drivers and validators are Lykn;
all child processes invoke actual pinned CLIs and compiler modules.

## Contract and stage boundaries

Pinned compiler `/private/tmp/lykn-pt-l1.d3UVPhLA/compiler`,
`06cc2343f3f611549720e494d20132f450d8d3d8`, clean branch
`codex/p03-a12-lexical-types`. Book `/private/tmp/lykn-pt-l2.20yrFqgr/book`,
`b5bf4d1ef7cdbe59b865e559625fb105646042ce`.

Read language/Book AGENTS, collaboration-framework 3.2.0,
project-management wayfinder, testing discipline, independent verification and
evidence-strength guides, source `skills/lykn/SKILL.md`, Project03
`artifacts/parametric-delivery.md`, Arc12 close, Project11 Arc03 S02 contract,
syntax decision and construction matrix, S04 acceptance, and Arc04 PA-02/05
and neighboring rows. Exact source contract remains authoritative; this is
reviewer acceptance design, not a replacement implementation specification.

C1: direct local generics, applied typed binds, literal payload inference,
contextual zero cases, ordered arguments and invariant completed values.
C2: nested and regular recursive constructors, exact normal joins and lexical
closure. Keep partial constraints until the initializer closes. A throwing
alternative contributes no constraint; an unreachable alternative must not
create a conflict. Missing arguments diagnose by owner and parameter, never
become implicit `:any`. Fresh explicit `:any` construction remains distinct
from widening a completed mutable instance.
C3, confirmed by parent: all eight return/parameter cells of the original
24-case matrix remain a separate gate after C2. Use direct local callables
with monomorphic signatures containing applied ADT types. Actual body proof
is required; no imported or declaration-only trust follows. Reserved cells
cannot count as delivered L2 acceptance.

Typed annotations check an initializer; they cannot cast an unknown/foreign
value into an applied instance. The nominal brand proves the family only.
An existing field is writable today, so an old constructor fact cannot
silently justify a later application after mutation or opaque escape.
Require rejection, current validation, or an explicitly held boundary until
the receiving effect-proof work exists. Keeping a value at a broader dynamic
type must not retroactively validate any aliases.

## Reproduced baseline

`probe.lykn`, `compile-public.lykn` and `verify-baseline.lykn` run 45 actual
sources through native check, checked and stripped compilation, strict Public,
non-strict Public and browser compiler API. Each Public compilation and emitted
program has an isolated real Deno process. `target/baseline.json` preserves
all command statuses, streams, source and runtime results. Independent local
validator: 270 semantic observations, 20 program executions.

All generic consumers reject at the L1 declaration-only boundary; these are
baseline observations, not passing generic negative tests. Both shadowed
`type` and `bind` ordinary calls compile and print 42 on every route.
Monomorphic ABI prints `true true true true true true symbol` on native
checked/stripped, strict Public and browser: namespace and None are frozen,
field descriptor writable/configurable/enumerable, singleton shared, brand
symbol present. Native stripped runs the intentionally wrong dynamic payload;
checked/native/Public/browser throw the real field guard TypeError.
Non-strict Public retains the known qualified-namespace ReferenceError;
track that mode distinctly rather than claim strict Source coverage for it.

The driver was improved after baseline capture to use `(Boolean 1)` / Boolean
0 as runtime branch conditions for join probes. This avoids falsely requiring
a conflict from an unreachable literal branch in final acceptance. The saved
baseline is valid for the L1 boundary and controls; its original source text
is preserved in JSON. One census helper initially used an unsupported
method-on-expression spelling; one validator had malformed parentheses and
multi-form cond clauses. These authoring errors were corrected before valid
runs and are not attributed to the product.

## Migration census

`census.lykn` invokes actual `git ls-files -z` and the real Public reader on
all tracked Lykn/kernel files, plus lisp/lykn fences in tracked `src/`, `docs/`
and `skills/` Markdown. Included skipped and negative fences. Source and Book
pins above yield 873 files, 1491 parsed chunks, zero reader errors.

41 list-first bind candidates divide into 37 ordinary `array`/`object`
destructuring forms and four applied keyword annotations, all in Book
`src/part2/chapter10/8-option-result.md` design previews. No supported applied
bind requires migration. Preserve destructuring and raw syntax/data roles;
recognize applications only in actual type slots. Six list-return controls
remain separately visible. This census does not discover type syntax hidden
inside arbitrary JS/Rust strings or run every macro expansion.

## Prepared final acceptance

`matrix.lykn` materializes the exact four constructor by six context matrix
as 24 real sources under `target/matrix/` and records each checkpoint. The
45-source driver adds invariant aliases, foreign input, writable mutation,
macro/source retention, shadowed calls, stage escapes and baseline ABI.

Final candidate review must inspect the actual implementation delta, rerun
all affected positive and negative populations, validate error reasons and
locations, execute checked/stripped products and inspect erased identities.
Do not accept a negative merely for any failure. Compare one/many
instantiations without duplicated owner namespaces/factories/singletons.
Measure the actual browser artifact at C1 against the operator-approved
96 KiB maximum, and retain full benchmark/repository/guide/Book evidence.
No acceptance verdict or release/promotion follows from this preflight.
