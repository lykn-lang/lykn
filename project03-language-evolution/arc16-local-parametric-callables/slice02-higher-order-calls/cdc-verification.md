# C2 verification · December 22, 2026

**Private acceptance** of [C2-01 through C2-06](ledger.md) on
`5ddf0e40` and Book `b89c3c2`. Two Luna 6 High CC contributors
worked separately on native and Public. Sol 6.1 High reviewed
independently. [History](artifacts/verification-history.md) preserves
earlier failures, the coordinator's observations and reviewer corrections.

## Reproducible checks

- [Coordinator replay](artifacts/teaching/replay.tar.gz), SHA-256
  `bc0c3621c69098911f5ddcd5e252bcf0c8445c27cae17200212438841e8fd466`. Extract into empty scratch.
  [Run instructions](artifacts/teaching/README.md) and Lykn sources
  sit alongside it. See `gate5` for the source pins, cumulative
  patches, product checksums, full logs, interpreted diagnostics and
  differential results. Earlier labels are historical.
- [Independent replay](artifacts/independent.tar.gz), SHA-256
  `67ca04011aa8dba41a364e7386113ced40f7ff8e1de3798bf3d45e2f9901b762`. Read `verification.md`, `checkpoints.md` and `REPLAY.md` inside.
  The reviewer extracted the classic bundle, driver and lessons into
  a separate scratch path. All nine passed again. The separate
  `archive-portability.json` receipt adds no new acceptance cases.
- The final `make check` passed including 1,445 library and 297
  CLI tests, 1,913 JS/Lykn tests with 121 steps, and 499 documentation
  tests. Normal execution used Deno 2.9.6. Fresh dist and classic
  products passed. Source, embedded, build and dist expander bytes
  agree. Deno 2.7.7 measured 110,086 gzip bytes, up 2,981 from C1.
  The existing 108 KiB cap leaves 506 bytes.
- The actual Book pair passed 15 tooling tests, HTML and EPUB generation
  and artifact checks. With the final CLI, §§10.8 and 14.4 passed all
  28 enabled blocks with four skips. Guide 06 passed 40 with no skips.
  The surface example passed format and execution checks. Browser code
  ran under Deno. No graphical layout or interactive browser claim.

## Evidence by behavior

The coordinator checked 14 lessons and variants plus 28 boundary
programs through six build and two dist routes, 336 observations.
The [comparison](artifacts/teaching/compare.lykn) required identical
compiler status and stdout, runtime results and pass/fail decisions
across the guard and diagnostic candidates. Twelve diagnostics changed on four negative programs.
Repeating the comparison on the final correction showed only the
wording change on those same 12 observations. Both comparisons
reproduced from an extracted packet. All six product hashes matched. The separate earlier-argument regression set
requires changed admissions and stays outside this comparison.

Skipped input A and fold output R identify both constraints. A missing
E calls for a typed bind. The computed callback now cites its original
result context, and the wrong error payload cites E from argument 1.
A compound-invalid handler may still yield a different first diagnostic
across compilers. Isolating the input disagreement gives both origins
in each. Native surfaces the context in a suggestion field. The final
wording identifies the earlier argument or expected result position.

Independent review passed 2,134 observations with no failures.
The 84 current programs, 97 retained programs and nine lessons each
ran on five build routes, five dist routes and once in the standalone
classic bundle. Four extra diagnostic controls on the same eleven
routes supply the remaining 44 observations. The 84 include nine
programs examining when earlier proof survives later argument effects.
All 27 separate erasure checks passed. The Book review covered eight
artifact checks including navigation and targeted integrity of four
EPUB members.

Counts overlap and are not a unique-program total. The [scope](closing-report.md)
covers local definitions and calls. Imported evidence and a library
implementation require their own work.
