# Independent source-guidance verification

## Compiler composition

| Role | Exact language revision | Outcome |
| --- | --- | --- |
| Release baseline | `fede5999b6b40bc4e35637e7edf95ae759445345` | Both raw owner-shadow regressions pass; focused `raw_` suite 12/12 |
| Initial composition | `69550df9721f1a2794f9e9409815cb9504e46178` | Full gate reaches Rust and the two owner-shadow tests fail; 1,273 Lykn language unit tests pass |
| Corrected composition | `fc24b42019d4464d5375557662792cb00732340c` | Independently accepted; complete `make check` passes |

The five accepted compiler commits applied linearly onto the pinned
release. The only range-diff change before the corrective commit is
the surrounding resolver helper signature already made visible by
the release. The gate caught an interaction with release lexical
owner capture that patch application alone could not see. A raw
`let` normalized from a kernel escape can lose its prefix. The
surface binding collector did not project that raw declaration's
name, so type lookup incorrectly captured an outer owner. The
correction preserves raw declarations, including explicit kernel
destructuring, and keeps surface binding entries out of following
siblings.

The separate Luna 6/high reviewer used a fresh detached snapshot and
ran the unchanged release tests, added escape and sibling controls,
real native runtime probes, and the full repository gate. Focused
`cargo test -p lykn-lang --lib raw_` passed 13/13. Both additional
focused tests passed. `make check` exited zero, including 1,278 native
language unit tests, the other workspace Rust suites, 1,675 corpus
tests with 76 steps, 484 documentation tests, Clippy, formatting,
syntax and lint. Five public and embedded JS mirror pairs match.
Native output also verified the shadowing, empty, macro and transfer
controls, raw scalar and patterned declarations, object keys, and
patterned raw loop. Both owner-specific witness files passed the
native CLI check. The exact verification snapshot was clean.

CDC separately built the original release and corrected composition
from the pinned source trees and ran the 17 Project 10 examples with
real `lykn check`, `lykn lint` and `lykn run`. The factorial
invocation uses argument 12. Every stdout file matches byte for byte
across these compiler snapshots. The current Book baseline
`ee850eab204d43ffe431f9813ba1913495b3e214` passes 429 doctests on
both compiler inputs, with 19 existing skipped snippets. CDC checked
that generated tests import the compiler packages in the exact
source snapshot beside the selected executable.

## Final example and guidance disposition

The delivered pin is `fe14d206619a58aa95d6a9949b249f931be1ae5d`.
The scope includes 13 Project 10 rewrites among 17 reviewed lessons,
four browser lesson files, a main-lesson rationale, and the README,
core idioms and Lykn skill. [Audit dispositions](artifacts/source-guidance-audit.md)
record the chosen scope for each lesson and the tracked historical
formatter pins. All ten task commits since `fede5999` are linear
and parse both co-authors with Git.

CDC built the exact release and editorial compilers and ran the
17 normal check, lint and run paths. Factorial used argument 12;
Fetch used the actual authored data URLs; message examples used
their actual native ports. All 17 stdout streams matched byte for
byte. The reviewer independently reproduced goal planning, Fetch,
factorial, ring and fish. The restored threading file and final
prose-only edits preserve every tested Project 10 source file.
The comment-only main and quote files produce byte-identical
compiled JavaScript. The 25 Lykn surface lessons pass directory
syntax and lint coverage.

CDC built the actual browser bundles with `lykn build --browser`
and tested the release and edited versions in the in-app browser.
The numbered inline output and four macro list items matched.
The external example populated the load-time text and the quote
page displayed an authored tagline. The four exercised file hashes
match the final source. The temporary loopback servers were closed.

The legacy `threading.lykn` failed before the edited region on
both `fede5999` and the initial editorial snapshot with the same
`ReferenceError: str is not defined`. The final source restores
that file to the release bytes. The existing
[threading discovery](../../../backlog/discoveries.md) records the
failure.

Both the implementer and reviewer passed the canonical gate before
the last prose clarifications and reproduced the lesson behavior.
The reviewer accepted the final two-file prose delta, preserving
all runnable fences. The core guide doctest passed 49/49.
CDC ran canonical `make check` in a clean detached snapshot of
the exact final commit. It exited 0 with 1,278 native language unit
tests plus the remaining Rust workspace targets, 1,675 corpus tests
across 76 steps, and 484 documentation tests. Build, Clippy, format,
syntax and lint passed. The final snapshot was clean.
