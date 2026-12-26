# Saved composition and partial application

[Design](../slice04-saved-composition-and-partials/slice-plan.md) ·
[Release baseline](s04-baseline.md) ·
[Independent review](../slice04-saved-composition-and-partials/cdc-verification.md) ·
[Composition packet](s04-composition.tar.gz)

## Source for review

Use an immediate thread for a value already in hand. When the next
value will arrive later, save the computation. An explicit closure
shows exactly which parameters are open and where each one goes.

```lisp
(bind (:function (:number) :number) scale (fn (:number x) (* x 1.8)))
(bind (:function (:number) :number) shift (fn (:number x) (+ x 32)))
(bind (:function (:number) :number) fahrenheit
  (fn (:number x) (-> x (scale) (shift))))
(console:log (fahrenheit -40) (fahrenheit 0) (fahrenheit 100))
```

All three examples of conversion (immediate, closure and helper) aim
for `-40 32 212`. When callers supply the stages, a local helper
makes the agreement about the intermediate type especially easy to see.

```lisp
(func (pipe A B C)
  :args ((:function (:A) :B) first (:function (:B) :C) second)
  :returns (:function (:A) :C)
  :body (fn (:A value) (second (first value))))
(bind (:function (:number) :number) scale (fn (:number x) (* x 1.8)))
(bind (:function (:number) :number) shift (fn (:number x) (+ x 32)))
(bind fahrenheit (pipe scale shift))
(bind (:function (:number) :boolean) at-boil (fn (:number x) (= x 212)))
(bind at-point (pipe fahrenheit at-boil))
(console:log (at-point 100) (at-point 0))
```

Here a saved result is itself an input stage. The expected answer is
`true false`. Swapping the stages of `at-point` would pass a boolean
to a numerical function. That is an error even before invocation.
The helper is lesson-local Lykn. Use explicit closures for partial
application at any position. Bind expensive fixed arguments before
creating the closure, and put reads inside the body for live state.
A wrapped method can preserve its receiver. An underscore consumes
an argument without naming it.

I recommend teaching the closure first and keeping the binary helper
local through reader review. This experiment needs no new special
form, automatic import, application placeholder or distributed package.
No new declaration, re-export or import-resolution surface was proposed.
The test subjects are local source functions. A package-size or alias
guarantee would need a separate real package and consumer. The measured
browser cap is for the compiler. A saved closure still has ordinary
function creation and invocation costs. No zero-allocation or optimizer
claim follows.

## Why the candidate changed

- Initial native evidence extended into direct generic bodies. In
  `initial/rigid.log`, product and equality produced 4 and true while
  Public and browser rejected the same definitions. Correction 01
  confined both new rules to exact callable proof. The returned
  function and its saved application still work.
- A nested bad call hidden inside string conversion passed native
  static checking and threw only with assertions enabled. The stripped
  result was `false false`. See `scalars/inputs/wrong-nested.lykn`
  and the paired `operand` controls. Correction 02 requires primitive
  input evidence for String and template in precise callbacks, whether
  or not another operation consumes the result. This intentionally
  tightens native checking for exact callbacks that previously accepted
  unproved values. Broader ordinary coercion remains separate.
- The initial scorer predicted two outputs for `stages/ok`, which
  invokes its predicate once. The single value is true. The original
  scorer and its output are retained. `score-reviewed.lykn` changes
  only this expectation. The release already failed to compile that
  program, so the original failure count stands.
- Reading the three actual partial outputs caught a separate lost
  return on the name `label`. The original eight routes have zero
  process failures but the output comparison fails on exactly Public
  and browser. The lesson uses an ordinary descriptive helper name.
  See D-2612-LBLR and the five minimized controls.
- The first committed candidate failed the repository lint gate
  on the lesson's intentional shadow. See `gate01/check.log`.
  Correction 04 changed the local comparison name and the expected
  printed label. Lexical shadow controls remain in the independent
  tests. No lint rule was disabled.

## Reading the four routes

Every source has one native check and four observations, native checked,
native stripped, Public and browser entry under Deno. Successful code
executes under Deno. The browser compiler is tested here, not a browser UI.
Counts below are for the lead's runs only. The CC and CDC checks overlap.

