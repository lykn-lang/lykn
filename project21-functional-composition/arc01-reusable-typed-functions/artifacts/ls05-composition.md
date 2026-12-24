# Stored calls in ordinary returns and skipped branches

[Arc01](../arc-plan.md) · [S02b ledger](../slice02b-local-stored-signatures/ledger.md)
· [Release baseline](ls05-release-controls.md)

An ordinary function can promise a primitive result without asking the
compiler to infer every possible expression in its body. A call through
a stored signature is a case where the compiler already knows enough.

```lisp
(bind (:function (:number) :number) step
  (fn (:number n) (+ n 2)))

(func answer :args () :returns :string :body
  (String (step 40)))
```

The conversion is valid. Removing `String` leaves a numeric result in a
string-returning function. That contradiction now fails at compile time
on all four routes. An earlier call used as a statement does not determine
the function's result. A surrounding call, an unrelated generic neighbour,
a shadowed name and a nested callable each have their own role. A nested
callable owns its own return. An unannotated alias can keep an exact
signature. Explicit erasure cannot prove that same signature later.

A second example separates checking an argument from selecting a value.

```lisp
(console:log (? true 42 (step "tea")))
```

The invalid argument is diagnosed even though the program would select 42.
The skipped arm supplies neither a result nor effects to the selected path.
A numeric result on an unreachable return path does not contradict a
string annotation. A conditional with no else can fall through.

The ordinary comparison covers a declared number, string or boolean and
known stored-call results. Existing unknown host expressions and non-slot
results retain their previous checks. This is deliberately narrower than
general return inference. For scoped let the native checker carries
established scalar facts from a normal tail and restores the existing
outer flow. Erased offsets, unsupported arithmetic, mutable referents and
factory signatures do not gain proof.

## Verification approach

The lead used native check plus checked and stripped compile, staged
Public and browser compilation, and Deno execution of emitted programs.
Each row includes the native check result. An incorrect check can mark
four route records red. Counts below overlap other focused suites.

* Across 1,060 historical records the accepted comparison requires 12
  changes in behavior. Four known-return contradictions now reject,
  two native skipped-argument cases now reject and six native scoped-let
  results now execute with 42 or 43. The other four changed records are
  two Public/browser diagnostics that now identify a missing signature
  and two generated temporary numbers shifted after earlier rejection.
  The comparator pins both exact text changes and each temporary rename.
  All other records, including emitted programs, are compared after
  normalizing only the checkout root in reports. The original comparison
  rejected the extra textual changes and is retained.
* All 464 local expectations still hold, including 216 successful
  executions, 224 required rejections and 24 structural checks. All
  16 separate native wrapper/mutation controls passed.
* The additional five and edges controls cover 124 executions and 140
  intended rejections. Their 24 separate records are discussed below.
  Another 64 control-flow, 48 alias and 32 ordered module observations
  test the exact boundaries, including a preserved module limitation.
* The first implementation rechecked a full host expression and filtered
  duplicate diagnostics. It lost the outer numeric fact in
  `(bind x 40) (console:log (let (y x) (step y)))`. The corrected native
  traversal visits the skipped operand in its incoming context and
  preserves diagnostic order. That source now prints 42 on every route.

## Delivery

The callbacks worktree on codex/p21-a01-callbacks advanced from 0c440763
to d1c82ab8bf8f2d17a83a4b333f92df01949434d2. The four committed paths
match the independently reviewed patch, SHA-256
`e03732917d8cdb7fd0cf53a03d0151096ba5c6ee717b4e3113535d3f0076c90d`.
The CLI digest is
`b1c59ace63c606965ce7f4b9bfffeafad68e216783c6781eb89136964d4eb734`.
The raw, embedded and staged expander hashes agree. The lead ran
`make check` with 2,468 Rust tests across 70 groups (zero ignored or
filtered), 1,978 suite tests with 121 steps and 501 documentation tests.
Post-commit citation checks passed for 66 documents and 601 historical
entries. DD-37 with pinned Deno 2.7.7 measured 843,930 raw bytes, 389,502
minified and 115,242 gzip bytes, up 507 since release with 7,638 remaining
under 120 KiB. See the [independent disposition](../slice02b-local-stored-signatures/artifacts/cdc-ls05.md).
LS-06 teaching and broader slice closure remain separate. The release
branch remains at the previously authorized 0c440763.

