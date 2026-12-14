# Arc 07 independent verification

| Gate | Reproduced result |
| --- | --- |
| Original compiler slice | The five ordered Git tree IDs and author fields match after the three selected local rewords. One raw message needed its blank removed. All five parse both co-authors. The runtime-accepted tree remains at `b0465236`. |
| Release composition | `fc24b420` includes the focused repair for raw declarations after composing with `fede5999`. Independent full make check and exact native regressions passed. |
| Final language source | `fe14d206` passes canonical make check. 1,278 language Rust tests plus the other Rust targets, 1,675 corpus tests across 76 steps, and 484 documentation tests passed. The public/embedded compiler sources and executable lessons are verified against the accepted revisions. |
| Example baseline | All 17 Project 10 CLI stdout streams are byte-identical to the observed release baseline. The in-app browser exercised the identical final four browser file hashes with the actual bundle. |
| Final Book | `06b96dac` passes 437/437 Book doctests, with 19 established skips, against the public compiler packages from the accepted language tree. HTML and EPUB builds pass, the sidebar anchor and next heading render, and the EPUB archive passes integrity checks. |

Independent review used the exact source changes and retained
scope-specific evidence when a later delta was only commit text
or prose. CDC reproduced the full final repository gate and the
combined final Book gate. See the
[compiler slice verification](slice01-surface-compiler/cdc-verification.md),
[source scope and run evidence](slice02-source-guidance/cdc-verification.md),
and [Book verification](slice03-book-guidance/cdc-verification.md).

The accepted compiler still distinguishes the native syntax check
from compile-time diagnostics for some malformed nested
expressions. The specific boundary is recorded in the compiler
slice. The [legacy threading discovery](../../backlog/discoveries.md)
records the independently reproduced release demo failure.
