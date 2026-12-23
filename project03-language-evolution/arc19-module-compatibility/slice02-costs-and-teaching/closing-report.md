# Measured output and teaching

Private guide `9640eba24a5268a27f9582011d5c0240899eeb70` and Book
`4befccc0672d5d1dce86dfb2d2e95951d220599b`. Compiler and libraries
remain byte-identical to the [green integrated build](../../arc18-imported-helper-evidence/promotion.md).

## CT-01 · Costs

Deno 2.9.6, macOS ARM64. Each cell gives minified bytes followed by
gzip bytes. The consumer uses one emitted constructor at two types.

| Native build | Counter | Unused sell import | Import omitted |
| --- | ---: | ---: | ---: |
| Checked writable | 1,663 / 565 | 803 / 298 | 24 / 44 |
| Checked frozen | 1,668 / 568 | 808 / 301 | 24 / 44 |
| Stripped writable | 1,437 / 463 | 803 / 298 | 24 / 44 |
| Stripped frozen | 1,442 / 466 | 808 / 301 | 24 / 44 |

All twelve bundled programs ran. The native profiles shared the
singleton and reused the same owner and constructor through the
re-export. Each produced 10,000 distinct live fielded cases.
Five warmed trials per variant retained 20,000 results each.
The final checked means were 41.24 ms writable and 39.44 ms frozen,
stripped 39.22 and 39.21 ms. The earlier trial reversed the direction.
See [interpretation](cdc-retrospective.md). The unchanged ordinary
compiler is 114,682 bytes gzip under the 114,688-byte budget. This
compiler cost is separate from the generated client.

## CT-02 and CT-03 · Teaching and gates

Reviewed guides 00, 03–06, 10, 15–16 and the relevant named-option
and filesystem sections for overlap. Guide 15 now explains how to
rebuild a stale dependency, where the profile is chosen and which
route supports a generic export. Chapter 14 preserves an existing
display by creating a new reading, Chapter 16 shows the rebuild and
module-entry diagnostic, Chapter 33 shows the observed size difference.

The guide-only diff passed cited paths and all 500 runnable documentation
checks. The new Book passed 15 tooling tests, HTML and EPUB,
archive integrity, the new headings and measured values, the existing
five exact lesson blocks, and 543 runnable examples. The compiler root
and absolute Book source resolved the Chapter 29 macro. No compiler
sources changed after the full M2 local and hosted checks.

[Measurements, attempts and Book logs](artifacts/cost-and-book.tar.gz)
· [Verification](cdc-verification.md) · [Project handoff](../closing-report.md).
