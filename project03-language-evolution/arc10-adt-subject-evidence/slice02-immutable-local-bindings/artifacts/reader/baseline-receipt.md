# S02 reader baseline receipt

## Inputs and limit

The Book checkout is `/private/tmp/lykn-p03-a10.ibqxv6jL/book`, branch
`codex/p03-a10-adt-subject-book`, based at `948f2436`. This receipt records
the real S01a CLI at
`/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/cli/lykn` and the
strict Public JavaScript compiler package under
`/private/tmp/lykn-p03-a10.ibqxv6jL/routes/replay/release/packages/lang/`.
The baseline and prospective results below are doer-attested pending
independent CDC reproduction.

Frozen Book head: `2070462cf7d5d9321889fc7aa6af8a7667883bd2` on
`codex/p03-a10-adt-subject-book`. The worktree is clean. Candidate1 results
are provisional until CDC reruns them against the final compiler.

Use the release project as the working directory and this environment for
the commands below:

```sh
A=/private/tmp/lykn-p03-a10.ibqxv6jL
CLI=$A/repair/arbiter/target/cli/lykn
DENO_DIR=$A/routes/replay/cache/book-deno
PATH=$A/routes/replay:$PATH
```

## Native observations

The complete grouped-bind alias fixture and its function-local scoped-let
example pass native check and run:

```sh
$CLI check $A/s02/reader/fixtures/alias-complete.lykn
$CLI run $A/s02/reader/fixtures/alias-complete.lykn
```

Observed result: check succeeds. The program logs `Shipped: PKG-2048` three
times. Its binding initializer and call argument use the grouped value alias.
Its function constructs and aliases a separate value inside its own `let`.

On this S01a baseline, all three incomplete alias fixtures also pass `check`:

```sh
$CLI check $A/s02/reader/fixtures/alias-missing-initializer.lykn
$CLI check $A/s02/reader/fixtures/alias-missing-collected.lykn
$CLI check $A/s02/reader/fixtures/alias-missing-return.lykn
```

They respectively put the incomplete match in a binding initializer, a call
argument, and a function result built within the function. This is the
baseline behavior S02 changes.

The direct fresh-constructor control is rejected:

```sh
$CLI check $A/s02/reader/fixtures/direct-missing-collected.lykn
```

Observed diagnostic: `non-exhaustive match: missing '(Collected _)'`, with a
suggestion to add a wildcard or cover all variants. The direct control
initializes `Collected` and handles only `Shipped`.

The complete Collected fix runs and logs its selected case and payload:

```sh
$CLI run $A/s02/reader/fixtures/complete-collected-fix.lykn
```

Observed output: `Collected: PKG-2048`.

## Strict Public observation

From the same release project, invoke the Lykn-authored driver with scoped
read/write access, then run the JavaScript it wrote:

```sh
$CLI run --allow-read=$A/s02/reader --allow-write=$A/s02/reader \
  $A/s02/reader/public-driver.lykn -- \
  $A/s02/reader/fixtures/alias-missing-collected.lykn \
  $A/s02/reader/target/public-output.js
$CLI run $A/s02/reader/target/public-output.js
```

The `lykn(source)` API emits the incomplete match for a `Collected` value
with only a `Shipped` row. The emitted JavaScript then throws
`Error: match: no matching pattern`. This is a runtime failure after Public
compilation succeeds. It is distinct from the native static diagnostic above.

## Book documentation checks on baseline

Run each page separately from the release project so the shared generated
doctest target has one writer:

```sh
$CLI test --docs $A/book/src/part2/chapter4/1-bind.md --fence lisp
$CLI test --docs $A/book/src/part2/chapter10/6-match-expression.md --fence lisp
$CLI test --docs $A/book/src/part2/chapter10/7-exhaustiveness.md --fence lisp
```

The binding page passes 7/7 blocks. Each Chapter 10 page has two passing
blocks and one expected baseline failure: the new `compile-fail` alias
example is accepted by the S01a baseline. This documents the intended S02
delta. Re-run all three against the prospective CLI before committing.

## Prospective candidate observations

Candidate CLI:
`/private/tmp/lykn-p03-a10.ibqxv6jL/s02/target/candidate1`.

The complete grouped-bind alias fixture passes native `check` and runs with
three `Shipped: PKG-2048` lines. The complete Collected fix runs with
`Collected: PKG-2048`. Native checks on all three incomplete aliases fail with
`non-exhaustive match: missing '(Collected _)'`: binding initializer, call
argument, and a function result built from values local to that function.
The selected-Shipped omission also fails, although its one listed arm would
handle the sample value. Direct fresh-constructor control remains rejected.
Ordinary and `--strip-assertions` compile reject both Book diagnostic
specimens with the same missing-case diagnostic.

The two reader-only native diagnostics are plain `text` fences because the
real `lykn test --docs` generator compiles `compile-fail` specimens with the
current JavaScript `lykn(source)` API. That route does not yet apply the S02
native alias check. The exact negative sources remain runnable Lykn fixtures
in `fixtures/` and were exercised with the native CLI. Convert the two text
specimens to `lisp,compile-fail` when the Public compiler implements matching
coverage, as an S06 follow-up.

The strict Public control was rerun with the candidate CLI invoking the real
`lykn(source)` API. It accepted the incomplete Collected alias and the
generated JavaScript threw `match: no matching pattern` at runtime.

The three real chapter fence gates pass sequentially:

| Page | Result |
| --- | --- |
| `chapter4/1-bind.md` | 7/7 |
| `chapter10/6-match-expression.md` | 2/2 |
| `chapter10/7-exhaustiveness.md` | 2/2 |

## Render receipt

The real `mdbook` 0.5.4, `mdbook-mermaid`, and `mdbook-epub` 0.5.4 tools are
under `/private/tmp/lykn-adt-parallel.bwAVnkxA/{book-tools,epub-tools}/bin`.
The EPUB build needs the previously cached Creative Commons badge copied to
`render/final/epub/9153b4c90b399e71.png` before the real render because network
DNS is unavailable. A successful combined render created HTML and
`render/final/epub/Lykn.epub`. HTML inspection confirmed the chapter 4 link,
all example outputs, the native `lykn(source)` limit, and the zero-field
sibling clarification. EPUB inspection found the two Chapter 10 XHTML files
and confirmed those same boundary paragraphs. The renderer warned that
`mdbook-mermaid` was built against mdbook 0.5.0 while running under mdbook
0.5.4; both editions completed successfully.
