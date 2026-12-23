# Composition review · December 23, 2026

The frozen pair is compiler `6f2774dd9334347ab28066280d5d21c33db54060`
and Book `d305b49d180c4ef7d92fba5df90a664e5514e248`. The
[implementation review](../slice01-verified-helper-results/cdc-verification.md)
names the earlier builds and the limits of the claim.

| Gate | Result |
| --- | --- |
| Compiler | 24 changed files checked before and after. Cited paths, fmt, lint, release build, 123, 297 and 1,482 Rust unit tests plus integration suites passed. 1,960 JS and Lykn tests with 121 steps and 500 docs with 17 skips passed. |
| Delivery | Local publishing tests passed. Five packages staged. Public and browser module clients ran from dist. The compiled classic client ran with the actual optional classic bundle under Deno. No live DOM claim. |
| Counter | Same 2,060-byte consumer for the three JS routes. All produced `paid 0` and rejected the missing case, incorrect boolean and conflicting result application. Native checked and stripped output agreed. Valid TS checked and ran, six incorrect uses failed. |
| Independent | The CDC teaching run has 23 observations. Another 17 check installed JS, declarations, changed source and mode, restoration and actual order in both producer and consumer modes. All met expectations. |
| Book | 15 tooling checks, HTML and EPUB build, archive integrity, five exact lesson blocks in both formats, section checks in Chapters 10 and 14, size examples in 34. Compiler-root sweep passed 542 examples, 36 skipped. Four chapter inputs rechecked. |
| Surface | Original receipt and four new files match the staged inputs. Chapter 14 captures the payload once. The numeric field contradicting its declaration reaches the invalid branch. |
| Cost | Pinned Deno 2.7.7. Ordinary gzip 114,682 versus 114,624 in M1. Optional gzip 126,182 versus 124,199. The default file excludes the verified-helper module. The hard gate remains 114,688 bytes. |

Use the [replay instructions](replay.md). The scripts distinguish
captured audit from fresh program execution. The [composition packet](artifacts/composition.tar.gz)
contains the inputs and terminal receipts.
