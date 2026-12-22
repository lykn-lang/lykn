# Project17 acceptance ledger

[XML plan](project-plan.md) · [Delivery and review](../README.md#delivery-and-review).
Compare an independently specified ordered tree and expected diagnostics
as well as the reader and writer together.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| XML-01 | Byte and text readers agree on valid documents | Compare trees from UTF-8 and text with mixed content, whitespace, references and Unicode. Check source locations after CRLF and non-ASCII input. | correctness-grade | Arc01 | open | — | |
| XML-02 | Namespace and traversal semantics are stable | Rebind a prefix, change the default namespace and query qualified and unqualified attributes among same-local-name elements. Compare exact order. | correctness-grade | Arc01 | open | — | |
| XML-03 | Absence, empty text and zero remain distinct | Select missing, empty, zero and malformed numeric attributes and check the raw results and explicit conversions separately. | correctness-grade | Wishlist | open | — | |
| XML-04 | Explicit indexes resolve without guessing | Resolve forward and backward IDs, then duplicate and remove a target. Verify identities and error locations and leave unrelated attributes alone. | correctness-grade | Arc02 | open | — | |
| XML-05 | The parser enforces the declared profile without external reads | Check unbound prefixes, duplicate attributes, mismatched tags, broken UTF-8, DTDs, external entities and every resource limit. Observe zero external requests, precise causes and bounded failure. | serious | Arcs01 and 04 | open | — | |
| XML-06 | Label values survive construction and repeated writes | Decode `C&lt;5&gt;` and round-trip `C<5>`, `A⟨4 ♭3 ♭4⟩/D` and `G[4]\|B[4]` twice through text and attributes. Inspect escaping with quotes and ampersands. | correctness-grade | Wishlist first test | open | — | |
| XML-07 | Local edits preserve unknown content | Edit one known attribute beside a namespaced extension, reparse independently and compare unaffected ordered children, text, names and attributes. | serious | Arc03 | open | — | |
| XML-08 | Incremental parsing matches whole input within declared memory limits | Split inside multibyte characters, references and tags. Compare coalesced events, late errors and offsets. Scale siblings at fixed depth and measure retention, cancellation and cleanup. | correctness-grade | Arc04 | open | — | |
| XML-09 | The staged consumer completes the arrangement edit | Reproduce the definition of done with both input modes, ID lookup, edits and a newly built companion. | correctness-grade | Composition | open | — | |
| XML-10 | Distribution and guidance describe the proven surface | Apply delivery checks to query-only, writer and no-import consumers. Run examples and record guide, Book and human review. | correctness-grade | Delivery | open | — | |
| XML-11 | Four arcs and findings have a final disposition | Walk child reports and ledgers, repeat the composed example independently and record Duncan's decision and remaining limitations. | correctness-grade | Project close | open | — | |
