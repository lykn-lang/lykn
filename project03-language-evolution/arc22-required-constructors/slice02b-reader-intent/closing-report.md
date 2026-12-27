# S02b · Local acceptance

Sol CDC accepted Luna's reader correction at
`4f0a55e1f3d2f6d82e574de0711fcd5adcd9cee1`, tree
`e11a8a151dc0b5795ea7acffc428ea8082c1b25d`.
[Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)
· [Baseline and replay](artifacts/lead-baseline.md) · [Evidence](artifacts/reader-evidence.tar.gz)

## Outcome

- RI-01. Origin belongs to the individual list produced by the reader.
  The [role matrix](artifacts/reader-intent-design.md) covers six prefixes,
  retained containers and fresh macro output. Rejecting names would also
  have broken valid identifiers. Attaching origin to an element would
  misclassify a fresh list assembled from that element.
- RI-02. Require syntax lists where the grammar groups declarations,
  parameters, bindings, arms, object properties, class members and
  imports. The native macro-free path also checks resolved forms before
  emission. Correcting the source import decoder prevents early consumers
  from admitting extra names. Explicit lists with those names remain legal.
- RI-03. Replayed macro identity, template, unquote, fresh splice, ordinary
  values and destructuring, real provider and consumer programs, and quote
  controls. The extra metadata stays out of runtime arrays and objects.
- RI-04. CDC independently passed 92 Deno tests, five native reader,
  import and discovery tests, seven and five native module tests, direct
  reader and dispatch checks, formatting and all-target workspace checks.
  Its core matrix passed 200 observations and imports passed 195. These
  counts overlap conceptually with lead controls. Do not sum suites.
  Deno 2.7.7 DD-37 measured 117,923 gzip bytes, 4,957 below 120 KiB.

## Lead comparison

The first debug run failed 20 of 140 rows. Native check skipped nested
roles and the fast path missed grouping checks. The next debug run passed.
The first frozen candidate passed the main suite, then admitted both bad
named import groups across five routes. The [correction](cc-prompt-iteration02.md)
preserves that tree and adds the missing checks. Rebuilding the release
candidate and packages on the corrected tree gave 140 of 140 main
observations and 85 of 85 supplemental observations. The supplemental
set has 60 rejections and 25 successful compilations. All five profiles
agree on the outcomes. Native and Public standalone quoted emission
match the original sample byte for byte.

The evidence packet SHA-256 is
`7561165cac40762779c51892ddeac29ebc6664bd429ea7a1da396f8cc231acb0`.
Extract into an empty directory. Compare a22-s02b-lead/frozen and final,
using main.log, prefix.log and their adjacent JSON records. For fresh
replay follow the baseline instructions with the corrected checkout and
the full final/prefix set. The main observer must exit 0. Inspect the
supplemental diagnostics and counts separately. The packet includes
earlier failures, including an unsupported method call on a computed
receiver, corrected by binding the instance first. Omitted compiler
binaries, builds and caches are reproducible from the recorded sources.

## API and limits

Rust callers constructing or exhaustively matching `SExpr::List` must
account for `origin: Option<ReaderOrigin>`. The new `as_syntax_list`
accessor distinguishes structural grouping. The JS reader retains
`type` and `values`, adding an optional origin on reader-created
containers. Read the updated API comments before matching these shapes.
There is no compatibility layer or package release.

Direct diagnostics preserve authored spans. Macro-produced groups can
still report 0:0 after transport. A pre-existing Public scalar-string
quasiquote failure was reproduced against 2400fa8b. Supplying the path
as syntax tested fresh import splicing without changing that behavior.
Separate [literal dispatch](../../../backlog/discoveries.md#d-2612-rval--lexical-names-can-capture-the-constructor-of-a-data-literal)
and [object-key](../../../backlog/discoveries.md#d-2612-rkey--surface-form-names-as-object-keys)
defects remain open. S03 and S04 own the corpus and integrated checks.
