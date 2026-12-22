# Project19 acceptance ledger

[Arrangement plan](project-plan.md) · [Delivery and review](../README.md#delivery-and-review).
Retain independently derived expected coordinates. Separate a structural
reopen from an actual import into a named host.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DAW-01 | The inventory preserves hierarchy, identity and order | Trace tracks, lane targets, nested clips, reused and empty clips, markers and automation against a known tree. Inject duplicate and missing IDs. | correctness-grade | Arc01 | open | — | |
| DAW-02 | Media references are explicit and safe to inspect | Mix embedded and relative audio, missing files, escaping paths and opaque state. Observe no implicit media or state access and check opt-in resolution against the correct base. | serious | Arc01 | open | — | |
| DAW-03 | Linear conversion gives one shared frame per boundary | Check all eleven boundaries at 96 and 48 kHz including beat 36 and 220. Use fractional-frame and offset controls to distinguish absolute rounding from accumulated durations. | correctness-grade | Wishlist first test | open | — | |
| DAW-04 | Invalid or incomplete coverage stops output | Try one frame short, a gap, overlap, collapsed span, missing origin and unhandled mapping. Identify the offending range and verify zero output writes. | serious | Arc02 | open | — | |
| DAW-05 | Labels, identities and filenames stay distinct | Reopen three C<5> occurrences, slash and division-slash collisions and Unicode labels. Compare exact display strings and distinct safe deterministic names. | correctness-grade | Wishlist first test | open | — | |
| DAW-06 | A separate companion preserves inputs | Independently inspect the two XML members, schema profile, ID links and relative media paths. Compare source and bounce bytes before and after success, collision and interrupted write. | serious | Arc03 | open | — | |
| DAW-07 | The companion survives relocation and host import | Move the tree and open in a recorded Bitwig version. Witness labels, clip placement, duration and linked audio with the old base unavailable. | correctness-grade | Arc03 | open | — | Human witness required for this claim. |
| DAW-08 | Tempo, meter and clip offsets compose | Compare hand-calculated bar, beat, second and frame coordinates across nested placement, offset and tempo and signature changes. Include a case where fixed tempo fails. | correctness-grade | Arc04 | open | — | |
| DAW-09 | Warp mapping is bounded by its declared profile | Check anchors and interior points, then ambiguous loops, unsupported curves, missing or reversing anchors. Compare output placement or explicit refusal. | serious | Arc04 | open | — | |
| DAW-10 | The complete workflow composes | Stage ZIP, XML, WAV and arrangement APIs. Generate both ten-span companions and a variable timeline case. Compare cuts, reopened projects and actual audio bytes without external format tools. | correctness-grade | Composition | open | — | |
| DAW-11 | Package and guidance show the real dependencies | Apply delivery checks including inspection without WAV and a no-import app. Run the example and record guide, Book and source review. | correctness-grade | Delivery | open | — | |
| DAW-12 | Four arcs, dependency versions and findings are reconciled | Walk reports and ledgers, repeat the composition independently and record Duncan's decision and interoperability limits. | correctness-grade | Project close | open | — | |
