# D28 release and Book promotion

2026-12-17. The operator authorized promotion of the bounded D28
generator fix and the paired Book updates, followed by the Slice 10
planning close. Sol 6.1 High independently reviewed the final pair and
Luna 6 High prepared the promotion record. No Python was used.

| Published ref | Exact commit | Previous ref and tree |
| --- | --- | --- |
| Compiler `release/0.6.x` | `538b90af405aacf077c5442bc3ebb92ad1c7fb8c` | Parent `c0b5acde06d0bdd0a6bfb96aa1e382e60e7960ae`. Tree `fef9ad4e2aab1fb0ab43c7e854e36f41b3d00f64`. |
| Book `main` | `37cf4340380adfa5a78416467f90a446bdf2b6c8` | Two linear commits via `248ddff50afa1937977093a86e8f7326801d96f4` from `e7d0d4e96920dd716c784f7ba34e91473154d06b`. Tree `9c5e6289d8fdc9b647d0adb59c2396f3dea430f0`. |

Both published refs were independently read back at the exact commits.
The intervening release work changed registry add behavior. The
intervening Book work changed the CLI and project structure lessons.
Both rebases were clean. `git range-diff` reported one patch-equivalent
compiler commit and two patch-equivalent Book commits. The three lesson
pages are byte-identical to the accepted D31 Book candidate.

The [original D28 receipt](two-selections-one-iterator-delivery.md) at
`7c939a36` and `7f130e1`, the
[separately reviewed D28 rebase](two-selections-one-iterator-rebase.md)
at `96ab9222` and `422d91ea`, and the
[D31 composition](d27-d28-composition.md) at `04e89752` and
`1161cce6` retain their distinct pins. The promotion replays D31.
Published D27 and D29 remain in the promoted compiler's ancestry.

## Local verification on the published pins

- `make check` exited 0 with 2,190 Rust tests across 60 result groups,
  1,787 JavaScript/Lykn tests with 98 steps, and 486 compiler documentation
  blocks. The six materialized compiler populations and twenty file
  byte comparisons passed. The browser bundle used 78,691 of 81,920
  gzip bytes in the local DD-37 check.
- The focused cold `generator_formal_boundaries_survive_native_and_kernel_writer`
  test passed with fresh Deno and XDG caches. The 18 D27/D28/D29 fixture
  evaluations reproduced the prior output byte-for-byte. The three
  copied-CLI embedded evaluations again matched native checked output,
  and the extracted helper and classifier matched canonical bytes.
- Sol independently reran two Rust generator and transport tests and
  the three documented Deno suites covering nested clauses, ordinary
  formals and generator formals. All 12 Deno tests and 18 steps passed.
  Canonical and materialized compiler files matched.
- The exact compiler passed 22 executable Book fences across five
  sections with zero skips. The four Book examples reproduced their
  prior output through native checked, native stripped and public
  Source, for 12 executions. Book `make test-build` passed 15 protocol
  tests. Configured HTML and EPUB renders contained each updated
  lesson. `unzip -tq` validated the EPUB.

The optimized compiler SHA-256 was
`4033aad6ff81fb2a2f5e0cf7c8fc7302c928db2ec56186bb401ffa7c9e7f61a4`.
The local gates retained the existing unused-binding diagnostics
from representative fixtures, the Astring bundle export-condition
warning and the Mermaid preprocessor version warning.

## Hosted verification

- Compiler [CI run 50007258961](https://github.com/lykn-lang/lykn/actions/runs/50007258961)
  passed at `538b90af`. All six jobs completed successfully: lint, DD-37
  bundle size, publishing pipeline, documentation, Layer 2 Rust
  integration, and Rust, JavaScript and Lykn tests. Sol independently
  checked each exact run and job result.
- Book [build and deploy run 50007276551](https://github.com/cnbbooks/lykn/actions/runs/50007276551)
  passed both jobs at `37cf4340`. GitHub Pages deployment
  `8625852183` reported success for that same commit at
  2026-12-17 08:11:25 UTC. The three updated lesson pages returned HTTP
  200 and contained their exact new headings.
  [§10.2](https://cnbbooks.github.io/lykn/part2/chapter10/2-type.html#a-complete-field-check),
  [§14.3](https://cnbbooks.github.io/lykn/part3/chapter14/3-library-patterns.html#a-checked-nested-selection),
  [§21.3](https://cnbbooks.github.io/lykn/part4/chapter21/3-genfunc.html#two-selections-from-one-iterable).
- Sol independently decoded one fenced Lykn example from each live
  page, compared each with the accepted Book source, and executed them
  in native checked, native stripped, public Source and browser modes.
  All 12 runs matched the expected output with empty runtime stderr.
- The rolling EPUB downloaded from the release passed ZIP integrity
  and contained all three sections. Its SHA-256
  `255225fce0d6187315e675fc09738535697fc65af0d8c664aed490b83f6bb784`
  matched the hosted asset digest. [Latest EPUB](https://github.com/cnbbooks/lykn/releases/tag/latest).

## Planning close

The [Slice 10 close](../closing-report.md) was replayed from local
`3bf7e589` onto published planning `059c22f0`, retaining its
independent D28 rebase record and the earlier
[D27/D29 promotion](release-selected-typed-iterator-discard-promotion.md).
The promotion publishes the slice and its Arc04 roll-up. The remainder
of TB-02 stays deferred under Arc04. The S11–S13 and Arc06
responsibilities retain their original verification requirements.
