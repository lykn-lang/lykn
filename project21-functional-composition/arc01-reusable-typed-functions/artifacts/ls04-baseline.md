# Exact local signatures at the release checkpoint

[Assignment](../slice02b-local-stored-signatures/cc-prompt-ls04.md) ·
[Release](release-4d6dcb27.md) · [Packet](ls04-baseline.tar.gz)

The dedicated codex/p21-a01-callbacks worktree at
lang/.worktrees/p21-a01-callbacks starts at 4d6dcb27. The isolated
lexical export of 6f6a68bb plus the verified native patch has the
same source and release CLI as 4d6dcb27. It serves as the baseline for
both compiler families. Only the early diagnostic named js-early
uses newer staged code. The 335-entry packet has SHA-256
`bfd7e8085f64c90678d28ea2b62e57cb8c80202ef73e76d027b0cca8f612bba6`.

## The key contrast

```lisp
(func answer :args () :body
  (bind (:function (:number) :number) step
    (fn (:number n) (+ n 2)))
  (bind next-step step)
  (? true 42 (next-step "tea")))
(console:log (answer))
```

Both native modes print 42. The stored signature requires a number
even when this call never runs. Public and browser reject the bind
shape before they can check the call. They also reject the valid
version. Calling with the wrong input directly can print tea2 after
stripping. An omitted argument can give NaN. These failures establish
why the oracle distinguishes signature checks from binding syntax,
runtime assertions and observed return values.

## Baseline

Every source runs on native checked and stripped, Public and browser.
For the first two sets, each shape runs both alone and beside a generic
Parcel declaration. The last set uses its own surrounding definitions.

| Set | Expected success | Required diagnostic | Structure only | Disagreements |
| --- | ---: | ---: | ---: | ---: |
| local | 64 | 88 | 16 | 120 |
| local-scope | 80 | 64 | 8 | 100 |
| role | 36 | 20 | 0 | 36 |
| Total | 180 | 172 | 24 | 256 |

The rightmost column counts differences from intended behavior. It
does not count unique bugs. Rejections require a relevant diagnostic,
no emitted program and no runtime result. Native check is recorded
alongside each route. The live quote experiments already fail at runtime,
and a native dead quote containing a declaration already emits invalid
syntax. Keep 24 such records as structural observations only. The dead
quoted call itself is an executable positive. The explicit-bad fixture
also exposed pre-existing stripped output containing return twice.
This invalid call must fail before emission. General quote and return
emission semantics are outside this checkpoint.

The earlier 320-record run detected 220 differences. The larger check
adds 56 records including generic specialization, parameter masking,
multiple aliases, same emitted spellings, a shadow of a module slot
and calls in arithmetic. The diagnostic vocabulary includes distinct
local callback and stored slot messages. An initial harness build
warned about total inside a conditional. The emitted check demonstrably
runs and fails on the release observations. The lead extracted the
packet and reproduced all three populations and failure lists with
`deno run --no-config --allow-read=lexical local-check.js lexical`.
Expect exit 1 on this baseline.

## Exploratory results

The interim staged Public/browser expander at 797eaf5f checked skipped
aliases but missed an invalid capture inside a nested function, rejected
the later exact annotation of a group and the let header, and failed
to specialize a local generic reference. The 188 diagnostic outputs are
separate from baseline and acceptance. The Lykn runner's warning about
run being unused inside for-of is contradicted by the retained executions.

An isolated cost experiment on a clean export replaced simple optional
type tests with existing predicates in expander-core.js. The generated
Lykn experiment reported an unused operations warning in for-of. It ran
and produced a disposable diagnostic build of 840,835 raw, 386,404
minified and 114,675 gzip bytes under pinned Deno. Eleven bytes saved
does not justify mechanical edits. No product change or semantic
equivalence claim follows from that experiment.
