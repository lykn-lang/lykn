# Rebuilt libraries and teaching

The [compiler](../slice01-construction-and-imports/closing-report.md)
and Book pins were reviewed together. Full receipts are in the
[rebuild packet](artifacts/rebuild.tar.gz). Read the
[verification](cdc-verification.md) alongside the CC reports.

## IR-01 · Current sources

The active workspaces comprise lang, browser, testing, htmx, consl,
fs and named-options. Source packages required no compatibility
patch. The standard `make check` refresh built the five main members.
After publishing tests, `bin/lykn dist` staged all five. The offline
Lykn consumer in lead/dist-smoke.lykn loaded all five actual module
entries and verified frozen case output from both compiler exports.
The compiler warned about three bindings it actually used in nested
calls. The emitted program and output are retained. No publication,
other branch rebuild or dependency cache relabelling took place.

The normal companion producer built and staged both filesystem
packages. Final run `9a072254-a62b-41a8-bd3e-3ee5b9a28a0e` used
`438fdc2a`. Its fs/macros.js (18,034 bytes) and named-options/mod.js
(12,979 bytes) matched the first default build at `c82568ca`.
See library-final/evidence.md for the exact commands and hashes and
target/fs/runs for both receipts. Initial sandbox permission failure
and the first comparison against the displaced staging path are
retained. The final comparison used the retained product bytes.

The real fs example printed `Hello from Lykn.` Sync and async reads,
bytes, writes, exclusive create and preservation on failure passed.
Invalid mode failed compilation before a file effect. The private
Role case was frozen while the choice array and node identities were
preserved. No hand-replaced bundle was involved.

## IR-02 · Public surface and lessons

The breaking change is observable on an ordinary case, in readonly
declarations and in versioned generated names. Imports through the owner
continue to refer to the same singleton. A nested object can still change.
See guides 05 and 15, the runnable imported-receipts examples and
Book chapters 10, 14 and 16. An early Book trial wrapped an arbitrary
object without the required generic evidence. The revised nested ADT
example uses two independently frozen cases. The shared plain object
example remains in chapter 14.

The lead/lessons.lykn extraction checks eight supplied files byte for
byte and reconstructs thirteen lesson inputs. The strict TypeScript
consumer and three module chains ran, including the forwarded helper.
lead/readings.lykn replays the guide, nested and shared examples and
the explicit package consumer. The guide printed `19 23`. The nested
case retained 0 while its replacement held 17. Checked and stripped
shared-object outputs matched the Book. The explicit package consumer
printed `3 4 false`. See lessonFinal.log and readings01.log.

## IR-03 · Integrated checks

Read lead/check-05.log, publishing-05.log and dist-05.log. Rust
unit groups passed 123, 300 and 1,483, alongside integrations.
Combined suite passed 1,963 with 121 steps and documentation passed
501. Cited paths passed for 66 documents. DD-37 passed with 61 bytes
remaining. Book `make test-build` passed 15, `mdbook build` rendered
HTML and EPUB, `unzip -tq` passed, and all 543 runnable lisp fences
passed against the same compiler. rendered-final.log checks the
three updated lessons in both formats. No release or hosted checks
are claimed for these private pins.
