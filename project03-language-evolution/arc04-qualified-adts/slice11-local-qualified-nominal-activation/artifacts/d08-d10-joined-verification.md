# Slice 11 paired source, fixture and Book migration

2026-12-17. Sol 6.1 High reviewed apart from the Luna 6 High source,
fixture and Book authors. The operator held promotion throughout.
No Python was used.

| Material | Exact accepted private commit |
| --- | --- |
| Source examples and guides | `46c47dd689b697372202e7092fd71c629b9819a9` |
| Inline Result lesson correction | `48a05c9b95b7e436f3c3b24458b6e6847ff62b46` |
| Five private fixtures, compiler branch head | `85dbb48207edc5215374f502618fc32b85e2df95` |
| Book migration | `8e01f305f3191ef1d66e6a4e74f3ecad3675ce9c` |
| Chapter 36 coverage correction | `4e4ef4c6950e0bcb8cc291553d7272e222a75ac0` |
| EPUB chapter reference correction, Book branch head | `385e35fa0058c3e9afa7c9367c7d669100ddad4f` |

The [initial census](d07-joined-preflight.md) pinned the then-live
compiler and Book. A concurrent staging delivery advanced both while
authors worked. The refreshed release `90c0a9a6bc436c348019ff4b9d32701f6a1bbe8c`
and Book `adf82b6a9302060fb37c091bf0217aec997b557a` were verified
again directly against the remote heads after composition. The same
source census read 334 tracked Lykn paths at the later pin and emitted
byte-identical results, including the zero-error populations. The
Book helper counted 383 Markdown files and 485 selected Lisp headers
at the later public pin. The two newly selected headers were in the
staging documentation delta. No new ADT uses appeared in that delta.

The exact final private commits compose in scratch onto those upstream
revisions. Compiler tree `cebdad744f836b6ffad3a39f03bc3420d859abe4`
and Book tree `1ae6100f195e4d995000bd366775f2938e95c08a` include
the respective upstream changes as well as all private patches. The
source fixture bytes in the tested compiler tree were compared to
the private commit. Neither private branch was rebased, fast-forwarded
into an integration branch, or pushed by this assignment.

## Runtime and build results

- The exact composed compiler passed canonical `make check`; 1,793
  JS/Lykn tests with 98 steps and 490 source documentation tests
  passed. The cold materialized Public gate passed 108 tests and
  six steps. The full gate log SHA-256 is
  `3ec41af7a2a0fa7a296bc4106f451982190038b6989dd11bee11a28e7b7af9ce`.
  Actual `lykn build` and `lykn dist` staged all five real workspace
  packages, including htmx JavaScript, declarations and manifests.
- Five migrated examples passed native check; four execute fully.
  Data types and showcase now complete. The old threading script
  still stops before the ADT section because `str` is undefined.
  Its exact migrated conditional/ordinary nil section passed in
  isolation. The stale, unreferenced generated showcase JS is
  accounted for in the [source evidence](d08-source-migration-verification.md).
  The inline Result functions printed `42` then `offline` in
  native checked, stripped and Public Source.
- The five private fixture changes preserve their existing semantic
  oracles. Native semantic roles passed 62 tests. The author also
  ran the focused Public/browser, embedded, tail and type suites.
  CDC and the independent reviewer repeated real native kernel
  JSON through the maintained JS writer using the existing
  Lykn-authored driver. The recursive, hygiene and getter fixtures
  preserve exact output in checked and stripped modes. The full
  checked tail outputs preserve their five controls, and the type
  DSL writer run passed 15 tests. A preliminary author-written JS
  launch helper did not follow the repository's Lykn research-helper
  rule. It is outside source and excluded from acceptance evidence.
- The exact composed Book passed 471 doctests and all 15 Book
  tooling integration tests. Configured HTML and EPUB renders
  completed. The EPUB archive integrity check passed. The final
  Book doctest log SHA-256 is
  `3bfa3a79d495d752daddb7c47fa8d4ffcf423191e5abc9b7a858297ab2fa7513`.
  The expected mdbook-mermaid version advisory remains. Edition
  acceptance is a separate Book gate.

## Selected Book behavior

Chapter 14's reconstruction fence prints its five documented lines
in native checked, stripped, Public and browser Source. The plain
JSON and enumerable copies fall through the nominal match. The
reconstructed value matches, and the malformed record is rejected.
Chapter 36's assembled teaching excerpt exercised the heading,
empty-line and fenced-code paths in native and Public Source. Its
renderer takes `:any` and leaves an explicit runtime fallback. A
new Table variant is a task for the renderer author. The compiler's
missing-case diagnostic requires its separate closed-family proof.
The omitted parser helpers are outside those finite checks.

The Chapter 37 storage excerpt used actual Deno KV `:memory:`. Native
checked, stripped, Public and browser Source saved and retrieved the
plain record with its exact fields, incremented its count, and rejected
the malformed shape. Each printed `https://example.com 41 1 true`
then `false`. The test does not claim a deployed HTTP project.

Independent rendered review reproduced existing discovery
[D-2612-BEIL](../../../../backlog/discoveries.md#d-2612-beil--book-epub-retains-unresolved-markdown-chapter-links):
the EPUB retained relative .md links despite .html archive entries.
The final Book patch uses exact chapter and section names for the
ten newly added references. The real composed HTML and EPUB contain
those references. No backend change was made.

## Remaining acceptance

The [default activation probe and disposition](d09-activation-disposition.md)
record the named flat export and namespace-valued alias export behavior,
the strict module/kernel seam and the outstanding fixture and compiler
compatibility contracts. The accepted private compiler retains qualified
use activation. With official Deno 2.7.7, the real `make bundle-size-check`
against the final composition's unchanged browser package code measured
84,362 gzip bytes. The 81,920-byte cap remains 2,442 bytes below the
candidate. No default activation or final LQ-05 acceptance follows.
S12 public ABI composition, the existing Book edition gate and promotion
all remain open.
