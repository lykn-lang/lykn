# L1 private gate receipt · 2026-12-21

| Component | Tested revision |
| --- | --- |
| Native compiler and guides | `06cc2343f3f611549720e494d20132f450d8d3d8` |
| Public compiler and embedded copies, unchanged on final head | `8e46cf5f48f0efa67dc20d3d25cbf818a5b84e26` |
| Book | `b5bf4d1ef7cdbe59b865e559625fb105646042ce` |

The arbiter ran `make check` on the clean compiler head with real
subprocesses, networking and the repository toolchain. The compiler
binary and Cargo release binary both have SHA-256
`39e84d5ab532a107da278deadd0b879a393c1a1afddb82879813228881a1023a`.
The full gate passed. The Rust workspace includes 1,378 language-library
tests, the strengthened owner identity assertion and five focused CLI
tests. The combined suite passed 1,840 tests with 121 steps. The
documentation suite passed 493 tests. All-target Clippy, formatting,
Lykn lint and the committed-path check passed. The earlier focused
Rust run alone did not execute the final graph assertion.

The [replay](replay/README.md) passed on both the built workspace and
the package map produced by `bin/lykn dist`. All five packages staged.
The [observations](replay/observations.json) from each pass compare
byte-for-byte, SHA-256
`85aa54a20fa444929430072e7db122f5efb4ee85d89fd2637373ddb86f6ffda2`.
Each pass covers 54 inputs with 285 semantic checks after including
changed formatting. These comprise 160 rejections, 100 successful
executions and 25 successful check-only observations. Forty native
declaration-output checks verify erasure or concrete retention.
The three expansion controls independently printed `Red`, `42` and `42`.

The [paired Book](book.md) passed 5 + 7 fences with one deliberate skip
in each chapter section. The skipped §10.8 example reports 2:25 on
native with two arguments expected and one supplied. Strict Public and
browser report the same owner and counts. Concrete programs printed
`0 g` and `0 g` followed by `check the scale`. The separate absence
control printed `unknown`. All 15 Book protocol tests passed.

## Browser and package checks

`bin/lykn build --browser` produced the minified classic script with
SHA-256 `10282e87b147c859d55d1f5960bc68e620869015f15c9a87a9f405ae9de092bd`.
In Deno 2.9.6 its compiler API accepted 23 and rejected 31, with
the same rejection messages as the browser module. The two modified
JavaScript files match their embedded copies. The eleven focused
Public tests passed. The DD-37 `make bundle-size-check` result was
319,335 minified bytes and **92,144 gzip bytes**, up 1,198 from the
promoted L0 baseline of 90,946. There are **16 bytes left** under the
unchanged 92,160-byte limit. The recipe's older historical baseline is
27,906 bytes. Use the same recipe for L2 before adding browser code.
Neither build changes the cap or substitutes a smaller entry point.

## Limits and follow-up

* Independent control runs include the existing `quote is not defined`
  runtime failure on quote-shaped input. These controls establish that
  quoted syntax escaped generic classification. They do not establish
  working runtime quotation. See the [independent report](../cdc-verification.md).

* The [diagnostic comparison](replay/diagnostics.txt) records actual
  wording. Public lacks source coordinates. Native recovered macro
  syntax can report a synthetic `0:0`. Some errors still need the full
  repair guidance from the accepted contract, particularly the first
  changed recursive slot and the names of available binders. Preserve
  rejection behavior when improving these diagnostics.
* A concrete owner referenced only from a type field can still be
  reported unused. The concrete loop example can trigger the existing
  loop-reference warning. Successful execution is separate evidence.
* An extra `deno lint` on the changed JS files, outside `make check`,
  reports two pre-existing `prefer-const` findings in the type context
  and two import-policy findings on the new test's `jsr:@std/assert`
  import, shared with existing tests. No suppressions were introduced
  for these. The existing astring export-condition warning also remains.
* This is local declaration acceptance only. It establishes neither
  a generic runtime ABI nor a TypeScript generic surface, web-page
  loading, a release, remote CI, deployment or human acceptance.
