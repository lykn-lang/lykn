---
project: project16-zip
status: planned
version: "1.0"
planned-release: unassigned
depends-on: []
blocks: [project19-dawproject]
related: [project07-core-library-research, project15-named-options-and-filesystem, project17-xml, project18-wav]
---

# Selective ZIP access

A musician wants a few kilobytes of arrangement data from an archive
dominated by a piano recording and plug-in state. The first useful result
is a Lykn program that lists the archive and returns just `project.xml`.
It must work without invoking an archiver or expanding the other entries.

This opens the [ZIP request](../backlog/stdlib-wishlist.md#lyknzip--selective-archive-access)
from Harmony Slices. The proposed home is `lang/lib/zip`, with selective
`@lykn/zip` imports. [Delivery and review](../README.md#library-projects-1620)
apply. Only the roadmap and [ledger](ledger.md) are open.

## Proposed contract

Use the [PKWARE ZIP specification](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT)
to pin the supported record types, flags and limits. Start with single-volume
stored and deflated members. Review raw DEFLATE support and the permitted
implementation route before committing to a backend. Recognise ZIP64,
encryption and split archives and report unsupported cases explicitly.
Decide ZIP64 scope from the sizes of real session exports before promising
large-session compatibility.

A caller supplies bytes or a seekable source. Read the bounded tail and
directory, validate ranges and expose entries in directory order. Keep an
entry handle, original name bytes, decoded name, method, both sizes and CRC.
An exact-name lookup can fail for absence or ambiguity. Never silently
choose between duplicates or collapse distinct spellings into one path.

Opening an entry checks its local header against the directory, accounting
for descriptors. Return bytes, strictly decoded text or a bounded stream.
Limit entry count, directory bytes, compressed input and actual expanded
output per member and in aggregate. Check sizes and CRC at completion.
Cancellation and early close cannot certify integrity. Make incomplete
results distinguishable from verified ones and release resources on failure.

## Roadmap

| Arc | Usable result in the proposed package | Inputs and exit |
| --- | --- | --- |
| 01 Selective read | List entries and read one stored or deflated document as bytes or text | Range source, agreed decoder and independent fixture. Pass ZIP-01–02 and applicable ZIP-04 cases. Unblocks initial Project19 reads. |
| 02 Streaming | Feed a selected member to an incremental consumer with backpressure | Arc01 handles and counters. Pass ZIP-03–04 with unknown or misleading declared sizes. |
| 03 Creation | Write new archives from ordered named byte sources, including reproducible mode | Arc01 reader and approved encoder. Pass ZIP-05 with an independent reader. Supplies the Project19 companion writer. |
| 04 Editing | Replace one member in a new archive and copy untouched compressed payloads | Arcs01–03. Pass ZIP-06 with opaque media and state, including forced write failure. |
| 05 Extraction | Extract explicitly selected entries to a caller-chosen root | Arc02 and a host adapter that can enforce containment throughout writes. Pass ZIP-07 and recompose ZIP-08–10. |

[Project19](../project19-dawproject/project-plan.md) needs neither extraction
nor archive editing to produce a fresh companion. [Project17](../project17-xml/project-plan.md)
owns XML interpretation. A failed XML parse cannot change the ZIP reader's
integrity verdict.

## Write policy and limits

Specify output name encoding, order, timestamp, attributes, extra fields and
compression settings. Offer a reproducible stored profile first. Define the
encoder/version boundary for any deflated reproducibility claim. For edits,
preserve supported untouched metadata and compressed bytes while rebuilding
offsets. Reject edits that would discard opaque required fields. Preserve
the source and report partial destinations on sink failure.

Keep listing and member access free of filesystem writes. For extraction,
preflight duplicate destinations, absolute paths, drive prefixes, alternate
separators, traversal, links and overwrite policy. Enforce containment at
open time even if a parent changes. If the host cannot guarantee that,
refuse extraction on that host. Automatic recursive unpacking, encryption
and archive repair are outside this plan.

## Definition of done

A fresh consumer reads only the project member, writes and independently
reopens a two-document companion, edits a copy without changing the media,
and extracts a chosen file safely. Record bytes read separately from
bytes inflated. Verify both against a fixture whose audio grows while the
selected document stays fixed. Close every [ledger row](ledger.md) against
the same candidate, including the declared unsupported cases.

## Version history

- 2026-12-22 v1.0 — Opened from the wishlist. Split selective reading,
  writing, editing and disk extraction so each has an observable safety test.
