# Slice 11 compiler and Book re-pin, and migration boundary controls

Compiler `124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb` and Book
`a83053c500fed491f9fe17c513179dd235c55ac9`. Dedicated source task
`codex/s11-local-qualified-adt` and Book task
`codex/s11-local-qualified-book` are based on these pins.

## Refreshed release baseline

`make fresh-artifacts` built the actual optimized binary and built
`lang`, `browser`, `testing`, `htmx` and `consl` from the pinned
checkout. Its CLI had SHA-256
`4033aad6ff81fb2a2f5e0cf7c8fc7302c928db2ec56186bb401ffa7c9e7f61a4`,
equal to the earlier guide-only parent build. The actual public helper
in the build directory matched its canonical file.

`make check` exited 0. The log records 2,190 Rust tests across 60
result groups, 1,765 JavaScript/Lykn tests with 98 steps, and 487
compiler documentation blocks. All six M6 populations and 20
materialized byte comparisons passed. These are baseline results.

All eight [scoped witnesses](release-preflight.md#direct-replay-of-current-behavior)
reproduced in native check, native checked/stripped, public Source
and browser compiler using the freshly built package import map. The
pinned Book passed 24 exercised `lisp` fences in Chapter 10 and §14.3.
The first attempt could not write the CLI's default ignored doctest
subdirectory in the managed task checkout. The exact command then
passed with approved access. There were no Python scripts.

## Source and export controls

| Control | Observed on the refreshed compiler | Acceptance requirement |
| --- | --- | --- |
| Qualified member use with an over-applied fielded case, direct call of a zero-field case and unknown case | All five compilation/check routes allow the file. The invalid calls are inside an uncalled function, and the program prints `compiled`. | Isolate the three constructs as separate static rejects in the candidate. Exercise native checked/stripped and public/browser, and keep a detached function arity control. |
| Two owners each declaring `Shared` | Native check and both compile modes reject duplicate constructor. Public and browser emit conflicting declarations, and Deno rejects the duplicate identifier. | Keep both cases owner-relative and use distinct runtime owner tokens. Select either case with the correct qualifier. |
| Lowercase alias with same-spelled cases and nested typed field | Native rejects duplicate `Text`. Public and browser reject the lowercase qualified pattern as unrecognized. | Candidate local witness must print `hello`, `fallback`, `fallback`, `missing`, `true`, then `checked TypeError` in checked routes. Native stripped should print `checked plain` as the last line. Match dispatch still rejects plain and foreign values. |
| Qualified roots owned by different declarations | Native checked/stripped, public and browser allow the match with `First:Packed` and `Second:Filled`, then print the fallback `0`. | Reject the match at compile time with the accepted mixed-root diagnostic despite the wildcard. Test the valid nested distinct-owner case separately. |
| Nominal nested payload and getter ordering | All four output paths print a fallback with no getter or guard events, then a second fallback even for a throwing accessor, because the qualified root misses. | The candidate should read payload and value once per reached clause. Expected first line is `hello payload,value,guard,payload,value`; the second line is `foreign throw true`. Prove the selected clause's original foreign exception propagates. |
| Ordinary builtin annotation with a same-named value binding | A genuine dynamic string passes as an ordinary bound value. Native checked, public and browser print `ordinary alias 7` then `annotation error TypeError`. Native stripped prints `accepted ordinary alias` after the first line. | Preserve builtin `:number`; pair it with future `number:Text` on a known owner alias and a differently named nominal annotation, including parameter, field, return and bind sites. |
| Scalar local annotations at a parameter, bind, return and constructor field | Actual native checked/stripped, public and browser evaluation accept both the declared value and a plain object with the same tag at every site. | Reuse the current scalar boundary staging. Checked results accept the nominal value and reject the plain input at all four sites. Stripped results retain the ordinary value behavior. |
| Single ordinary selected object formal | All four runtime routes print `accept hello accepted:get,body`, `plain plain plain:get,body`, and `throw Error true throwing:get`. | Retain one getter read and exact thrown identity. With nominal guards enabled, the plain value fails with TypeError before the body. Stripped output retains the plain branch. This witness crosses no iterator, default, rest or formal/body overlap. |
| Unregistered PascalCase pattern against a structural object | Default public Source and browser print `7`. Native compiles but then attempts to read an unbound field binding and exits 1. | Preserve deliberate public structural compatibility. Keep separate from declared ADT migration. The shipped strict public regression is `test/forms/language-surface-runway.test.js:240–268`. |
| Native inline-exported producer and a real named-import consumer | Source with fielded `Accepted` and zero `Rejected` compiles to flat named exports. A separately compiled Lykn consumer prints producer result `7` then `9 Rejected`. Companion DTS exposes structural `Outcome`, `Accepted(count: number): Outcome` and `Rejected: Outcome`. | Preserve this exact output during non-emitting preparation. Candidate local activation must use honest owner-based tests. Hold integration of a changed public export surface on matching S12 JS/TS ABI and actual consumer verification. |
| Multi-case inline export on public/browser | Public/browser reject the two-case `export (type …)` producer with “expression slot must expand to a single form”. Native compiles; qualified runtime calls have no owner namespace yet. | Exercise a same-unit multi-case inline producer explicitly. Keep exact existing one-case, expansion and recovery controls. Do not count the historic preparation as successful multi-case public emission. |

The initial builtin probe used an undefined `list` function in native
runtime and a statically mismatched literal bind in public compilation.
It does not establish precedence. The corrected dynamic witness above
uses an ordinary lexical value and calls the same typed function with
a valid number and a dynamic string. The future nominal alias extension
requires the exact owner binding to be active.

## Integration disposition

The actual pre-feature two-module example demonstrates a current native
JavaScript and declaration contract even though the local tracked lib
surface has no identified ADT consumer. Keep the accepted S01
no-flat-binding contract and the separate strict-public structural fallback.
Retain the legacy JS/DTS oracle in non-emitting preparation, and use the
candidate owner namespace consumer as the intentional migration oracle.
S11 local task work and S12's public ABI need a composed integration
gate before a release that changes those exports. This disposition does
not widen S11 to imported graph identity, ABI publication or S13 purity.

Some retained tests need a deliberate semantic migration. The
`adt-exported-fields`, `adt-unexported-fields` and
`adt-pattern-correctness` fixtures use same-tag plain objects with
accessors to prove field order. For the nominal arm, create the
declared instance and replace its configurable payload properties
with those accessors. Run a separate plain object or foreign-owner
fallback so the order proof cannot become a nominal false positive.
The strict public `Legacy` test remains independent.

The current public test for a root inline type binds a value using
`B1ExportedCase` before its declaration. Its old flat fielded
constructor is a hoisted function. Migrate the positive test to
resolve and run after initialization, preserve a private proof of
the forward type annotation, and add the explicit qualifier TDZ
negative. Those are distinct behaviors in the accepted contract.

Scratch exact pins, generated artifacts, logs and raw commands are under
`/private/tmp/lykn-s11-execution/root` and the source task checkout's ignored
`target/s11-baseline`. Assigned census and independent review retain
their own denominators and conclusions.
