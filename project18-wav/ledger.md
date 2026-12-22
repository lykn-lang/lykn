# Project18 acceptance ledger

[WAV plan and fixture](project-plan.md#definition-of-done) ·
[Delivery and review](../README.md#delivery-and-review).
Keep header interpretation, payload equivalence and sample analysis as
separate checks. A matching duration alone is insufficient.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| WAV-01 | Inspection reads bounded metadata | Trace reads on a large source with odd padded and unknown chunks. Compare rate, channels, encoding, widths, stride, count and offsets with known values. | correctness-grade | Arc01 | open | — | |
| WAV-02 | Frame ranges select complete interleaved frames | Compare exact channel bytes for first, interior, final and empty reads. Exercise short reads, reversed, fractional, negative and past-end requests. | correctness-grade | Arc01 | open | — | |
| WAV-03 | Malformed input fails at the right byte | Corrupt RIFF and chunk sizes, padding, alignment, format, sample count and last frame. Assert offset, cause and absence of unbounded reads or allocations. | serious | Arc01 | open | — | |
| WAV-04 | Each slice is a valid standalone WAV | Reopen independently, compare format, data, RIFF size, padding and applicable fact count. Simulate size overflow and sink failure. Check original and partial output. | serious | Arc02 | open | — | |
| WAV-05 | Timed metadata follows caller policy | Drop and rebase cues before, at and after both boundaries. Check new offsets, associated labels and explicit disposition of unsupported chunks. | correctness-grade | Arc02 | open | — | |
| WAV-06 | All twenty outputs recover their two sources | Compare all ten payloads per rate in order to the plan's source bytes, offsets and frame totals, including distinct floating-point bit patterns. | serious | Wishlist first test | open | — | No sample conversion. |
| WAV-07 | Advertised PCM and float variants agree with independent vectors | Exercise each supported width and channel layout, signed extremes, unsigned silence, packed 24-bit and non-finite floats. Reject every excluded profile explicitly. | correctness-grade | Arc03 | open | — | |
| WAV-08 | Block boundaries do not change analysis | Seed known peaks, non-finite samples and jumps on both sides of block edges. Compare indices, channels and values against a continuous scan at several block sizes. | correctness-grade | Arc04 | open | — | |
| WAV-09 | Staged inspection, splitting and analysis compose | Perform the two-rate workflow through public imports with bounded buffers, cancellation and denied file permissions. Compare independent reopens and continuous analysis. | correctness-grade | Composition | open | — | |
| WAV-10 | Package and guidance expose only proven operations | Apply delivery checks including inspection-only and no-import consumers. Run guide examples and record Book and source review. | correctness-grade | Delivery | open | — | |
| WAV-11 | Four arcs and all findings are reconciled | Walk child reports and ledgers, repeat the composed test independently and record Duncan's acceptance and remaining profile limits. | correctness-grade | Project close | open | — | |
