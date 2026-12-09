# Successful exact-candidate Ubuntu witness — 2026-12-09

[Run48240604239](https://github.com/lykn-lang/lykn/actions/runs/48240604239),
job148086429358, completed success2026-12-09T06:05:04Z (2m26s).
Head322bc701c7f4cb17f88e8295b34f75f1d06a911a is the reviewed workflow-only
validation; product remains dacb3a7968c367995a6ed15f0cfff75694019cb8.
Original native gh metadata and complete original job log were captured once;
no transcript reconstruction or duplicate gate for export.

| File | Bytes | SHA256 |
| --- | ---: | --- |
| job.raw | 1094913 | 13dad77a09699ff428774351da91652c6678fb20f9eec5f8713f30e8c4eec887 |
| run.json | 3012 | 9c0193dfa33aa5a48455cd9748b04836152b38ab5e089615c7f8b50763e3f98e |

Actual Ubuntu26.04.1 LTS imageubuntu-26.04/20261129.15.1;
Rust1.97.0/Deno2.9.6 x86_64-unknown-linux-gnu. The single job has contents:read,
precise frozen @std/assert graph preparation, NO_COLOR=1 only for canonical
make check, exact product equality and final tracked-file diff. All those
steps succeeded. Product equality excludes only the reviewed workflow file;
no product/test/lock change or gate bypass.

Actual canonical gate exits0 and reports all checks passed:

| Selected population | Passed | Failed / ignored / filtered |
| --- | ---: | --- |
| CLI library | 99 | 0 / 0 / 0 |
| CLI binary | 207 | 0 / 0 / 0 |
| macro_dependencies, including M6 | 14 | 0 / 0 / 0 |
| plugins_executable | 4 | 0 / 0 / 0 |
| plugins_lifecycle | 5 | 0 / 0 / 0 |
| plugins_project | 8 | 0 / 0 / 0 |
| run_permissions | 16 | 0 / 0 / 0 |
| scaffold_runway | 1 | 0 / 0 / 0 |
| language library | 1217 | 0 / 0 / 0 |
| JS/Lykn suite | 1578 with67 steps | 0 failed |
| generated documentation suite | 482 | 0 failed |

Remaining native workspace binaries/doc tests also pass; complete individual
counts remain in job.raw, without duplicating their entire unrelated census
here. Cited paths64documents/601historical citations pass. Build, dependency,
Clippy/format, syntax and source lint (191files/no findings) pass.

Lifecycle explicitly runs both-adapter live I/O/23, process-group SIGINT
cleanup/status, child-only SIGTERM/error1, mixed catalogue/core controls and
copied example author/consumer workflow. Linux is this automated Unix/group
population; actual foreground PTY Ctrl-C was independently witnessed in a
persistent interactive shell on macOS. No hosted PTY or Windows claim.

Retained qualifications: cargo-binstall emits WARN for downloaded
cargo-outdatedv0.20.0. The unchanged docs generator reports22test files,
482selected blocks and15skipped blocks; no selected docs/runtime test is
silently skipped. It also reports nine source documents with no Lykn blocks.
The Deno setup poststep says caching is disabled/skipped, not a test skip.
No compiler warning diagnostic appears. Original raw whitespace/ANSI remain.

Separate external population limit: job.raw4321 prints `(skipped — mycelium
not present at expected path)` for DD-53's mycelium render regression. The
unchanged `test/forms/dd-53.test.js`234–245 guards a developer absolute path,
returns before compiling that absent external file, and Deno counts its wrapper
as passed. Native diff release82→dacb for this file is empty. Thus1578 is the
actual suite-reported count, not evidence that the external mycelium body ran.
No Mycelium/Linux claim, test modification or new skip was introduced by Arc01.

This is attempt1/3 under the new bounded authority; two further allowed
attempts are unused and will not be run. Earlier runs48233617883/48236424655
remain failed historical evidence, not overwritten. D-2612-M6CI leaves
ordinary main/release CI prerequisites open in maintenance; task validation
success is not their repair. See [S03 final verification](../../../cdc-verification.md)
for independent macOS/PTY evidence, guide-intake qualification and final rows.
