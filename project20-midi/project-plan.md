---
project: project20-midi
status: planned
version: "1.0"
planned-release: unassigned
depends-on: []
blocks: []
related: [project07-core-library-research, project19-dawproject]
---

# MIDI files and controller messages

When a piano part loses its sustain in migration, the first useful question
is whether the file still contains the pedal events on the intended channel.
The first usable result is a Lykn program that answers that question for
a chosen track and prints the surrounding notes in original event order.

The [Logic-to-Bitwig example](../backlog/stdlib-wishlist.md#lyknmidi--files-and-controller-messages)
motivates an independent project. No DAWproject library, running DAW,
extension or hardware port is required. Proposed home for `@lykn/midi`
is `lang/lib/midi`. All arcs await selection under the shared
[delivery and review rules](../README.md#library-projects-1620).
See the [acceptance ledger](ledger.md).

## Representation and boundaries

Pin the [Standard MIDI Files specification](https://midi.org/standard-midi-files-specification)
and [MIDI 1.0 controller definitions](https://midi.org/midi-1-0-control-change-messages)
before fixing the API. Share channel-message values and byte encoding
between file and controller consumers. Keep file delta times, track chunks,
running-status context, meta events and file-specific system-exclusive
framing in the file layer. Give the message-only entry point an explicit
complete-message contract. Port discovery, scheduling, transport framing,
Bitwig bindings, MIDI 2.0 and device behaviour are outside scope.

Support file formats 0 and 1 with ticks per quarter note initially. Preserve
the division, track boundaries, absolute ticks and original ordinal within
each track. Retain velocity on both attacks and releases, controller values,
pitch bend, tempo, meter, markers and opaque unknown meta payloads. Keep
explicit note-off distinct from note-on with zero velocity in the event
stream. Derive deltas at write time. Equivalent event sequences may use
different running-status encodings.

Expose channel numbering explicitly at the user boundary. Never infer a
cross-track performance order from equal ticks. Any merged view needs an
explicit stable tie rule and must retain source positions. Reject unsupported
formats or divisions with a specific error. Specify handling of system
exclusive data, text encoding, end-of-track timing and unrecognised chunks
before enabling writes. Preserve unsupported opaque data safely or decline
the write before losing it.

## Roadmap

| Arc | Usable result in the proposed package | Inputs and exit |
| --- | --- | --- |
| 01 Inspect | Read a format 0 or 1 passage, list events and query a controller by track and channel | Independent byte fixtures, supported timing profile and channel decoder. Pass MIDI-01–03. |
| 02 Interchange | Write files preserving event values, tick positions and simultaneous order | Arc01 event model and independent reader. Pass MIDI-04–05 on both formats. |
| 03 Sustain | Derive key-held and pedal-held intervals with links back to source events | Arc01 ordered stream and agreed pairing policy. Pass MIDI-06–07 and verify no change to Arc02 output. |
| 04 Controller reuse | Encode and decode complete channel messages without the file reader | Arcs01–02 shared codec and a host-free extension example. Pass MIDI-08 and compose MIDI-09–11. |

Check declared lengths against remaining input before allocation. Limit
track and event counts, variable-length values, payload sizes and tick
accumulation. Errors carry track, byte offset and cause where available.
Never silently drop events to recover from truncation or overflow.

## First test and sustain policy

Use this synthetic format 0 passage, with displayed channels numbered 1–16.
The rows define the exact order at a shared tick. Repeat in format 1 with
a timing track, a piano track and another track carrying its own channel 1
pedal events. Querying the piano track must exclude those events.

| Tick | Channel | Event in file order |
| ---: | ---: | --- |
| 0 | 1 | Note 60 on, velocity 90 |
| 10 | 1 | CC64 value 127 |
| 10 | 2 | CC1 value 23 |
| 20 | 1 | Note 60 off, release velocity 42 |
| 20 | 1 | Note 60 on again, velocity 73 |
| 20 | 2 | CC11 value 91 |
| 30 | 1 | Note 60 on, velocity 0 |
| 40 | 1 | CC64 value 0 |

The channel 1 CC64 query returns exactly ticks 10 and 40. Raw release
ticks remain 20 and 30. For the proposed independent-voice view, both
released voices remain pedal-held until tick 40. The second attack never
erases the first. This convention describes pedal state. Actual decay
depends on the instrument. Document how overlapping held keys are
paired, how an unmatched release is exposed and what an unfinished pedal
means. Keep unresolved ends visible. Test values 63 and 64 and reverse
pedal-down and release at the same tick to check event-order sensitivity.

## Definition of done

Through staged public imports, read, query, derive durations, write and
independently decode both files. Compare each event with its expected
track, tick, ordinal, kind and payload. Pass equivalent channel messages
through a controller consumer without loading file code. Record any actual
migration comparison separately. A synthetic pass cannot establish which
application lost sustain. Close the [ledger](ledger.md) on the composed API.

## Version history

- 2026-12-22 v1.0 — Opened from the migration example. Preserved raw
  releases and separated the pedal interpretation from interchange.
