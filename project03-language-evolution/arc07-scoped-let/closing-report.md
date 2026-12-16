# Arc 07 closure

Scoped let and its binding guidance are implemented and
independently verified. The source branch is
`codex/scoped-let-release` at
`fe14d206619a58aa95d6a9949b249f931be1ae5d`. The Book branch is
`codex/scoped-let-book` at
`06b96dac3de4cc48ec2a668996551a80e8a20869`.

| Arc row | Disposition |
| --- | --- |
| SL-01 | Done. The hygienic built-in expansion evaluates each initializer in sequence, binds immutably and yields the body's result. Native and public compiler controls agree. |
| SL-02 | Done. Applicable patterns, outer-name reads, legal shadowing, closure capture, completion and the reserved-name rules have executable controls. |
| SL-03 | Done. Existing declarations and raw and escaped kernel roles pass on the composed release. The two release owner-shadow regressions, added sibling-scope control, and canonical final gate passed. |
| SL-04 | Done. Thirteen of the 17 released Project 10 lessons were revised. All 17 outputs matched the release, four browser lessons ran in-app, and repository docs and the Lykn skill teach the scope policy. |
| SL-05 | Done. Book Chapter 4 and its companion chapters teach the contract. The introductory sidebar reaches its Lisp naming decision after demonstrating both lets and the mutation boundary. All 437 eligible Book doctests passed, and the HTML and EPUB built. |

The [source audit](slice02-source-guidance/artifacts/source-guidance-audit.md),
[Book close](slice03-book-guidance/closing-report.md),
[arc evidence](cdc-verification.md) and
[retrospective](cdc-retrospective.md) cover the exact outcomes.
The known baseline threading demo failure remains on its existing
discovery. This closes the authorized arc at local delivery.

## Local integration

On 2026-12-14 the Operator authorized integration into
`release/0.6.x` and the Book's `main` with linear history. The local
release branch fast-forwarded from `fede5999` to the exact source
pin verified above. The Book's upstream `main` advanced to
`2f2c1ac25bedd822791e69fdfad9dc752c987ec9`. The two Book commits
rebased onto that tip with identical patches, then local `main`
fast-forwarded to `c76ab7102edd63fbdada648d5b9f1687f030c7dd`.
The rebased Book passed 439 doctests with 19 established skips.
HTML and EPUB built and the EPUB archive passed its integrity check.
Publication is separate from the local integrations.

The [#10 golden review](../../project08-maintenance/slice05-formatter-layout/artifacts/scoped-let-golden-review.md)
records the release-based candidates for formatter review.
