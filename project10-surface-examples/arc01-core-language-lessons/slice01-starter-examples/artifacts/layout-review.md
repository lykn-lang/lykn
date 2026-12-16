# Layout review for the three starter examples

Candidate `1045d122f993a55381782590b200074ce72519f1` on
`codex/project10-surface-examples` in managed
`lykn-project10-surface-examples/lang`. The source is the hand-authored
proposal. The approved source pin appears below.

| Source | Layout for review | Runtime witness |
| --- | --- | --- |
| `examples/surface/fizzbuzz.lykn` | Keep the function name and each short signature pair together. Keep the match subject on the opening line and give each branch its own line. | `lykn run examples/surface/fizzbuzz.lykn` prints a JSON array through 15, with 3 → Buzz, 5 → Fizz and 15 → FizzBuzz. |
| `examples/surface/church-numerals.lykn` | Put each level of the curried closure on its own indented line. Leave the short terminal invocation compact. | `lykn run examples/surface/church-numerals.lykn` prints `[0,3,5,25]`. |
| `examples/surface/factorial-cli.lykn` | Wrap the nested array construction and reduction. Keep the usage string intact and review where to break its surrounding call at the chosen width. | `lykn run examples/surface/factorial-cli.lykn 12` prints `factorial 12 = 479001600`. |

## Representative source and preview

The candidate's opening looks like this.

```lykn
(func fizzbuzz
  :args (:number n)
  :returns :any
  :body
  (match (obj :byFive (% n 5) :byThree (% n 3))
```

The current candidate-baseline formatter emits this opening.

```lykn
(func
  fizzbuzz
  :args
  (:number n)
  :returns
  :any
  :body
  (match
    (obj :byFive (% n 5) :byThree (% n 3))
```

These excerpts deliberately stop at the match head. The full example files
are the executable specimens. The same split occurs in Church's function
head and factorial's usage helper. The previews omit comments and render
Church's `#a(0 3 5 25)` as `(array 0 3 5 25)`. All three
`lykn fmt --check` inputs reported a difference, and their SHA-256 values
were unchanged by the stdout previews.

The proposal keeps recognizable function heads, short signature pairs and
the source's teaching comments. Use nesting to show which forms belong
together. The factorial usage line is an explicit review case for wrapping a
call around a long string. #10 retains the width, CLI and configuration
decisions and the policy for source spelling.

## Approved golden source

The Operator accepted the proposed layouts on 2026-12-13, including wrapping
the factorial usage call around its intact string. The first three #10
golden source files are frozen on `codex/project10-surface-examples` at
`256a11fa993d11cf66654225fadef647913f4241`. This is a local source pin.

| Source path | SHA-256 |
| --- | --- |
| `examples/surface/fizzbuzz.lykn` | `35f17dbbf1f9feb5871ea5be474c2c7b3ae5aa8100d06a838278e1ec42611fb8` |
| `examples/surface/church-numerals.lykn` | `a9ef172363579d2dec874b90759acf14aaa0785af5afb207fb3c9801764f1a64` |
| `examples/surface/factorial-cli.lykn` | `8144d6d647cb4bce960f2706bba53634b401bf047deac6c61be0543e5c6df6c5` |

The approved factorial body places the usage string on its own indented line.

```lykn
(func usage
  :args ()
  :returns :void
  :body
  (console:error
    "Usage: lykn run examples/surface/factorial-cli.lykn <integer 0–100>"))
```

The earlier comparison remains evidence of the proposed candidate and the
formatter's baseline behavior. The source pin above identifies the accepted
golden bytes. [Final verification](../cdc-verification.md#approved-wrap-and-final-verification)
