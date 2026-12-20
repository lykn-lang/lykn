# S03 independent verification

2026-12-20. **Accepted locally: QS-01–05 reproduced/reconciled.** Compiler
1cd0abf8fa8134c9852335ccac77a46ff59291d8, tree efc0cc66bf5ffdac12d6ba3704c5de094c04b67c,
paired with Book ef72051b51fe770bbf7d0bb58d941f2c22330b88. Opening a0ac2077;
predecessors c63d5f8b/2070462c. Canonical close remains arbiter-owned.

I fetched both exact commits into the authorized warm independent clones,
built locked/offline with own Cargo target/cache, and used actual Deno2.9.6.
Own CLI SHA256 fff07b523c2df4b00fb2e810af1ce5b92b22497ae40336ea94c79effd3cd275f.
Both clones are clean; both commits have the required contiguous trailers.
New authored evidence is under s03/cdc. Research logic is Lykn; no Python,
Node, substitute scripts, mocks, generated-JS edits or shared production writes.

## Independent results

| Evidence | Exact-head result |
| --- | --- |
| Singleton native/strict-Public matrix | 63 cases, zero failures |
| S02 primary, boundary and S01a repair matrices | 65 +18 +23, zero failures |
| Exact new Book blocks and controlled contrasts | 5, zero failures |
| Retained S02 Book examples/exercise | 7, zero failures |
| Analysis Rust units / occurrence marker / native CLI integration | 199 /1 /10 passed |
| Actual Book chapter wrappers | 7 +3 +2 +3 passed |
| HTML/EPUB | Built independently; EPUB integrity and content checks pass |

The singleton baseline passes on c63d5f8b. Initial61 prospective controls have
84 expected native diagnostic failures on that predecessor; two actual macro
expansion controls were subsequently added and pass baseline/final oracles.
The retained S02 primary changes only its explicitly approved Toggle singleton
decision. Other fielded, any/root, legacy, scope, capture and ordering rules
remain unchanged. Final JSON reports are target/accepted-singletons.json,
accepted-matrix.json, accepted-escapes.json, repair-accepted-matrix.json,
accepted-book.json and accepted-s02-book.json.

The matrix covers direct, simple, grouped, scoped and namespace-alias values
in call/initializer/return positions, the whole family including fielded
siblings, frozen identity, both zero-case spellings, guards, wrong owners,
fielded functions, copied shapes, namespace shadows and legacy negatives.
Native check and both compile modes assert exact intended diagnostics; accepted
programs assert actual outputs/errors. Strict Public remains the real unchanged
route, including its current lack of singleton-origin coverage diagnostics.

The arbiter resolved the singleton-specific effect rule before implementation:
already-bound reads of one CaseRef are one instance and expire together.
Fresh resolved reads recover without reviving old aliases; an expired alias
can later expire freshly established evidence of the same case. Other owners
and sibling cases remain independent. All these controls pass, including
immediate qualified-read arguments, function-local/forward capture and the
distinction between argument evaluation and completed nested-call effects.

Actual expanded singleton origins diagnose; a same-text member under a shadowed
namespace remains unproved and reaches its defensive throw. Two added macro
controls initially reused one name in Public's shared macro registry. The
baseline and candidate duplicate-definition receipts are preserved as
target/public-macro-name-collision-{before,accepted}.json. Only the test macro
name was changed; fresh before/final runs pass. No compiler behavior was waived.

## Diff, migration and teaching

The existing compact occurrence marker now covers qualified value atoms as
well as call heads. Separate lexical maps admit only resolved local zero-field
values and retain the distinct invalid zero-argument-call rule. CaseRef hashing
agrees with existing equality: source-unit identity, owner and case key.
Current valid singleton reads share a representative generation; raw tracked
origin data permits re-escape through expired aliases. No spelling/span or arm
guess establishes a subject, and the existing coverage engine remains the
authority. No emitter, runtime layout or AST representation change was made.
Four identity/complete-match checked/stripped JS comparisons with c63d5f8b are
byte-identical. No blocking source-review finding remains.

I independently located and checked the four direct-member census sites: the
complete Option:None match in type_test.lykn, the ADT fixture's Option:None
nested-pattern fallback, and its two ZeroForms fallbacks. Both whole source
units pass; before/final complete diagnostic transcripts are byte-identical.
The zero-argument-call check retains its exact distinct diagnostic. D-2612-MIXZ
is the separate registered bare/qualified-layout defect; no layout fix or
legacy-origin activation is claimed here.

Book review caught inspection calls expiring the alias before the claimed
proof. The frozen lesson now matches first, then inspects frozen identity.
Its omitted sibling is in expression position, avoiding old root compatibility;
wrong-owner rejection remains authoritative despite a fallback. The real
extractor supplied the exact blocks. I executed them, removed the Reading Value
row from the complete listing as a controlled negative, and measured a Public
fallback contrast. Guide05 and §§10.2/10.6/10.7 describe the bounded new rule.
Native-only negatives remain explicit text specimens pending Public coverage.
Real HTML/EPUB rendering used the genuine cached badge; the existing Mermaid
version warning is nonblocking. Rendered-content/archive checks are not a new
visual-design audit.

The full make-check and whole-corpus/package/staged gates are arbiter-owned.
I reviewed s02/target/s03-01-check.log ending All checks passed, including the
actual macro gate,1818 tests(121 steps) and491 docs. Frozen-census/changes.json
is empty:430 sources and978 prior examples have zero material delta, with81
diagnostic-group reorderings only. Paired-final/delta.json retains all978 and
adds one successful §10.7 block, giving979. The arbiter independently attests
built/staged80+145 byte-identical observations, five package checks,21 expansion
checks and the same chapter gates. These are reconciled arbiter results, not
claimed duplicate CDC executions.

QS-01 baseline/inventory/red controls, QS-02 transfer/defensive behavior,
QS-03 actual migration and prior regressions, QS-04 paired executed/rendered
teaching, and QS-05 independent review/hand-off are satisfied locally.
S04 must start from this exact pair and preserve the singleton generation and
S02 barriers. Joins/helper/imported results are not inferred here. Public
parity and conversion of native-only Book negatives remain S06 work.

Retain this record, retrospective, baseline.md, all Lykn replay/request sources,
compact final JSON/logs and the macro-name setup receipts. Bulk clones, binaries,
caches and generated output may remain scratch. Canonical transfer/reference
alignment and planning edits remain with the arbiter. Main singleton and
primary helpers take R L D W PHASE; boundary uses a non-before phase for the
accepted S02 oracle; repair takes R L D repair-PHASE W. Book helpers use the real
extractor report from make-book-request.lykn. Keep real Public W and own caches.