| Lead population | Sources | Expected executions | Expected compile rejections | Inspected separately |
| --- | ---: | ---: | ---: | ---: |
| Six original groups | 115 | 196 | 208 | 56 |
| Temperature and numeric endpoints | 15 | 32 | 28 | 0 |
| Conversion operand pairs | 26 | 32 | 72 | 0 |
| Revised chapters and guide excerpts | 13 | 52 | 0 | 0 |
| Threading and saved-composition lessons | 2 | 8 | 0 | 0 |

Each scored group had zero discrepancies. The nested bad call rejects
at compile time even with assertions stripped. The first-stage error
skips later effects. A subsequent good call succeeds. The stage producers
record A,B at construction. Two uses add f,g,f,g. Fixing any of the three
parameter positions works with 0 and false. A captured cell observes the
new value, and a scalar snapshot keeps its old one. A host method needs
its receiver. Extra array callback arguments do not reach either stage.

### Additional controls and limitations

- The 552-record baseline audit covers the original six groups, temperature
  and eight spelling controls. It includes successful changes outside
  the scored contract. Of 120 new successful executions, 84 are the
  missing baseline cases, 32 are temperature and decimal bounds, and four
  are native-only exponent probes. Of the 43 remaining changed rows,
  36 retain rejection with more specific or later evidence, four are
  the JS halves of the two exponent probes with changed native check,
  and three are warning order. No unexpected diagnostic category.
- The 56 inspected observations cover the mutable assignment and throw
  formulations and four range cases. A property-write callback can hit
  the existing Public fence. Using a log preserves the observable effect
  across all four. The standalone conditional throw still exposes
  D-2612-THAR. The two native routes evaluate the small exponent, and
  the huge repeated input shows D-2611-NUMI clamping. The JS routes reject
  both in this exact context. A raw infinity argument and an oversized
  factor still fail the exact proof. Ordinary spelling differences remain
  D-2612-LNUM. The extra spellings do not count as cross-compiler support.
- The 19 `coerce` inputs confirm eight changed native exact programs
  across the two conversion forms. Unknown, array, unproved inline and
  any inputs now reject in both. The ordinary controls retain previous
  behavior, including a runtime error for a wrong ordinary call. A
  whole generic body using template directly retains its prior difference.
  The 11 `rigid` and three `inside` programs bound the separate generic
  body and local slot issue D-2612-GLCB.
- `label` and `objstmt` each isolate five subjects. Besides the lost
  return, a native expression statement starting with an object literal
  is vulnerable to being parsed as a block (D-2612-OBST). The skill
  uses a named receiver. Those separate fixes remain open.
- The 2,112 pre-S03 records show five swaps of known complete unused-binding
  warnings in contrast and inline. The stricter comparison retains those
  differences. The constrained comparator found no other change to
  diagnostics, emitted programs or runtime. All 340 S03 comparisons
  matched exactly. The same release-mode compiler ran these checks and
  the post-lint lesson checks.

## Local delivery

| Home | Verified input |
| --- | --- |
| Lykn | 6e5a5513 → bc8d8538 → 154f9fca → `ab1706abdd3a8cd8ba32b1c606db06c8a06ba738` |
| Book | 94d727e → `bf316209b6f28d79e959cf0849319338074c300b` |
| Source patch | `a24dd7ae6e02fb6ae20d374f109b104a81022c4fd07fe80360b1a5ec3e5f8340` |
| Book patch | `5b307bdf13d62978426abf2ff42c4894e50f2f31f2a1640a871cdf14788b557f` |
| Optimized CLI | `66cb5cf1fdf951e60843c5ccce263efb2f03e5f422abbd94646efd627fa6b05c` |
| Source, embedded and staged expander | `4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63` |

The first freeze quoted the lesson hash from CC attempt11. Attempt12's
formatted lesson matches bc8d8538 exactly. The final comparison revision
is c7ca7b9c (file hash) at 154f9fca. The lead isolated export began
with bc8d8538, retaining the source patch as `prelint.patch`. A first
checksum command still referred to `product.patch` and was repeated
with the correct name. The export then received the two lesson/test
changes in `correction04.patch` and the contextual test in
`correction05.patch`. All three paths match the final commit, as
does the cumulative diff. The CLI and staged expander are unchanged.
The 60 teaching runs were repeated with the corrected lesson.

