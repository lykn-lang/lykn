# Iteration07 CDC composed generation record

2026-12-16. CDC `/root/htmx_v4_cdc` assembled inputs and ran generation in
`/private/tmp/lykn-p09-v4-s02-final-workspace.iteration07.20261216` only.
No product source, generated-file editing, fake host/CLI or Python was used.
The separate CRC's wrong-cwd incident is retained in its own independent record;
no output from that foreign checkout supplies this candidate's evidence.

## Input and output identity

The source workspace copies exact `fixture/`, `lib/`, `project.json` inputs from
the frozen B/D07 candidate, then replaces only C's server, observer, two entries
and adds C's reader and real protocol client from its frozen candidate. No
`target/` or cache was copied. The 32 inputs are 28 Lykn files and four config/
lock inputs. All shared library/reader/config inputs remain unchanged.

Source input manifest SHA-256:
6ec78cab933a49299114d461d51d22eb207b561d2842061013fa23546e59bf47.
Full 128-file manifest SHA-256:
fa9c36adade61e8b12bd3dd04a818b7735d20cb06b026ce1a056d929b210a0f5.
Complete file inventory SHA-256:
d55c70f2d85d3381cb517dfc0cf3c3d41e90583b004c0d3c9589668adf585930.
The 128 denominator is 32 inputs +33 build files (JS/declarations) +63 dist.
Native shasum verification reported 128 OK entries, exit0. A relative output
redirection was first mistakenly resolved under source-workspace/records and
failed before shasum ran; no file was created. The corrected command used
absolute manifest/output paths, captured in manifest-check.stdout.

## Actual commands and observed results

Every successful command below used cwd
`/private/tmp/lykn-p09-v4-s02-final-workspace.iteration07.20261216/source-workspace`.
Compiler: `/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`,
SHA0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc.
For each, DENO_DIR was the absolute external sibling `records/deno-cache`,
DENO_NO_UPDATE_CHECK=1, and PATH prefixed the pinned Deno directory
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z`. stdout and stderr were separately
redirected to this external records directory. Exit values here were observed
from the native execution API; separate *.exit files were not manufactured.

- `lykn fmt --check fixture/*.lykn lib/htmx/*.lykn`: exit0, 28 selected sources;
  captures fmt.stdout/fmt.stderr.
- `lykn check fixture/*.lykn lib/htmx/*.lykn`: exit0, same28;
  captures check.stdout/check.stderr.
- `lykn lint .`: exit0, actual summary28files/no findings;
  captures lint.stdout/lint.stderr.
- `lykn build`: native session37315 completed0; build.stdout/build.stderr.
- `lykn dist`: native session21558 completed0; dist.stdout/dist.stderr.

An initial `fmt --check .` and `check .` incorrectly used a directory where
these commands require file arguments; both returned1 with `Is a directory`.
Those attempts remain in *-directory-selection stdout/stderr. Real CLI help
confirmed variadic FILES and the explicit-glob reruns above passed. Source was
not changed to fix a command-selection mistake.

The existing real esbuild0.25.5 executable was copied with executable mode into
the owned cache; fresh native SHA was
58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a.
No installation or global cache modification occurred. The generated code is
unchanged after this freeze; caches and command records remain external.

## Applicability and delta

Complete native directory comparisons in bd-to-final-build.diff show only the
four changed C JS modules and two added C JS modules against B/D07. The C-to-
final comparison shows only the B/D changes/new stimulus and declaration.
Thus all actually served family code is byte-applicable in the composed build;
A/HF02 and other unchanged source are not credited as fresh native executions.
The marker library source/build compares identically to the independently
accepted earlier full package. Its staged dist differs only in .build-stamp;
code, descriptors and declarations match. Existing graph/runtime/consumer/
retained-body/narrow-type evidence remains attached to its original native run.
The same-origin service is per isolated specimen, not an executed combined router.

Compared with the prior final-workspace fixture, native Git numstat/shortstat
records 14 changed source files: 11 modified +3 added, 912 insertions and178
deletions including formatting. This is a fixture-only delta, not product LOC.
Those diff commands return1 because differences are expected. Complete file
inventories and original counts remain separate from any runtime pass counts.
