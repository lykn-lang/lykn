# Independent L3 receiving census review

Reviewer: CDC context `/root/f1_promotion_cdc`. Read-only source review;
no compiler, Book or planning changes. Scratch report only. No Python,
mocked substrate or substitute compiler behavior. Authored runtime tooling:
none. Actual CLI/Public/browser/profile observations belong to the root
reviewer and must remain separately attributed.

Compiler: `51bc61c1399a39a6bac515b865c99489242cccda` at
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`.
Book: `cbe9970732d2a6f570c2abfdf5af66794b8f5370` at
`/Users/oubiwann/lab/cnbb/lykn`.

## Independently inspected seams

- `crates/lykn-lang/src/analysis/mod.rs:325`: construction diagnostics run
  before match-subject observations. `parametric_construction.rs:1-40`
  keeps ordered application terms private to that module.
- `analysis/match_subject.rs:39-45`: proved match facts carry owner and
  producer cases, without ordered type arguments. Occurrence identity is
  root/path, not source span alone; expanded nodes may share spans.
- `packages/lang/expander-core.js:3559-4044`: Public construction has
  private value facts. At line 3925 an actual macro call in a module with
  generic owners is explicitly outside L2. At lines 4283-4291 construction
  runs before Pass 2 expansion.
- `packages/lang/surface-type-context.js:447-480`: original match witnesses
  preserve subject, clauses, scope, occurrence and guard classification.
  Private prepared-unit inspection exposes closed owner/case identities,
  not a public applied-instance oracle.
- `parametric_construction.rs:615-618`: local callable-context checking
  deliberately does not promote a function result to constructor evidence.

These observations explain the current boundary. They do not prove future
L3 behavior or establish that the eventual inventory is complete.

## Independent preservation samples

- `lib/named-options/mod.lykn:31,54,101`: real monomorphic qualified matches
  on host-facing values, with explicit fallback and local validation.
- `test/fixtures/semantic-roles/match-clause-scope.lykn:6-21`: pattern binder
  named `match`, a guard/body use of that binder and a lexically shadowed
  `match` function; raw spelling counts cannot classify these uniformly.
- `test/fixtures/semantic-roles/adt-pattern-correctness.lykn:80-119`:
  structural, tagged-host and getter observation controls.
- `test/fixtures/semantic-roles/adt-pattern-macro-hygiene.lykn`: macro use
  inside statement, value, protected-return and conditional-pattern routes.
- `test/fixtures/semantic-roles/adt-exported-fields.lykn` and
  `test/surface/type_test.lykn:99-114`: legacy flat-constructor matches and
  explicit fallback on unproved formal input.
- Book `src/part2/chapter10/8-option-result.md:16-27,333-350`: the concrete
  Option/Result teaching remains monomorphic. Existing generic construction
  teaching elsewhere in the chapter is a separate population.
- Book `src/part2/chapter10/6-match-expression.md`: complete-family and
  deliberate compile-fail examples, local immutable aliases and let scope.

Embedded source populations require a separate accounting: actual generic
fixtures also live in `crates/lykn-cli/src/compile.rs`, native analysis
unit-test strings and `test/forms/parametric-type-*.test.js`. Source fragments
may compose with shared declaration strings and may be intentional negatives.

## Initial migration priorities

1. Preserve accepted monomorphic, structural, flat-constructor, imported and
   host behavior. Detect macro, quote, lexical-shadow and raw-kernel limits.
2. Add local applied patterns and paired Book teaching under Arc14 Slice01,
   with an actual writable mutation negative before typed projection.
3. Compose nested instances, guards, mutation and explicit restoration under
   Arc14 Slices02/03. Imported evidence, generic exports and arbitrary
   callable-result inference retain their existing owners.

Zero accepted production generic-match migrations may be a legitimate
inventory result, but needs the full classified denominator. A text hit is
neither accepted behavior nor proof of a migration. Future newly failing
sources cannot be reproduced before an L3 candidate exists.

## Applied-tail route split

Independently inspected root's exact `applied-tail.lykn` and emitted v1 Public
and v2 browser files under `census-root/target`. Root's actual run summary
records Public/browser stdout `14` in both profiles, with native rejection at
the generic pattern owner. Execution is root-attested; my review inspected the
source, generated artifacts and corresponding compiler paths.

The function takes `(:Reading :number)` and returns primitive `:number`.
Public `checkParametricConstruction` recognizes that applied formal through
`parseAppliedFunction`, then checks the body only under `if (callable.returnType)`
at `expander-core.js:3966`. A primitive return leaves that field null, so the
body is returned rewritten without the generic-construction walk. Native
`check_callable_bodies` checks every admitted applied-signature function body,
and its generic expression walk encounters the pattern head as an owner use.

The Public output performs runtime owner/tag matching and captures `grams`,
then checks the final primitive return. This is not ordered-instance payload
proof. Record the accepted Public/browser path as a route-specific regression
boundary (priority 0 compatibility finding), rather than claiming all applied
matches already reject or that L3 exists. The opposite split for generic
qualified matching on an explicit `:any` host formal must also remain visible:
root's native route executes its fallback, Public/browser reject earlier.

### Calibrated explicit return and quoted template

The documented statement-bearing shape `(do (return (match ...)))` succeeds
on all actual compiler routes in both producer profiles in root's calibrated
receipt, unlike the direct-tail split. I inspected the corrected applied and
monomorphic sources plus actual native/Public generated JavaScript. The
result retains runtime brand/tag projection and primitive return assertions;
success does not establish field-type substitution or full-family coverage.
Native `infer_expr` handles `do`, then treats `return` as abrupt without
walking its operand unless the separate expected-applied-return check needs
it; a primitive `:number` return does not invoke that applied-result check.
This accepted explicit-return surface is another preservation/migration
boundary and prevents the blanket conclusion that applied matches reject.

The calibrated uninvoked macro quasiquote contains a `match` but emits only
`console.log(23)` in inspected native output. It is quoted template syntax,
not an expanded match occurrence. The exploratory naked `quote` ReferenceError
and bare explicit-return SyntaxError belong to separately retained syntax
boundary probes, not to the calibrated return/quote controls.

### Discriminating safety controls

Root's calibrated final suite contains 25 sources and 205 route observations.
I inspected the additional exact fixtures and summary entries:

- Applied explicit-return with a missing sibling passes native check but
  fails at runtime on every emitting route in both profiles. Direct-tail
  omission is rejected by native's generic-owner boundary, but fails only at
  runtime on Public/browser.
- A `Reading<number>` field returned through declared `:string` passes native
  check, triggers a real checked/Public/browser return TypeError, and prints
  `7` in stripped output. The negative intentionally probes absent static
  field evidence; runtime rejection is not a successful static-language check.
- A real `Reflect:set` before explicit-return matching on v1 reaches the same
  checked/Public/browser TypeError and prints `changed` in stripped output.
  The selected v2 producer keeps the slot fixed and all emitting routes print
  `7`. This proves the profiles are behaviorally distinct at the actual field
  slot; it does not prove any nested referent stable.

These are concrete Arc14 ordering gates: establish the admitted subject and
instance evidence, complete-family coverage and correct invalidation before
adding concrete arm-local field facts. Route-specific existing compiler
acceptance must be captured in the migration list. Until a pre-F1 comparison
exists, this review attributes the observations to promoted F1, without claiming
F1 introduced them. Actual executions remain root-attested, not independently
rerun by this reviewer.

Root subsequently reports a real pre-F1 comparison using exact release
`c11e41bf` CLI SHA-256 `79adcd2b4a455025e7ecb527953f9f457b9d5aeb76dadb4fdb678ec332ebee83`:
all 125 ordinary-profile route summaries match promoted F1 on compile/run
status and exact first error/stdout. On that root-owned reproduced comparison,
the accepted-return coverage/runtime-contract gaps and native/Public tail
split predate F1; they are receiving L3 work, not F1 regressions.

Root also exercised actual kernel inputs separately: `examples/kernel/main.lyk`
is recognized and runs; existing `patterns.lyk` checks but native compilation
fails on its unsupported greeting binding pattern on both pre-F1 and promoted
compiler. Preserve that baseline/raw limitation separately from surface-match
or L3 failure classifications.

## Independent manifest and sample checks

- Exact `diff` of `compiler-sources.txt` against promoted Git's tracked
  `*.lykn`/`*.lyk` paths passed: 430 files. Its current reader receipt has 430
  successful parse rows, no parse-failure rows and no nonzero generic count.
- Exact `diff` of `book-markdown.txt` against promoted Book Git's `src/*.md`
  paths passed: 375 files. This is the source-chapter denominator; the Book
  repository has 383 tracked Markdown files in total.
- Compiler Git has 84 tracked Markdown files outside its source-language
  manifest. CC has been asked to cover guide fences separately or name the
  limitation. Its current scratch now includes a `compiler-markdown.txt`
  manifest, awaiting actual receipt review.
- The source reader counts five spelling-headed `match` forms in the exact
  `match-clause-scope.lykn` fixture. Full-file inspection identifies two
  actual matches; the other three are a pattern binder, its guard call and
  a lexically shadowed local function call. Its receipt is therefore a
  source-candidate inventory, not an expanded executable-match count.

## Pending review

The CC inventory, denominator, query limitations and migration conclusions
remain to be independently cross-checked. An early scan of
`census-cc/reader-census.lykn` found `find-generics` requiring an extra nested
list under the declaration head; sent to CC for actual reader calibration
before accepting its generic counts. CC corrected that logic, and the current
430-file receipt passed the manifest/sample checks above. Source `match`
candidates still require shadowed-form role qualification. Final expanded
and embedded completeness remain pending; the initial-start verdict below
does not close those gates.

## Initial verdict: receiving census started, implementation pending

The [migration census](../migration-census.md) is sufficiently grounded to
record this as a started receiving census on the exact promoted F1 compiler
and Book pins. It is not a completed expansion census or approval to implement
L3. I independently inspected the root reader and aggregation logic, matched
the compiler/Book source manifests to Git, and reran the existing real Lykn
summary artifact with the exact Deno executable
`/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/deno`.
The reproduced aggregates agree: 430 compiler source chunks; 519 compiler
documentation fences; and 549 Book fences plus one tracked Book helper.
The raw receipt records 873 tracked inputs, 1,499 successfully read chunks
and zero reader errors. Generic-containing chunks are respectively 0, 4
and 16; raw match heads are 96, 23 and 57. No chunk in these populations
contains both a direct generic declaration and a raw match/conditional-pattern
head. These are source-reader observations, not genuine expanded-match counts
or a proof that no generic match can reach an actual compiler.

The actual promoted probes and exact pre-F1 comparison identify the first
migration priorities: preserve accepted route/position behavior, then establish
complete-family coverage, instance evidence and mutation invalidation before
concrete payload substitution. Their known return/tail gaps predate F1.
The separate [Canopy review](canopy-review.md) found no ADT/match migration
site in its three exact pinned consumers. HTMX and embedded host-string work
remain first-pass populations with the limitations recorded by CC and the root;
no conclusion covers unseen consumer trees or independently composed fixture
strings. Full macro expansion/provenance, lexical role resolution, embedded
fixture completeness and the final migration/priority review remain open.
Slice01's separate Operator approval remains pending. No compiler, Book,
planning-source or L3 implementation change was made by this reviewer.
