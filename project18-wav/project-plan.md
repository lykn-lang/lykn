---
project: project18-wav
status: planned
version: "1.0"
planned-release: unassigned
depends-on: []
blocks: []
related: [project07-core-library-research, project15-named-options-and-filesystem, project16-zip, project19-dawproject]
---

# Frame-accurate WAV access

The [Harmony Slices request](../backlog/stdlib-wishlist.md#lyknwav--frame-accurate-audio-access)
starts with a working Lykn solution. The first reusable increment opens a
96 kHz stereo Float32 bounce, reads its format and returns a requested
frame range without loading the recording. The composer can then make
PaulXStretch inputs without changing a single sample bit.

Proposed home for `@lykn/wav` is `lang/lib/wav`. All arcs are planned.
[Delivery and review](../README.md#library-projects-1620) and the
[project ledger](ledger.md) apply. When opening Arc01, locate the existing
Lykn operations with Duncan, verify provenance and compare their outputs
against independently known bytes. No private bounce or script is assumed
available or cleared for inclusion.

## Units and file contract

Use the [RIFF structure](https://learn.microsoft.com/en-us/windows/win32/xaudio2/resource-interchange-file-format--riff-)
and the chosen WAVE format definitions to specify a little-endian profile.
Walk declared chunk boundaries and odd-byte padding within the container
and physical source. Skip large unknown chunks by offset. Report the failing
chunk and byte offset for inconsistent lengths, missing format or data,
truncation, invalid alignment or an incomplete final frame.

Expose sample rate, channel count, encoding, container width, valid bits
where known, bytes per frame, frame count and payload offsets. A frame
contains one sample per channel. Validate alignment before computing
`data offset + start × bytes per frame`. Check all products and sums before
seeking or allocating. Use nonnegative integer frame indices and half-open
ranges. Reject reversed or out-of-bounds ranges. Specify the empty range
policy separately for reads and file creation.

The copy path transfers original bytes. Analysis decodes samples in blocks
and keeps frame and channel identity. This separation protects negative
zero and non-finite floating-point payloads. No implicit normalisation,
resampling, bit-depth conversion, fades or repair. Beat conversion belongs
to [Project19](../project19-dawproject/project-plan.md). The WAV package
only needs the resolved frame boundaries.

## Roadmap

| Arc | Usable result in the proposed package | Inputs and exit |
| --- | --- | --- |
| 01 Inspect and read | Query metadata and read exact stereo Float32 ranges | Seekable source, small known-byte files and a sparse large fixture. Pass WAV-01–03 for this profile. |
| 02 Split a bounce | Write standalone segments with corrected headers and an explicit marker policy | Arc01 and a bounded sink. Pass WAV-04–06 at 96 and 48 kHz. Enables the Harmony Slices audio example. |
| 03 Extend the format table | Inspect, read and split integer PCM and other agreed IEEE float widths | Arcs01–02 and independent sample vectors. Pass WAV-01–06 across the declared matrix and WAV-07. |
| 04 Analyse blocks | Locate channel peaks, invalid samples and jumps across successive frames | Arc03 decoders and explicit thresholds. Pass WAV-08 and recompose WAV-09–11. |

Propose PCM 8, 16, 24 and 32 bits and IEEE Float32 and Float64. Decide
extensible headers, channel masks and valid-bit support against the first
fixtures. Report unsupported encodings, multiple ambiguous data chunks
and output beyond classic RIFF limits before writing. RF64, compressed
audio, playback and DSP are outside this roadmap.

For each output recalculate RIFF and data sizes, padding and applicable
sample counts including `fact`. Specify which ancillary chunks can be
copied. Offer explicit drop or rebase for supported timed markers. Retain
a cue at the start and move an end-boundary cue to the next span. Report
unknown time-dependent metadata and any discarded information. Preserve
the source and make failed writes identifiable.

## Definition of done

Use the following **synthetic** shared fixture with Project19. Only the
first cut, endpoint and ten-span requirement come from the wishlist.
At a constant 80 beats per minute use beat boundaries
`0, 36, 52, 72, 96, 112, 132, 156, 176, 196, 220`. Supply their frame
equivalents directly to this library. Fill the channels with distinct,
position-dependent patterns so skipped, repeated or swapped frames show up.

| Rate | First end at 27 s | Frames in 165 s | Stereo Float32 payload bytes |
| --- | ---: | ---: | ---: |
| 96 kHz | 2,592,000 | 15,840,000 | 126,720,000 |
| 48 kHz | 1,296,000 | 7,920,000 | 63,360,000 |

Reopen all ten files independently at each rate and compare concatenated
data payloads directly to that rate's original. Check every boundary as
well as the total. Analyse the source and compare against a continuous
scan of the rejoined payloads. Close the ledger on the staged candidate.

## Version history

- 2026-12-22 v1.0 — Opened from the wishlist with byte-exact copying,
  a shared ten-span example and separate decoded analysis.
