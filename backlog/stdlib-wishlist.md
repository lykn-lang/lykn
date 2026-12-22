# Lykn standard library wishlist

This is a shared notebook for library ideas from real projects. Package names are
provisional. Placement in the standard library, package ownership, priorities
across projects and release targets are open. See the related
[core library research](../project07-core-library-research/project-plan.md).

## Adding a suggestion

Search for an existing capability first. If you have another use for it, add a
dated example under that entry. Preserve earlier examples and record competing
requirements side by side. For a new idea, copy the template at the end and
append it under **Further suggestions**. A sentence about a real task and one
example of success are enough to start.

## Music production and interchange

**2026-12-22 · Bitwig / Autumn Tea · Harmony Slices**

A composer names empty MIDI clips on a Harmony track using Open Tone Harmony
(OTH) notation. A Lykn tool reads those divisions from a DAWproject export,
cuts a bounced piano WAV for PaulXStretch, and makes a second arrangement with
the named clips. The current solution uses command-line tools for ZIP and XML,
and hand-written Lykn for RIFF parsing, timing and frame slicing.

I would start with ZIP and XML to remove the external tool dependencies, then
extract the proven WAV operations. DAWproject can build on ZIP and XML. MIDI
solves a separate migration problem and can proceed independently. This order
reflects this workflow only.

### `@lykn/zip` — selective archive access

- List entries and inspect names, compressed and uncompressed sizes, methods
  and checksums. Open one member as bytes, text or a bounded stream.
- Support stored and deflated entries. Write archives from named byte sources,
  retain untouched members when editing and offer reproducible output.
- Report ambiguous names, unsupported methods, corrupt data and size limits.
  Keep disk extraction explicit and reject paths that escape its destination.

**First test.** Read only `project.xml` from a project containing a large WAV
and plug-in state. Verify the reader never decompresses the audio. Write a
two-entry companion archive and reopen both XML documents.

**2026-12-22 follow-up.** [Project16 · ZIP plan](../project16-zip/project-plan.md)
and [acceptance ledger](../project16-zip/ledger.md) opened for planning.

### `@lykn/xml` — structured documents and queries

- Parse UTF-8 bytes or text with namespace-aware element and attribute access,
  ordered children and source locations on errors. Support incremental reads
  for large arrangements.
- Select descendants by tag and attribute, follow references by ID and
  distinguish missing values from empty strings and numeric zero. A small
  traversal API would cover the first use case. Full XPath can wait.
- Build and serialize documents with correct escaping. Preserve unknown
  elements on edits. Leave external resource resolution disabled by default.

**First test.** Read `C&lt;5&gt;` as `C<5>`, preserve `A⟨4 ♭3 ♭4⟩/D` and
`G[4]|B[4]`, then write and reparse all three without double escaping.

**2026-12-22 follow-up.** [Project17 · XML plan](../project17-xml/project-plan.md)
and [acceptance ledger](../project17-xml/ledger.md) opened for planning.

### `@lykn/wav` — frame-accurate audio access

- Inspect sample rate, channels, encoding, sample width, frame count and data
  offsets without reading an entire recording. Handle RIFF padding, extra
  chunks, integer PCM and IEEE float, including stereo Float32 at 96 kHz.
- Read frame ranges and copy half-open intervals `[start, end)` directly to
  new WAVs. Keep conversion and resampling explicit. Recalculate chunk sizes
  and sample counts, and let the caller drop or rebase time-dependent markers.
- Offer block iteration for peak, invalid-sample and discontinuity analysis.
  Report malformed headers and truncated chunks with byte offsets.

**First test.** Split 165 seconds of stereo Float32 at 96 kHz into ten spans.
Rejoining the payloads must recover all 15,840,000 frames, byte for byte.
Repeat at 48 kHz and check the same musical boundaries.

**2026-12-22 follow-up.** [Project18 · WAV plan](../project18-wav/project-plan.md)
and [acceptance ledger](../project18-wav/ledger.md) opened for planning.

### `@lykn/dawproject` — musical arrangements

- Compose the ZIP and XML APIs. Expose track hierarchy, stable IDs, lanes,
  nested clips, empty note clips, audio references, markers and automation.
  Distinguish embedded media from paths relative to the project.
- Model beats, seconds, bars and frames explicitly. Resolve clip offsets,
  tempo and meter changes and warp markers. Round shared boundaries once.
  Surface unsupported mappings rather than silently assuming a fixed tempo.
- Start with a single linear bounce and contiguous annotations. Generate a
  separate arrangement with relative media links. Preserve the source and
  keep the original musical label independent of filename substitutions.

**First test.** Map 220 beats to 165 seconds. The first 36 beats end at
frame 2,592,000 at 96 kHz. Keep three occurrences of `C<5>` distinct, preserve
the slash in clip labels and substitute `∕` only in filenames. Reject a short
replacement take or an unexplained gap in the annotation track.

**2026-12-22 follow-up.** [Project19 · DAWproject plan](../project19-dawproject/project-plan.md)
and [acceptance ledger](../project19-dawproject/ledger.md) opened for planning.

### `@lykn/midi` — files and controller messages

- Read and write Standard MIDI Files, initially formats 0 and 1. Preserve
  absolute ticks, simultaneous event order, channels, note velocities,
  controllers, pitch bend, tempo, meter, markers and unknown meta events.
- Provide queries for a controller on a selected track and channel. Offer
  pedal-aware note durations as a derived view while retaining raw releases.
- Share message encoding and decoding with controller extensions. Keep port
  discovery, scheduling and Bitwig host bindings separate from the codec.

**First test.** Round-trip a piano passage with CC64 down, note-off, repeated
note and CC64 up. Verify exact event order and values. Include CC1 and CC11
on another channel to catch accidental merging. This addresses sustain loss
encountered during the Logic-to-Bitwig migration.

**2026-12-22 follow-up.** [Project20 · MIDI plan](../project20-midi/project-plan.md)
and [acceptance ledger](../project20-midi/ledger.md) opened for planning.

## Further suggestions

Append new entries here. Group related ideas under a domain heading as needed.

### Template — proposed name or capability

- **Date and context** — Which project or conversation prompted this?
- **Use case** — What are you trying to do, and how do you do it today?
- **Smallest useful API** — Which operations, inputs and outputs matter?
- **First test** — What concrete example should work? What must survive?
- **Open questions** — What should remain separate? Are there related entries?
- **Follow-up** — Add a dated link if the idea moves to research or delivery.