## Limits and retained attempts

* An exact signature returning `:any` is still unknown at the call site.
  The first return comparison treated unknown as contradictory. The
  final guard restores all 20 release observations for any, dynamic and
  guard, including exact output and emitted JS. With a dynamic number
  receiving a string, checked execution still throws. The stripped
  build prints tea. The two earlier JavaScript call/signature restrictions
  in the any group remain unchanged.
* Of the 24 separate five/edges rows, eight alias contradictions now
  receive a stored result diagnostic and two earlier JS alias-unused
  rejections now print 42. Four quote rows and two native alias-unused
  cases are unchanged. Eight matching terminal explicit returns retain
  the [Project03 NE-C05](../../../project03-language-evolution/BACKLOG.md#ne-c05--explicit-final-return-with-a-typed-result-emits-invalid-initializer)
  syntax failure. Four of those JS programs have different generated
  numbers. That emitter work remains with Project03.
* Two ordered module rows still lack a JS argument fact after an opaque
  console call. Those intentional baseline observations are reported
  separately from successful executions. The initial erasure trial used
  a raw bind in a let body. A JS binding-arity error there was not evidence
  for alias erasure. All 48 authoritative widen observations use explicit
  do where needed. The first scorer also matched a callable escape too
  loosely and was tightened before acceptance. The early JS-only preview
  used release native binaries and lacked workspace members. Its warnings
  and intermediate failures are preserved for diagnosis only.
* A native diagnostic initially referred to a constructor payload.
  The final message names the stored function result. During that change
  CC launched a focused Cargo command during the lead's reserved window.
  The earlier full gate stopped at the stale-binary guard after the
  source edit. Neither that run nor the overlapping command supplies
  acceptance evidence. The final gate started from the frozen patch.
* The first final local-scope observation stopped after 141 log lines.
  The last command reported exit 126 and could not execute the binary.
  The cause is unconfirmed. The missing report made both comparisons fail
  closed. The lead retained the incomplete attempt and reran all 152 rows
  in isolation. All five CLI copies matched the final SHA-256. The repeated
  local score and full historical comparison passed on the complete data.

## Evidence

The [independent verification packet](ls05-independent.tar.gz) contains
the CC logs and CDC source, observations and reports. It omits binaries,
the compiler cache and the duplicate source checkout. SHA-256
`f4e895d497bfe10275548dd1d3080f00547985bebb50a63644f735df6b67f352`.
In a new extraction the lead matched the independent patch and both
212-row score logs byte for byte. Each scoring command writes the list
of failed rows in that extraction.

```sh
e=target/p21-cdc/s02b-ls05
deno run --no-config --allow-read="$e" --allow-write="$e" "$e/score-final.js" final-complete native
deno run --no-config --allow-read="$e" --allow-write="$e" "$e/score-final.js" final staged
```

Extract the [release](release-0c440763.tar.gz),
[release controls](ls05-release-controls.tar.gz),
[preflight](ls05-preflight.tar.gz),
[superseded attempts](ls05-superseded.tar.gz) and
[final packet](ls05-composition.tar.gz) in that order in an empty
directory. The last three SHA-256 values in that order are

```text
affd594241b6e81478e2beccb460cac8a275f298861e98fab7ba62b1abd8d0f0
3f40121cd98979aca7ce4297c5b69c5634635360561b5993fd69a983b0ada679
741f878abd3ab650f1179341ce58b7cc352764a6dc2181081f9eec07a8b81b60
```

The lead reran these checks after fresh extraction. The two absolute
arguments are the originally recorded roots, used only to compare
diagnostic stacks.

```sh
root=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead
deno run --no-config --allow-read=ls-release,five-final compare-accepted.js ls-release five-final "$root/ls-release" "$root/five-final" exact
deno run --no-config --allow-read=ls-release,five-final compare-any.js ls-release five-final "$root/ls-release" "$root/five-final"
deno run --no-config --allow-read=ls-release,five-final separate-five.js five-final "$root/ls-release" "$root/five-final"
deno run --no-config --allow-read=five-final score-five.js five-final
deno run --no-config --allow-read=five-final score-flow.js five-final
deno run --no-config --allow-read=five-final score-module.js five-final
deno run --no-config --allow-read=five-final score-widen.js five-final
deno run --no-config --allow-read=five-final local-full.js five-final
```
