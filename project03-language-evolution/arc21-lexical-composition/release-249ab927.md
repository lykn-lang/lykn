# Applied composition and optional return assistance

[LC-04](slice04-acceptance-and-teaching/ledger.md) · [GC-04](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/ledger.md) · [Source decisions](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md)

On 2026-12-27 Duncan authorised integration and GitHub publication of
the pending work. Planning advanced from 6a8b7b55 to 627093e9 in a
separate linear push. A5 and T4 record the human review. The independent
review below covers implementation and delivery.

| Home | Previous | Integrated commit | Tree |
| --- | --- | --- | --- |
| Language release/0.6.x | 87359a59 | 249ab927a73267bea29662f13d9be1403d7aa9cd | 590235d1d7b01c4c3ad60cedd1ca7c6228c59f4c |
| Book main | 5618abd | 10e5135a2307194877e6d2b0f90d04345c1253cc | 08fa43a6e2407eda27e9a3f63b9d99f6cbbb1982 |

Both bases matched upstream. The lead rebased e03a03b9 onto 2ee2cd78.
Range-diff found the same patch at 32b9d0f4. Sol 6.1 High CDC reviewed
the combined code and directed Luna 6 High CC through the Book and
consumer checks. The inherited configuration made the original README
appear sufficient. Outside the compiler checkout the consumer failed
to find project.json. CC corrected only the instructions at 249ab927.
CDC independently replayed producer compilation, consumer checking,
compilation and execution in a fresh directory with its own empty JSON
object in project.json. All four passed. No CLI default changed.

## Reproducible checks

The [62-file verification packet](slice04-acceptance-and-teaching/artifacts/integration-249ab927.tar.gz)
has SHA-256 `af8acf11cb97433acee98c35dcbbdc0b89b8a378065f25c3f8a4385774eb7d62`.
It includes the independent disposition in `review/cdc/disposition.md`,
the failing standalone Book log and the full and isolated runs. A fresh
extraction matched the review tree and the full, isolated and final Book logs.

- From the combined compiler checkout, `make check` passed 2,511 Rust tests
  in 72 groups, lint and 505 documentation tests. For disk space, both
  Cargo dev and test debug levels and incremental compilation were zero.
  A concurrent Book run added its 560 generated tests to the 2,590 total.
  Moving the generated doctest directory aside and running `make test-suite`
  separately verified 2,030 tests with 121 steps. Count the Book once.
- Pinned Deno 2.7.7 and `make bundle-size-check` measured 121,410 gzip
  bytes against 122,880. The existing astring export warning remains.
  After the README correction all 505 documentation tests and the committed
  cited-path gate on 66 documents passed again.
- Book `make test-build` passed format, Clippy and 15 tests. The mdBook
  build produced both chapters in HTML and EPUB, and ZIP integrity passed.
  Book-root execution passed 559 of 560. The unchanged Chapter 29 testing
  import still needs project context (D-2612-BK29). From the compiler root
  `bin/lykn test --docs "$BOOK/src" --fence lisp` passed 560 of 560 on
  both the candidate and the integrated release with Book main.
- After both fast-forwards the release ran `make fresh-artifacts check-cited-paths`.
  Its binary matched the reviewed one with SHA-256
  `546af46468b125fa1e13d25f9f68ee6c43a88131ac79bb3b922b59f020fe0960`.
  Compiling the retry example with `--add-missing-returns` and running it
  reported success. Existing unused binding warnings remain.
  Fresh remote checks preceded the two ordinary pushes. No merge commits
  or package publication were involved.

## Hosted disposition

All six [language jobs](https://github.com/lykn-lang/lykn/actions/runs/52184198547)
and both [Book jobs](https://github.com/cnbbooks/lykn/actions/runs/52184203885)
succeeded at the commits above. GitHub Pages deployment 8889996438 served
[Chapter 13](https://cnbbooks.github.io/lykn/part3/chapter13/5b-applied-composition.html)
and [Chapter 1](https://cnbbooks.github.io/lykn/part0/chapter1/3-running.html#ask-lykn-to-fill-in-a-return-type)
with the revised headings. The rolling EPUB updated. The Book workflow
reported an existing action runtime deprecation warning. No tagged release.
The [compiler findings](slice04-acceptance-and-teaching/artifacts/compiler-intake.md)
and the A2 generic callback still need separate proof.
