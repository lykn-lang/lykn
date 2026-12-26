# S03 composition at 6e5a5513

[Contract](../slice03-returned-closures/slice-plan.md) · [Entry release](release-72d9a31c.md) ·
[Baseline](s03-baseline.md) · [Implementation](../slice03-returned-closures/artifacts/cc-execution.md) ·
[CDC review](../slice03-returned-closures/cdc-verification.md) · [Packet](s03-composition.tar.gz)

## What works

The direct local factory creates a value with one fixed signature. Its
implementation has to justify the declared result, including the other
arm of a constant condition. Plain and exact bindings, simple aliases,
local uses and an immediate call preserve the proof. Making two calls
to a generic factory can choose different types. Calling the same stored
function twice cannot change its type parameter.

```lisp
(func (keep A) :args (:A fallback) :returns (:function (:A) :A) :body
  (fn (:A item) fallback))
(bind once (keep 42))
(bind word (keep "word"))
(console:log (once 3) (word "tea"))
```

This prints `42 word`. A string argument to `once` fails statically.
The supported generic captures are numbers, strings and booleans.
A rigid parameter in the body is distinct from an ADT with the same
spelling. The generated code no longer asks a number to carry an ADT tag.
The nominal control retains its own runtime check.

The changed surface is source admission, diagnostics and lowering for
existing function signatures. No new syntax, runtime method, package,
declaration format or library API. The runnable lesson, Guide 06 ID-09,
authoring skill and Book chapter 7 teach the direct form alongside
the existing broad and stateful forms.

## Frozen identity

- Compiler task `codex/p21-a01-callbacks`, parent 72d9a31c, commit
  `6e5a551336a356f23af1d52fc05c6b9244021138`. All ten paths from
  `final/before.patch`, including the new example, match the committed
  diff exactly. Its SHA-256 is
  `0355ec21d79a7a2798931622c1e2a5c4564c950396c0cdf1e39820661f15adcb`.
- Book task `codex/p21-a01-book`, parent bce682b9, commit
  `94d727e6f87ad82788c684ef71e85337cf682655`. The 35-line addition to
  `src/part2/chapter7/4-closures.md` matches the rendered patch
  `c51473c10c29490073c36a82fdccf27145057e485545d8fdf96c41eafad40207`.
- Release-mode CLI `e0216d81dc0929ec4fe02dd6027ecacae5cf84716d31d5cc6abfb9ed83c06a6b`.
  Public, embedded and freshly staged expander
  `47466f81b3a743e7718d6ea0156e42d3cf49bccf511e8dbd7b1ed24c6248f500`.
  The lead replay used a clean Git archive, the built CLI copied to both
  observer locations and a private XDG cache. Public and browser entries
  ran in Deno. This makes no DOM or graphical-browser claim.

## Lead observations

Each source has a native check plus native checked, native stripped, Public
and browser compilation. Successful output runs in Deno. The check field is
shared by all four records, so these are 84 distinct checks and 336 route
observations. The lesson adds one check and four executions. Do not add
overlapping CC and CDC runs to those denominators.

| Population | Sources | Exact executions | Expected compile rejections | Inspected separately |
| --- | ---: | ---: | ---: | ---: |
| Original factories and extra | 48 | 76 | 100 | 16 |
| Lifetime, mutable, capture, held and composition | 34 | 40 | 48 | 48 |
| Construction effects, true and false | 2 | 8 | 0 | 0 |
| Runnable source lesson | 1 | 4 | 0 | 0 |

The two effect programs use a counter in the factory argument. The
true branch produces `42 5 1` and the false branch `40 3 1`. Each
stored result and its alias run after one construction. A separate
argument-effect probe yields `42 1`. The source lesson returns
`42 5` followed by `42 tea 42` on every route. A typed Parcel passed
through an alias gets an explicit stable-scalar diagnostic. Retain the
scalar positive and the rejection after a skipped call or an opaque
operation. An erased broad function cannot establish a narrow signature.

### Disposition of 64 inspected observations

- Original four sources. The outer-module offset and runtime-guarded
  exact adder lack static proof. With an infinite actual, native can
  reject at the argument. The separate arbitrary-offset definition fails
  even with actual 2. The broad guarded control prints `42 Infinity`
  then `finite offset required`. Explicit terminal return (NE-C05)
  still produces invalid native JavaScript in both modes. Public and
  browser reject it as opaque. Implicit final expressions are the
  supported lesson.
- Seven object controls. The Parcel-of-object attempts fail before the
  lifetime decision, with or without capture. Both object capture
  probes lack proved argument evidence. The plain object
  without capture shows the mutation. Writing the outer ADT directly
  trips frozen-write enforcement. None substitutes for the discriminating
  typed Parcel alias pair above.
