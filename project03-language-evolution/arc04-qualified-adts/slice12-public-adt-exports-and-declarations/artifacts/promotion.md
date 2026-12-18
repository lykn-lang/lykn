# Slice 12 release and Book promotion

2026-12-17. The operator approved promoting Slice 12, verifying compiler
CI and the Book deployment, then publishing the close to planning.
Sol 6.1 High coordinated and independently reviewed the frozen pair.
Luna 6 High verified the Book and prepared the close. No Python was used.

| Published ref | Exact commit | Base and tree |
| --- | --- | --- |
| Compiler `release/0.6.x` | `89b1ad72f16d4d7a0e18a15e3bc55c9924ff862b` | Base `be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc`, tree `a3d0c8f45561d7ab4b2d76d3f5afafad14ee92d7` |
| Book `main` | `56ccd982b6496b936205dbc4351da780d147253c` | Base `16d03850af5f0862a0964df68a310f3d06dfa481`, tree `046f6810e377b81a7cf3c4a440a196c639351a9a` |

Both pushes fast-forwarded the verified GitHub bases. Remote readback
and the local release and Book heads matched the exact hashes. The
compiler range-diff matched all 16 prior patches, including ten
Slice 11 prerequisites and six Slice 12 and size-policy patches.
The Book range-diff matched all four patches for Module Design and
CLI staging. The rebase incorporated upstream generator typed-discard
checks and await precedence, and the two Book chapters preserved
upstream material.

## Local compiler and Book verification

- `make check` passed on the release candidate, including build, lint,
  Rust workspace tests, cold embedded M6, 1,803 JavaScript/Lykn tests
  with 104 steps, and 491 documentation tests. Canonical and embedded
  classifier, expander core, surface helpers and type context matched.
- Independent replay used the exact release binary (SHA-256
  `925f55c90433ab7967df8be4c8521ee173029868a98ac41b52cfde4646b1d1e9`).
  Native checked and stripped, Public Source, and the actual
  JavaScript writer of native kernel JSON reproduced the owner
  token and singleton identity and wrong-owner fallback. The
  upstream generator overlap replay reproduced 18 observations,
  including iterator close before a failed typed-discard check and
  no generator-body side effect on the failure path.
- `make bundle-size-check` with pinned Deno 2.7.7 on macOS arm64
  measured 647,353 raw, 299,915 minified, and **85,904 gzip bytes**.
  The historical DD-37 control was 27,906 gzip bytes. The 90 KiB cap
  (92,160 bytes) leaves 6,256 bytes of local headroom.
- `make test-publishing`, the real workspace `lykn dist`, and the
  `@lykn/htmx` staged ESM import passed. The htmx runtime and browser
  declarations matched the build bytes and were listed in the generated
  package manifest. The actual consumer printed `0.0.0-dev function`.
- The exact compiler passed the 12 changed-page Book fences with zero
  skips. The direct and installed package examples passed TypeScript
  checks and printed `Accepted Rejected` and `Accepted Recorded`.
  The installed example used compiler-generated root and subpath
  declarations staged by the real `lykn build` and `lykn dist`.
  Book `make test-build` passed 15 protocol tests. Configured HTML
  and EPUB rendered, and the EPUB passed ZIP validation. The existing
  Astring export-condition and Mermaid version warnings were present.

See the [original implementation receipt](s12-verification.md) for
the broader earlier consumer matrix and the
[retained dependency audit](browser-retained-dependency-audit.md)
for the prior byte comparison and proposed experiment.

## Hosted Book verification

The [Book workflow](https://github.com/cnbbooks/lykn/actions/runs/50229881341)
passed its build and deploy jobs at exact commit `56ccd982`.
GitHub Pages deployment `8654388298` reported success at
2026-12-18 05:10:06 UTC. HTTP 200 responses included the new owner
export heading and `Outcome` producer in Module Design, and the
`Audit` subpath producer and declaration pairing in CLI.
[Module Design](https://cnbbooks.github.io/lykn/part3/chapter16/6-module-design.html#export-an-adt-by-its-owner),
[CLI staging](https://cnbbooks.github.io/lykn/part6/chapter30/4-lykn-cli.html#lykn-dist--lykn-publish).

The rolling EPUB archive passed ZIP validation and contained both new
examples. Its SHA-256 matched the published asset digest
`8db22b99f821bb1e66468e53ea7832ab9b6d60a0f7e9aafa2eba20f58f20d56a`.
[Rolling EPUB](https://github.com/cnbbooks/lykn/releases/tag/latest).

## Hosted compiler verification

All six jobs in [compiler CI](https://github.com/lykn-lang/lykn/actions/runs/50229853750)
passed at exact commit `89b1ad72`. The jobs cover Layer 2 Rust integration, Rust and
JavaScript/Lykn tests, documentation, publishing, DD-37 bundle size,
and lint. Sol independently checked each exact job and the Book
workflow, deployment record and live lessons.

Pinned Linux CI measured **85,899 gzip bytes**, 6,261 bytes below
the approved cap. The minified output was 299,915 bytes on Linux and
macOS. The DD-37 baseline was 27,906 gzip bytes on both runs.
[Linux bundle-size job](https://github.com/lykn-lang/lykn/actions/runs/50229853750/job/154917046828).

## Planning scope

This close records the explicit Slice 12 producer and paired Book
delivery. Its promotion includes the necessary, previously verified
Slice 11 compiler patches for use-triggered private activation. The
full Slice 11 Book migration and default activation decision remain
with Slice 11. The planning publication includes the Slice 12 history,
the Arc04 roll-up, and the historical prerequisite records linked by
the slice.
