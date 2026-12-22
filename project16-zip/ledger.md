# Project16 acceptance ledger

[ZIP plan](project-plan.md) · [Delivery and review](../README.md#delivery-and-review).
Use independently produced archives and expected member bytes. A round trip
through the same implementation alone cannot establish interoperability.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ZIP-01 | Listing preserves identity and directory metadata | Compare ordered names, sizes, methods and CRCs for empty, Unicode and duplicate entries. Exact lookup reports missing and ambiguous names separately. | correctness-grade | Arc01 | open | — | |
| ZIP-02 | Selection avoids unrelated payload work | Read stored and deflated project.xml as bytes and text. Trace reads and inflater inputs with large audio and state. Require zero unrelated inflations and bounded directory overhead. | correctness-grade | Wishlist first test | open | — | Include descriptors and invalid UTF-8. |
| ZIP-03 | Streams stay bounded and report completion accurately | Throttle, cancel and exhaust the same entry. Observe buffer ceiling, cleanup, length and final CRC verdict, including a late mismatch. | serious | Arc02 | open | — | |
| ZIP-04 | Invalid and oversized inputs fail within limits | Exercise unsupported features, broken offsets, overlapping ranges, conflicting headers, truncation, bad CRC and count, directory, input and expanded limits at and beyond each cap. | serious | Arcs01–02 | open | — | Check cumulative reads too. |
| ZIP-05 | New archives interoperate and can be reproduced | Write project.xml and metadata.xml from named bytes. Reopen both independently, compare contents and compare repeated reproducible builds under different clocks. | correctness-grade | Arc03 and first test | open | — | |
| ZIP-06 | Edits preserve unrelated members and original | Replace XML, compare raw compressed payloads and promised metadata, reopen at new offsets and inject a sink failure. Compare original bytes throughout. | serious | Arc04 | open | — | |
| ZIP-07 | Only explicit safe extraction writes files | Use a disposable root and sentinel. Try traversal, absolute and drive paths, duplicates, symlink swaps, existing files and denied access. Check normal nested output and unchanged outside tree. | serious | Arc05 | open | — | |
| ZIP-08 | The staged API supports the complete workflow | Run the definition of done through public imports without archive commands. Increase audio size and compare access traces. | correctness-grade | Composition | open | — | |
| ZIP-09 | Package and teaching examples match the supported profile | Apply delivery checks, inspect selective reader and zero-import builds, run guide examples and record Book and human dispositions. | correctness-grade | Delivery | open | — | |
| ZIP-10 | All five arcs and findings are accounted for | Walk child ledgers and close reports, independently repeat composition and record residual decisions and Duncan's acceptance. | correctness-grade | Project close | open | — | |
