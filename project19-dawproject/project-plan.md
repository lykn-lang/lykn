---
project: project19-dawproject
status: planned
version: "1.0"
planned-release: unassigned
depends-on: [project16-zip, project17-xml]
blocks: []
related: [project07-core-library-research, project18-wav, project20-midi]
---

# DAWproject arrangements

A composer names empty clips on the Harmony track, bounces a piano part
and wants the same musical divisions in a second arrangement. The first
usable result lists each annotation, its identity, its interval and the
associated audio reference from a DAWproject export. It uses Lykn throughout
and leaves both session and recording untouched.

This opens the [arrangement request](../backlog/stdlib-wishlist.md#lykndawproject--musical-arrangements).
Proposed home for `@lykn/dawproject` is `lang/lib/dawproject`. All arcs are
planned under [delivery and review](../README.md#library-projects-1620).
The [ledger](ledger.md) distinguishes interchange, timing and a real DAW
import.

## Inputs and boundaries

Pin the [DAWproject format and schema pair](https://github.com/bitwig/dawproject#format-specification)
and producer version with the fixtures. Use [ZIP](../project16-zip/project-plan.md)
for members and [XML](../project17-xml/project-plan.md) for UTF-8 documents,
selection, references and writing. Consume their accepted operations as
they land. No dependency on ZIP extraction or on the incremental XML API
for the first bounded document.

Represent the source as a hierarchy with a separate ID index. Keep tracks,
lanes, nested clip paths, empty note clips, audio events, markers, automation
targets and source order. Reject ambiguous IDs and broken required links.
Retain source IDs where available. Give each occurrence its own identity
even when a nested clip is reused. Never key the arrangement by display name.

Distinguish embedded member names from external paths relative to the
project. Inspect references without opening media. Resolve external files
only against an explicit base and caller policy. Report missing or escaping
targets. Do not load plug-ins or execute state. Treat OTH labels as opaque
Unicode. MIDI-file decoding and harmonic interpretation are separate tasks.

## Roadmap

| Arc | Usable result in the proposed package | Inputs and exit |
| --- | --- | --- |
| 01 Inventory | Select a Harmony track by identity, list annotations and trace audio references without extracting media | ZIP Arc01, XML Arcs01–02 and a pinned export profile. Pass DAW-01–02. |
| 02 Linear timeline | Produce a validated cut list for contiguous annotations over one linear bounce | Arc01, explicit origin, tempo, sample rate and frame count. Pass DAW-03–04 and the naming check in DAW-05. |
| 03 Companion arrangement | Create a new project with named clips and relative links to separate audio files | Arc02, ZIP Arc03, XML Arc03 and supplied media. Pass DAW-05–07. Use WAV Arc02 in the complete example. |
| 04 Variable timelines | Resolve nested offsets, tempo and meter changes and supported warp mappings for reading and companion generation | Arcs01–03, independently worked timelines and explicit support table. Pass DAW-08–09 and recompose DAW-10–12. |

[WAV](../project18-wav/project-plan.md) supplies the end-to-end example's
header inspection and exact copies. Keep the core interface usable with
caller-provided descriptors and pre-cut files. WAV readiness affects that
example only. The arrangement package does not own audio decoding, stretching
or a general DAW editor. The metadata lists package prerequisites. DAW-10
also needs the accepted WAV slicing API for project closure.

## Timeline and output design

Keep beats, bars, seconds and integer frames distinct at API boundaries.
Resolve each clip's placement in the parent, its content offset and its
declared time unit before projecting to media time. For the first profile
require an explicit constant tempo, a linear source and known start alignment.
A global duration ratio alone cannot justify a mapping.

Build one ordered table of shared boundaries. Convert each absolute boundary
once, then take adjacent frame pairs as half-open intervals. Document the
precision and tie rule before implementation. Check fractional-frame cuts,
a collapsed interval, an offset take and the final endpoint. Reject an
unexplained gap, overlap, insufficient coverage or a short replacement take
before producing files. Identify the offending clips and expected range.

For Arc04, integrate piecewise tempo over beat intervals, use meter changes
to locate bars, then apply the relevant source mapping in its declared units.
Test changes exactly on and inside a clip. Require an explicit supported
interpolation rule between warp anchors. Reject ambiguous loops, unsupported
ramps, missing anchors or nonmonotone maps with context. Do not substitute
a constant tempo. Preserve unrelated events in the inventory and document
which are emitted or omitted from the new arrangement.

Construct new `project.xml` and `metadata.xml` documents. Use stable output
IDs and deterministic filenames with occurrence suffixes. Preserve `/` in
the display label and substitute `∕` only in the filename. Check collisions
after substitution and filesystem normalization. Preflight all destinations,
refuse overwrites and report partial output on failure. Keep the companion
separate from the original. It need not clone the session's devices or mix.

## Definition of done

Run the [synthetic ten-span fixture](../project18-wav/project-plan.md#definition-of-done)
at both rates. At 80 BPM, 220 beats span 165 seconds and beat 36 lands at
27 seconds, frame 2,592,000 at 96 kHz or 1,296,000 at 48 kHz. Include three
distinct occurrences of `C<5>`, a slash label and a literal division slash.
Compare every planned interval with the actual written payload.

Move the companion and its media together. Reopen both XML documents, check
references independently and witness import into a named Bitwig version.
Compare order, labels, duration and media resolution. Keep a pending human
import visible until witnessed. Repeat with a changing-tempo fixture where
the constant-tempo shortcut would give a different answer. For example,
four beats at 60 BPM followed by four at 120 BPM take six seconds. A
constant 80 BPM gives the same total but puts the change at three seconds
instead of four. Check frame 384,000 at the change and 576,000 at the
end at 96 kHz. Account for all [acceptance rows](ledger.md) on one candidate.

## Version history

- 2026-12-22 v1.0 — Opened from Harmony Slices. Separated the initial
  inventory, linear cut list, companion export and variable timeline work.
