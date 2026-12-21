# What existing programs need to change

2026-12-20. GitHub and local `release/0.6.x` matched at
`c2fdff160fb5e300373de03630dc3b5181bb5b9a`. Book `origin/main`
matched `262e1d3e703366db39dd9feee9a5483d8db22d72`. The private
parametric preview is a future lesson. It deliberately contains
examples of grammar which is still unsupported.

## Caller search

The clean source checkout contained 419 tracked Lykn files and 454
tracked Markdown, JavaScript and Rust files. The Book contained 375
tracked Markdown files under src. Direct searches for a parenthesized
name after `func` or `genfunc` and a parenthesized type after `:returns`
found no existing application or published lesson to rewrite. The one
matching Rust resolver example binds `func` to an ordinary value before
calling it. Preserve that behavior. The classifier test using a bare
non-keyword atom after `:returns` is also a separate compatibility control.

Reproduce the multiline search in a clean checkout, excluding build
output. Additional direct searches on the originals included tracked
Book sources and the classifier tests.

```sh
rg -Un --hidden -g '!.git/' -g '!target/' -g '*.lykn' -g '*.rs' -g '*.js' -g '*.md' -g '*.ts' '(:returns|\((?:gen)?func)(?:\s|;[^\n]*\n)+\('
```

This is a bounded source census. It cannot enumerate generated programs
or external packages. Run real expansion, shadowing and data-position
controls as well as the repository suites. The regular expression is
only a way of locating candidates.

The [independent preflight](independent/preflight.md) also looked outside
the published text. Its [reader census](independent/census.lykn) visited
795 files and 954 chunks without a read error. Of seven syntax candidates
in the [results](independent/census.json), two were deliberate failures
in the new lessons and five came from an older tool. The reviewer also
replayed the original 40 research witnesses and [summarized](independent/summary.lykn)
their [observations](independent/original-summary.txt) separately.
Book `tools/book-audit/fences.lykn` has five `:returns (Scan)` sites
at lines 39, 46, 55, 60 and 67 on `262e1d3e`. The file labels itself
unverified. Both the reviewer and arbiter ran the unmodified release
against it. Native check already fails on parenthesized method receivers
at 54:10, 59:10, 66:10 and 84:14. No passing consumer was found to
migrate. Track the tool separately under D-2612-FSCN. Changing only its
return annotations would leave its other unsupported forms in place.

## Pinning the two failures

The [original observations](baseline.json) use the actual native CLI
and built Public compiler. A single pair of parentheses turns a name
into a list. On the release that reaches `BindingOccurrence::project`
at `binding.rs:207` through `walk_source_function` and reserved-name
validation. Native check and both compilation modes exit 101. Public
already refuses the name. The issue occurs before any calls are made.

A list in the return slot can instead succeed. The original named
control `active-named` catches a foreign case in both checked outputs.
`active-list` admits it. `return-number` lets 42 through native checked
output while Public expects an undefined type. Preserve stripping on
validly written annotations. Reject a list before emission regardless
of runtime assertions. A correctly shaped body alone cannot reveal
the old missing check.

## Additional controls

* The first combined candidate diagnosed both defects at top level
  yet native check accepted nested declarations which compilation
  rejected. Add nested ordinary and generator examples under both rules.
  Compare with an actual local binding named `func`, a case named `func`
  and a kernel parameter list. Only executable declarations are in scope.
* [Review of the first correction](independent/review-d80e2426.md) exposed
  valid class methods and an object property named `func`. Compare the
  [independent release results](independent/roles-release.json) to
  [the rejected build](independent/roles-d80e2426.json) using the
  [same role probes](independent/roles.lykn). The native import-specifier
  emission failure predates Arc11. Track it as D-2612-IMFN and preserve
  native check on the import.
* Use `pass-list`, `pass-head` and `pass-good` for macros that retain
  source syntax. Generated sites can carry a synthetic 0:0 span. The
  initial quasiquote experiment reused a macro name across the Public
  process. Distinct names remove the duplicate-definition confound.
  `macro-list` still exposes a separate [D-2612-QKEY](../../../backlog/discoveries.md#d-2612-qkey--literal-keyword-in-a-quasiquoted-object)
  limitation. Native emits `args`, `returns` and `body` as identifiers.
  Public encounters an undefined node. Never count that as a correct
  annotation rejection.
* [D-2612-FATM](../../../backlog/discoveries.md#d-2612-fatm--an-atom-can-emit-an-invalid-javascript-function-name)
  is a different problem. An actual atom can produce invalid JavaScript.
  Changing which atom spellings are legal needs its own migration work.
