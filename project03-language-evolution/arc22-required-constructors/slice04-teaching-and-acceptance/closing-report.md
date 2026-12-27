# S04 · Integrated teaching review

Sol 6.1 High CDC accepted Luna 6 High CC’s work locally on 2026-12-26.
[Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)
· [Evidence](artifacts/teaching-evidence.tar.gz) · [Checksums](../sha256.txt)

[Checks](ledger.md) · [Replay](artifacts/replay.md) · [Author examples](artifacts/typed-examples.md) · [Composition handoff](artifacts/composition-handoff.md)

| Repository | Local task commit | Tree |
| --- | --- | --- |
| Lykn | d0ef1e3d2c3f772af21d4e8ea36303365af81824 | 02ef2cec44acdbb51112f5f04a6bc66361afe68b |
| Book | 5618abdbbd6bbe3831e9bd4e770c824c88512f3a | f4c4f4415d81f9d630e7f5c28d974b0e439cc4e8 |

## What changed

The compiler teaching commit 42604b50 updates the README, skill and
nine guides. The Book changes cover 27 chapters or sections and one
Lykn tool. A remaining textual match in chapter16/3-export.md is the
English phrase “type checks”. It is outside a declaration. The examples
show a single fielded case, the difference between construction and
matching, a reference in an export, and [Duncan’s type-first layout](../artifacts/source-review.md).
Each isolated Chapter 36 or 37 fence that needs an owner can declare
one locally. Readers assembling modules are instructed to import one
shared owner. Checked snippets demonstrate specific operations. The
example applications were not run as deployed systems.

Before the teaching edits, running the new compiler on the old Book
from the compiler checkout failed 59 of 552 examples. The previous
compiler passed all 552 in that context. The old guide, README and
example run failed 34 of 502 on the new compiler. The final runs below
use the checked-in sources. No lost or skipped historical result is
counted as a success.

## Guide trial

CDC commissioned a [fresh author](artifacts/guide-only-author-prompt.md)
without reference examples. Ticket, Pocket and Delivery worked after
the earlier attempts recorded in the packet. A generic wrapper around
an ordinary local Parcel still lacked checked payload evidence. The
guide now contrasts that limit with a nested generic construction that
does check. CDC also caught a split Markdown table and ambiguous export
advice. The [second assignment](artifacts/guide-only-retry-prompt.md)
used the revised guides. Its two variants separate static acceptance
from open-input matching. The [lead example](artifacts/typed-examples.md)
retains a typed function and exhaustive patterns. Keep these trials
separate from Duncan’s source review and from quantitative usability
claims.

## Gates

| Check | Observation |
| --- | --- |
| First integrated build | Clippy 1.97 stopped at two nested guards. [Correction 01](cc-prompt-iteration01.md) combined the conditions in d0ef1e3d. The original log is make-check-42604b50.log. |
| Committed `make check` | Passed. Rust 2,490 tests across 70 result groups, zero ignored or filtered. The language suite passed 2,013 tests with 121 steps. Documentation passed 503 tests. Lykn lint covered 321 files. |
| Committed paths | Passed on 66 documents, with 601 previously recorded citations covered by the repository census. |
| Browser compiler | Deno 2.7.7, 117,923 gzip bytes, 4,957 below 120 KiB. The bundle log retains package-condition ordering warnings. |
| Fresh locked release build | Byte-identical to the release binary used for the gates. Independent reader replay passed 140 observations and reproduced all 85 additional results, including refusals. |
| Book compiler context | 553 of 553 passed, including Chapter 29. |
| Book standalone | 552 of 553 passed. The only failure was the unresolved testing macro provider in Chapter 29 block 1, the same failure as 551 of 552 on the old pair. [D-2612-BK29](../../../backlog/discoveries.md#d-2612-bk29--book-fence-depends-on-the-surrounding-compiler-project) remains open. |
| Book build | Formatting, Clippy, 15 tool tests, HTML, EPUB and ZIP integrity passed. Inspected the rendered Chapter 10 constructor and nested field examples in both formats. |
| Book audit tool | The old file failed even on ac262de0. The corrected reader of Markdown fences checks, compiles and extracts the right contents and lines. Its language annotation is now `info` because `tag` identifies the ADT case. The compiler still warns about unused bindings in the helper, despite their use inside the threaded reduction. |

The bundle check applies to the browser compiler. It establishes no
application size or tree-shaking result. The standalone Book limitation
and the rejected payload examples remain visible in the evidence.
No release branch, remote branch or live Book was updated.

## Evidence replay

The lead extracted the packet into a fresh directory, compared both
reader JSON records to the run, compared sorted supplemental outcomes
to S02b, rebuilt the Lykn counter and reproduced the 70 groups and
2,490 Rust passes from the log. The extracted arc example printed
`Ready 7`. The typed Signal example printed all three expected lines.
An earlier version accessed `Flag:Ready:tag` directly and failed at
runtime on both revisions. See [D-2612-QTAG](../../../backlog/discoveries.md#d-2612-qtag--chained-access-through-a-qualified-singleton).
