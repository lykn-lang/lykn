# S02 Book draft review

2026-12-20. Read-only review of the three uncommitted pages in the reader
candidate, before compiler activation. This is prose review, not execution or
final acceptance.

Chapter 4 introduces the ADT terms before using Delivery, ties grouped
declarations to source order and follows the same value through an ordinary
alias and sequential local let. Section 10.6 gives complete initializer,
call-argument and locally constructed function-result examples. Its selected
Shipped partial is a useful controlled contrast: the runtime-selected arm is
present, yet the complete declared family remains the coverage obligation.
Section 10.7 distinguishes value aliases from namespace aliases and names the
current lykn(source) limit, including the retained defensive runtime throw.

One clarification was sent to reader CC and arbiter: zero-field values are
excluded as starting origins for S02, but zero-field sibling cases still count
in a proved fielded constructor's family. The draft's short zero-field clause
could otherwise be read as excluding siblings. No other prose blocker was
identified.

## Frozen Book reproduction

Independently cloned frozen Book 2070462cf7d5d9321889fc7aa6af8a7667883bd2.
Only the three assigned pages changed; both required trailers are adjacent.
The final zero-field paragraph incorporates the clarification above. The two
native-only negatives are explicitly labelled text specimens because the real
documentation runner delegates compile-fail examples to the unchanged Public
compiler. Their native diagnostic claims require direct native execution.

The actual repository S25 extractor, rebuilt independently during preflight,
extracted lisp and text fences from these exact pages (one test ran and passed).
make-book-request.lykn only prepares that real extractor's request;
replay-book.lykn selects six exact Delivery blocks plus the documented
constructor-only exercise. All seven pass the repaired baseline/runtime
oracle through native checked/stripped and strict Public. This includes
successful selected-Shipped partial handling and the omitted-Collected runtime
throw, which are deliberately different Public outcomes.

The independent clone built HTML and EPUB with real mdbook, mermaid and EPUB
tools. The existing genuine cached Creative Commons badge was copied before
rendering; no replacement asset or network fabrication. Both backends
completed. The existing mermaid 0.5.0/0.5.4 version warning remains nonblocking.
The EPUB passes unzip integrity validation; emitted HTML and EPUB chapter
content retain both diagnostic specimens, expected outputs, Public boundary,
exercise and zero-field sibling clarification. These are rendered-content and
archive checks, not a new visual-design audit. The Book clone remains clean.

Exact finished-compiler native execution and chapter wrapper gates remain
pending. Render log: target/book-render.log; source observations:
target/before-book.json; EPUB text: target/book-epub-chapters.xhtml.