Book project-context fences passed 551 of 551. Running the same CLI
from a standalone Book export yielded 550 of 551, the known
`testing` import in chapter 29 (D-2612-BK29). The Book test build
passed 15 tests. mdBook produced HTML and EPUB. The EPUB integrity
check passed and both outputs contain the saved composition example
and BAx result. A fresh filesystem producer enabled the real sample
and 13 skill checks. The source and Book remain on local task branches.

### Contextual Result test

The second full run recorded 1,994 passing tests and one failure at
`test/forms/contextual-callback-throw.test.js` (see `gate02/check.log`).
The old negative expected multiplication by one to fail. Correction
05 checks that the actual Result payload stays 6, retains the +1 and
−1 results 7 and 5, and tests zero as the negative. The other old
negatives are unchanged. The lead's separate nine-program `result`
run includes doubling as well, with 16 actual executions and 20
expected diagnostic results. The contextual file passed all five
tests and the neighboring file passed 32. Isolated documentation
passed 502 checks. Guide 06 removed one redundant, unbound version of
the slug example and retained the self-contained one.

Standalone Deno format checks still flag the existing test file layout.
Project-config Deno lint reports no-import-prefix and no-unversioned-import
on the unchanged first line in both versions. See `gate02/fmt-old.log`,
`gate02/lint-project-old.log`, `final/lint-project.log` and CC attempt15.
This change keeps the surrounding test convention and leaves the
repository's import policy alone. No lint rule was disabled.

### Final checks on ab1706ab

- `make check` passed. Rust ran 2,478 in 70 suites with none filtered or
  ignored. The language suite passed 1,995 with 121 steps. Documentation
  passed 502. The committed citation check covered 66 documents and
  601 historical citations. The separate overlapping publishing target
  passed 836 in 54 suites with 91 filtered.
- The original and revised threading examples emit identical declarations,
  including stripped mode (SHA-256 prefix 77fedf8e). The saved-composition
  lesson emits no declaration. See `final/export/target/p21-lead/declarations`
  and the generated-declaration consumer checks in `final/check.log`.
- With pinned Deno 2.7.7 on aarch64 Darwin, DD-37 measured 116,866
  gzip bytes, 157 above S03 and 6,014 below 122,880. The historic DD-37
  reference measured 27,906 bytes. The existing package condition
  warning remains in the log. No package metadata or cap changed.
- The ten changed source paths were compared with an archive of
  ab1706ab. The optimized CLI matched the rebuilt executable. The
  expander matched the embedded copy and the fresh staged file.
- All five permitted corrections were used. Independent verification
  retained the 424 observations on unchanged implementation bytes and
  added 32 contextual Result rows and the affected five-test file.
  The [CDC report](../slice04-saved-composition-and-partials/cdc-verification.md)
  distinguishes eight historical boundary rows. No sixth pass, release
  integration, hosted S04 CI or reader decision is implied.

## Replaying the packet

Extract `s04-composition.tar.gz` into an empty directory. The archive
includes source inputs, captures, the two failed gate directories,
scorers, patches and logs, excluding compiler binaries and caches.
From `final` run these score-only commands with Deno.

```sh
deno run --no-config --allow-read=export score-reviewed.js export
deno run --no-config --allow-read=export temp-score.js export
deno run --no-config --allow-read=export operand-score.js export
deno run --no-config --allow-read=export readings-score.js export/target/p21-lead/readings/observations.json export/target/p21-lead/readings/expected.json
deno run --no-config --allow-read=export teaching-final.js export/target/p21-lead/teaching/observations.json
```

The independent scoring manifests are under
`target/p21-cdc/s04/{final,post05,override-check}/SCORE.md` in the extraction.
The archive was resealed after the supplemental override check finished.
Those eight macro-shadowing controls are separate from the main 456.
Two initial browser observations shared macro state and do not count.
The fresh browser process supplied the two required rejections.
The five lead logs and seven CDC results reproduced byte for byte. The
two cumulative patches matched their committed diffs. The initial
planning link check preceded creation of the packet. It was repeated
with the archive in place. This replay verifies saved observations.
The live runs used the exact sources and compiler identified above.

Packet SHA-256
`1db3d6fbbf7ee989b329a0d30bca3095e0ff4ed9468941e3f094bfb4fe233b9a`.
