# Embedded source census · CC completion

## Scope and result

Reviewed all 378 tracked Rust/JavaScript paths in the existing
`compiler-embedded-candidates.txt` manifest at compiler commit
`51bc61c1399a39a6bac515b865c99489242cccda`. The Lykn driver and complete
line-indexed receipt are `embedded-screen.lykn` and `embedded-screen.json`.
The screen reports 378 rows, with these dispositions:

| Lexical disposition | Files | Review result |
| --- | ---: | --- |
| No generic declaration marker | 337 | No generic source candidate to combine with a qualified match pattern. |
| Match/conditional marker, no generic declaration marker | 34 | Match and conditional source families are monomorphic or compiler implementation; not generic migration inputs. |
| Generic declaration text only | 1 | `test/forms/parametric-type-declarations.test.js`; positive and negative declaration tests, no qualified case pattern. |
| Generic and qualified case text, no match/conditional marker | 4 | Compiler analysis and generic construction/callable fixtures; qualified tokens are constructors/types and ordinary control-flow values, not match patterns. |
| File-level three-signal overlap | 2 | Manually separated by actual source-literal boundaries below; neither contains a generic ADT with a qualified match/conditional pattern. |

**Migration disposition:** no accepted production applied-match migration
was verified in this bounded lexical and expanded population. The relevant
concrete inputs are implementation and regression fixtures, including
deliberate negative controls. The executable L3 witnesses separately
identify accepted behavior to preserve or intentionally tighten.

## Correlation candidates and boundaries

The lexical screen deliberately flags file co-occurrence, not a semantic
match. It indexes physical lines containing a generic declaration marker,
`match`/`if-let`/`when-let`, and a qualified case token. Manual review of all
three-signal files found:

* `crates/lykn-cli/src/compile.rs`: line 757 is Rust control flow (`match`),
  not Lykn source. Generic declarations at lines 1844–1956 and 1987 onward
  are separate test strings. Lines 2035–2036, 2062–2072, 2125–2126, and
  2207–2214 exercise generic declarations with qualified constructors,
  including ordinary `if`-selected constructor values; none contains a
  `match`, `if-let`, or `when-let` pattern. Lines 1941–1956 and 2175 include
  intentionally rejected or quoted generic declaration controls, not live
  ADT matches.
* `test/forms/frozen-outer-producer.test.js`: `GENERIC_READING` at line 11
  and the generic `Crate` at line 121 are used with construction/producer
  operations. The match-like line 207 occurs in a separate monomorphic
  `source` template beginning at line 201, whose declaration is the
  monomorphic `Reading` at line 202. The generic source does not flow into
  that fixture; no generic match pattern is present.

The remaining four generic-plus-qualified files are
`crates/lykn-lang/src/analysis/mod.rs`,
`crates/lykn-lang/src/analysis/parametric_construction.rs`,
`test/forms/parametric-type-callable.test.js`, and
`test/forms/parametric-type-construction.test.js`. Inspection found
qualified constructors and type applications, not qualified case patterns.
The construction tests contain positive `if`/`cond` value joins and negative
branch-inference cases. They are not conditional-pattern forms. The
declaration suite includes accepted parameterized declarations and expected
errors (invalid binder shapes, fields, exports, and illegal expansion/use),
all of which remain as classification controls rather than migration work.

## Reproduction

From the pinned compiler worktree, with the cached Deno environment supplied
for this task:

```sh
./bin/lykn compile /private/tmp/lykn-f1-promotion.hRigSnmK/census-complete-cc/embedded-screen.lykn \
  --output /private/tmp/lykn-f1-promotion.hRigSnmK/census-complete-cc/embedded-screen.js
./bin/lykn run --allow-read=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x,/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project03-language-evolution/arc14-applied-adt-matching/artifacts/migration-census-evidence/reader-cc \
  --allow-write=/private/tmp/lykn-f1-promotion.hRigSnmK/census-complete-cc --cached-only --no-prompt \
  /private/tmp/lykn-f1-promotion.hRigSnmK/census-complete-cc/embedded-screen.js -- \
  /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x \
  /Users/oubiwann/lab/lykn/lang/.worktrees/planning/project03-language-evolution/arc14-applied-adt-matching/artifacts/migration-census-evidence/reader-cc/compiler-embedded-candidates.txt \
  /private/tmp/lykn-f1-promotion.hRigSnmK/census-complete-cc/embedded-screen.json
./bin/lykn test test/forms/parametric-type-declarations.test.js
./bin/lykn test test/forms/frozen-outer-producer.test.js
```

Both real wrapper test runs passed: 11 declaration tests and 11 frozen
producer tests. These runs support the classification of the concrete
positive/negative fixtures; they do not substitute for parsing every host
language string as Lykn.

## Evidence limits

The helper is a reproducible lexical screen over the full tracked manifest,
not a Rust/JavaScript parser. It preserves the distinction between source
lines and embedded Lykn literal boundaries; the two cross-file-signal cases
above were manually resolved against the actual source construction. It
does not decode arbitrary host escapes or prove runtime reachability for
every dynamic generator. The searched target spellings are the generic
declaration form `(type (Owner T ...) ...)` and qualified match or
conditional-binding patterns (`(match ...)`, `(if-let ...)`, `(when-let
...)`). Qualified constructor/value joins in `if` and `cond` are inventoried
as ordinary control flow, not misreported as matches. No literal population
outside the provided 378 tracked paths is claimed.

## Broader cross-check

The second screen accepts multiline, spaced and escaped-whitespace
declaration markers and collects match or conditional words independently
of qualified constructor spelling. It found seven generic-marker
files, 141 files with a broad match or conditional signal, and five
overlaps. The three additional signals were Rust `match` control flow
in `analysis/mod.rs` and `parametric_construction.rs`, plus the
JavaScript `output.match` assertion in
`parametric-type-construction.test.js`. The preliminary 31-file count
used ordinary ADT declaration spellings. The generic denominator is
seven.

[Broader helper](embedded-broad-screen.lykn) ·
[Compressed broad screen receipt](embedded-broad-screen.json.gz)