- Five additional boundaries. Both compilers conservatively reject a
  parameter sharing the factory name. Rigid forwarding succeeds for 42
  and rejects Parcel. Ordinary factory forwarding and mutation inside
  the factory body succeed on native and meet the Public/browser effect
  fence. See [D-2612-FXCT](../../../backlog/discoveries.md#d-2612-fxct--factory-construction-effects-differ-across-compilers)
  before S04.

## Development history and wider regression replay

- The first extra observer lacked the warm Deno cache and stopped before
  any rows. The retry supplied the existing cache with cached-only access.
  The first debug snapshot caught the live public mirror mid-refresh.
  Its private diagnostic copy used the matching embedded file. The
  intake note and source delta are preserved. It missed 30 original
  targets and 16 supplemental rows.
- The second preview missed both JS greeter routes. The strict historic
  comparator and first classifier failed. The latter assumed a JS
  rejection implies native check failure, which the existing Any
  control disproves. The second classifier compares both statuses,
  allowing only message changes on otherwise identical rejections.
  Four generic-return routes improved and 26 rejections changed
  diagnostics. The team restricted the proof context and generic
  neighbour rule to avoid collateral changes.
- Preview three and final each meet all stated targets. In final, strict
  comparison with 72d9a31c reports 13 differences among 2,112 routes in
  36 families. Seven are reversals of exactly two known unused-warning
  blocks (D-2612-UORD). The unchanged release comparator handles those
  only, leaving 2,106 unchanged. Generic-return now runs and prints 42
  on four routes. Two typed-return JS rejections change only their
  diagnostics. No other runtime, emitted program or status differences.
  Both comparator exits remain 1. The independent historical classifier
  accepts these deltas and rejects its unchanged-baseline negative.

## Delivery

The precommit `make check` stopped at the Guide 06 link because cited
paths resolve at HEAD. The same patch was committed locally, then
`make check-cited-paths` passed (66 documents, 601 historical citations).

Full `make check` passed, including 2,476 Rust tests in 70 suites with
no ignores or filters, 1,990 suite tests (121 steps) and 503 docs.
The pinned Deno 2.7.7 DD-37 comparison on aarch64 Darwin measured
116,709 gzip bytes, 725 more than the 115,984-byte entry build.
That leaves 6,171 below 122,880. The build retained the existing
dependency condition warning. Source, build and committed patch were
compared again after the checks.

The Book with the staged Lykn project passed 547/547 fences. Standalone
reproduced D-2612-BK29 only, 544/545 before and 546/547 after. Chapter 29
needs the project to resolve `testing`. All four chapter 7 closure fences
passed in both modes. Book `make test-build` passed including 15 tests,
then `mdbook build` rendered HTML and EPUB. Inspected the two new code
blocks, sibling chapter links and stateful section in both outputs and
verified the EPUB archive. A fresh fs delivery with the committed compiler
identity printed `Hello from Lykn.` and all 13 skill fences passed.

CC reports late recovery of some truncated reading and reuse of the
same output directory in the first two runs. The logs survive, but
individual first-run outputs cannot be reconstructed from the second.
Final acceptance depends on the separately saved release-mode replay
and independent CDC checks. The initial CDC scoring helper stopped
during compilation, with that failure and the corrected rerun retained.
No earlier attempt is credited as an acceptance run.

The additional local `make test-publishing` target passed 836 tests
across 54 suites, with 91 filtered by the targeted invocation. Those
overlap the full suite. No release or package publication took place
for these task commits.

## Replay from the packet

The packet includes the baseline extensions, three development snapshots,
final committed evidence, lead and reviewer tools written in Surface Lykn
with their compiled outputs and the implementation logs. Binaries, caches,
build directories and package links are omitted. The first preview patch
records the source ahead of the embedded mirror. See its private intake
note before interpreting that run. Early preview patches exclude the
then-untracked lesson. Use the committed patch for the full candidate.

Extract the S03 packet and the `p21-release-72d9a31c/export` directory
from the [release packet](release-72d9a31c.tar.gz) into one empty directory.
Run these commands from that directory. The last two parameters of the
comparison programs are the original absolute roots recorded inside
diagnostics. No access to those directories is needed.

```sh
base=p21-release-72d9a31c/export
before=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-72d9a31c/export
after=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/s03/final/export
deno run --no-config --allow-read=final score.js final/export/target/p21-lead/factories final/export/target/p21-lead/extra
deno run --no-config --allow-read=final more.js final/export/target/p21-lead
deno run --no-config --allow-read=. final/compare.js "$base" final/export "$before" "$after" > strict-readback
test "$?" = 1
cmp strict-readback final/compared.log
deno run --no-config --allow-read=. final/compare-warnings.js "$base" final/export "$before" "$after" > reviewed-readback
test "$?" = 1
cmp reviewed-readback final/reviewed.log
deno run --no-config --allow-read=. historical.js reviewed-readback "$base" final/export
deno run --no-config --allow-read=. diagnostics2.js reviewed-readback "$base" final/export
```

Fresh extraction reproduced both lead scores, both comparison logs and
both difference classifiers byte for byte. The three independent scoring
programs from `target/p21-cdc/s03/final` ran with copies of their own
`data` directory and reproduced their JSON and logs exactly. The extracted
patches also match the two committed diffs. This verifies replay of the
saved observations. The live compiler executions used the source and
binary identities above.

Packet SHA-256 `72ef72dc3e054fd430ab16b38d8646a5f7713516f6f0f1713af49bfca97968e4`.
