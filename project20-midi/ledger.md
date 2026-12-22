# Project20 acceptance ledger

[MIDI plan](project-plan.md) · [Delivery and review](../README.md#delivery-and-review).
Compare exact events against independent fixture expectations. Evaluate
duration policy separately from the lossless event checks.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MIDI-01 | Both file formats retain timing and identity | Decode known files with running status, zero deltas and multi-byte deltas. Check division, tracks, absolute ticks, ordinals, end timing and channel boundaries. | correctness-grade | Arc01 | open | — | |
| MIDI-02 | Queries isolate track, channel and controller | Request piano CC64, expect only (10,127) and (40,0). Check CC1 and CC11 separately and add another track with overlapping channel and controller. | correctness-grade | Wishlist first test | open | — | |
| MIDI-03 | Unsupported and malformed inputs fail precisely | Exercise unsupported format and division, truncation, bad lengths and status, out-of-range data, overlong deltas, overflow and limit cases. Check track, offset, cause and bounded use. | serious | Arc01 | open | — | |
| MIDI-04 | File writes preserve the performance | Decode both outputs independently. Compare every note, velocity, controller, pitch bend and equal-tick ordinal against expected values, including both release encodings. | serious | Arc02 | open | — | |
| MIDI-05 | Timing and opaque data survive | Compare tempo, meter, marker bytes, unknown meta events and supported system-exclusive payloads after writing. Check explicit refusal for unsupported loss and invalid edits. | serious | Arc02 | open | — | |
| MIDI-06 | Pedal durations retain the raw releases | Apply the plan's voice policy. Compare two attacks, raw releases at 20 and 30 and held ends at 40. Write before and after analysis and compare event streams. | correctness-grade | Wishlist first test | open | — | |
| MIDI-07 | Ambiguity is visible and ordering matters | Compare CC64 values 63 and 64, swapped same-tick events, overlapping identical keys, stray releases and unfinished pedals across isolated channels and tracks. | correctness-grade | Arc03 | open | — | |
| MIDI-08 | Controller and file codecs agree | Run known channel-message vectors through an extension-style consumer and file adapter. Verify exact bytes, invalid lengths and data failures with no ports or file parser in the controller build. | correctness-grade | Arc04 | open | — | |
| MIDI-09 | File and controller consumers compose | Independently reproduce the definition of done from the same staged package. Distinguish synthetic results from any witnessed DAW migration. | correctness-grade | Composition | open | — | |
| MIDI-10 | Delivery and teaching material match the public API | Apply delivery checks, including file-only and no-import builds, run examples and record guide, Book and source review. | correctness-grade | Delivery | open | — | |
| MIDI-11 | All four arcs and findings are reconciled | Walk child ledgers and reports, record independent composition, Duncan's decision and outstanding interoperability limits. | correctness-grade | Project close | open | — | |
