---
project: project17-xml
status: planned
version: "1.0"
planned-release: unassigned
depends-on: []
blocks: [project19-dawproject]
related: [project07-core-library-research, project16-zip]
---

# XML documents and queries

In the [Harmony Slices example](../backlog/stdlib-wishlist.md#lyknxml--structured-documents-and-queries),
a clip called `C<5>` arrives as `C&lt;5&gt;`. A composer should see the
first spelling, and a subsequent save must escape the value exactly once.
The first usable result reads a document and lists the labels of clips on
a selected track, including empty note clips.

Proposed home for `@lykn/xml` is `lang/lib/xml`. This project can start
with standalone XML. [Project16](../project16-zip/project-plan.md) supplies
bytes for a later consumer. [Delivery and review](../README.md#library-projects-1620)
apply. All arcs await selection. The [ledger](ledger.md) covers the whole
roadmap.

## Proposed document model

Define the supported subset against [XML 1.0](https://www.w3.org/TR/xml/)
and [Namespaces in XML](https://www.w3.org/TR/xml-names/). Accept UTF-8
bytes and text. Reject conflicting declarations, ill-formed encoding and
illegal characters with the location and cause. Specify original byte offsets
for byte input and a documented line and column convention for both inputs.
Keep line endings and multibyte characters in the position tests.

Represent names by namespace URI and local name. Retain prefix bindings for
writing. Handle the different default namespace rules for elements and
attributes. Keep ordered text and element children, including whitespace
in mixed content. Record support for comments, processing instructions and
CDATA boundaries explicitly. Unknown element names are ordinary data.

A small traversal interface selects descendants in document order and
filters by attribute. The caller identifies the ID attribute and reference
fields. Preserve the original string and distinguish absence, empty string
and `"0"`. A separate conversion can yield numeric zero or a conversion error.
Return duplicate or unresolved references with their locations. The consumer
decides whether a reference is required.

## Roadmap

| Arc | Usable result in the proposed package | Inputs and exit |
| --- | --- | --- |
| 01 Read and select | Parse bytes or text, traverse by expanded name and attribute, list clip labels | Pinned profile, parser choice and bounded input policy. Pass XML-01–03 and XML-05 on standalone documents. |
| 02 Resolve references | Build an explicit index and follow lane-to-track references | Arc01 tree and caller-selected attributes. Pass XML-04. Supplies the initial Project19 reader. |
| 03 Build and edit | Construct documents, edit labels, serialize and reparse with extensions intact | Arc01 ordered tree and namespace scope. Pass XML-06–07. Supplies the Project19 writer. |
| 04 Read incrementally | Consume chunks and emit ordered events or selected subtrees with bounded retention | Arc01 parsing rules and location model. Pass XML-08 and the composed XML-09–11 checks. |

Use a common event model so the tree builder and incremental reader do not
disagree on character references or namespace scope. A streaming consumer
may deliberately accumulate an ID index. Account for that storage separately
from parser memory. Mark a stopped scan as partial and report late failures
when consuming to the end.

## Limits and choices for the first arc

Keep external resolution off. Propose rejecting DTDs and user-defined
entities in the first profile, with predefined and numeric character
references supported. Bound input, nesting, attributes, token size and
expanded text. Verify the parser does no file or network I/O. Choose an
implementation only after checking that it can enforce those limits,
preserve unknown content and report positions. Full XPath, validation
against schemas, fetching resources and byte-identical serialization
are outside scope.

[Project19](../project19-dawproject/project-plan.md) owns DAWproject
relationships and time units. The generic XML writer accepts ordinary
strings. It handles text and attribute escaping in context and checks
namespace bindings after edits. The application never needs pre-escaped
labels.

## Definition of done

Read the same arrangement from a whole buffer and a chunked source. Resolve
a lane, change a label and build a companion document with the three
wishlist labels. Compare decoded values, child order, extension subtrees
and references after independent reparse. Demonstrate failure locations
and resource bounds on the same staged package. Close the [ledger](ledger.md).

## Version history

- 2026-12-22 v1.0 — Opened from the wishlist. The music example sets the
  round-trip test while the query and ID interfaces remain general.
