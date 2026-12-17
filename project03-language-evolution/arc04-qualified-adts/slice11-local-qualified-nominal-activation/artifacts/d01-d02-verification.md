# Slice 11 compiler preparation and Chapter 38 checkpoint

Date: 2026-12-17. Scope plan commit `748d3e6b`. Refined census commit
`0d65e29b`, with [independent entry review](refined-gate-review.md).
Luna 6 High prepared the compiler and Book legs. The source and Book
worktrees are dedicated local task branches. The full requested
construction, matching and guards remain open in the slice ledger.
No Python was authored or executed.

## Delivery 01

Compiler candidate `c8a04caa935fd204d65bfac46937c9c304b0217c`, tree
`8286f1a4ae220d186781292d6f7ca4839f060ed3`. It is on
`codex/s11-local-qualified-adt` in the assigned managed `0.6.x`
worktree, based on release `124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb`.

The native test-only lookup resolves an exact raw case of an authenticated
owner against that owner's declarations. It exercises the actual lexical
alias facts and rejects a same-shaped handle from a different unit. The
public private context exposes a sealed lookup. Its test uses actual
prepared Source and verifies distinct same-named cases, absent and zero
cases, exact hyphenated spellings, and forged or foreign handles. Existing
annotations and plain structural matching retain their current rules.
Canonical and embedded context modules match byte for byte. This commit
introduces no new user-visible diagnostics. A qualified use still has
its previous runtime behavior.

Root ran real `make check` on the exact tested content, exit 0. It ran
2,191 Rust tests across 60 result groups, 1,766 JS/Lykn tests with 98
steps, and 487 documentation tests. The cited-path gate passed for 64
documents. The real copied-CLI cold embedded run passed, including
104 materialized strict-public cases and six steps. The existing native
inline-export/companion-declaration test passed. Focused public context
and runway suites passed 26 and 12 tests respectively. `git diff --check`
passed before commit. The unrequested `deno fmt --check` reported
pre-existing whole-file style divergence. The contributor left the
unrelated lines intact.

The first full run surfaced an expected 103→104 denominator mismatch
after the new test. The materialized group already passed 104/104.
The committed test preserves the exact denominator and its summands.
Two intermediate reruns hit the compiler freshness check, first for
the optimized binary and then for the debug binary. Cargo retained the
old binary timestamps after a test-only Rust edit. Root rebuilt both
real compiler artifacts and reran the full gate with the freshness
checker still active. Final log SHA256
`ed0c8af19fabd6e60021f29d672417f49bd243e1560566df0a38d50b3c2514e2`.

Root replayed [the frozen occurrence witness](witnesses/qualified-occurrence-replay.lykn).
All five baseline outputs matched byte for byte:

| Artifact | SHA256 |
| --- | --- |
| Native checked JavaScript | `e9cf50fcc41a62db773eeebc3e3b0e66a892ba99f51c29a56c1e164b3fb93616` |
| Native declarations | `d44a50c5c59f15ae6cc866e9349a8f89e6adac979b928dc4331f19a5c3ce2d94` |
| Native checked kernel JSON | `df1f1d6b06310611313ac6e2fbca0b94e849d34e0e442fd04e4bb3436206501c` |
| Native stripped kernel JSON | `37bf4847a1c08ec93f87ed6653cd5f9c6ea1e81e53949943cae06476c99f127f` |
| Public Source JavaScript | `5d1285879a981060741a9673c23c2a66120984fedecd2d01cd8e70cb838c1de3` |

The real baseline flat export producer's JavaScript and declarations were
also byte-identical. Its separately compiled consumer executed on Deno
2.9.6 and printed `7` followed by `9 Rejected`. Existing warnings about
unused witness bindings and intentional shadowing remain. This covers
the named private increment; the final DD-37 browser budget and S12
public ABI composition are still part of the full delivery.

## Delivery 02

Book candidate `ebc33b7a3d50f8ce248233139a0bf8668303b866`, tree
`ffddddf6b5b3800c71b1709b61c856c0ae2d5691`, on the dedicated
`codex/s11-local-qualified-book` branch. Book baseline
`a83053c500fed491f9fe17c513179dd235c55ac9`.

Chapter 38 §§3 and 5 replace ownerless `Ok` and `Err` with explicit
structural success and failure records. Both app consumers keep an
unexpected-shape branch. The import names the emitted `api.js`, in
accordance with exact release Guide 01 ID-20 for direct compilation.
The new executable exercise demonstrates success, failure, and
malformed input. The separately replayed
[two-module boundary](book-boundary-disposition.md) supplies the
cross-module runtime evidence under native, public and browser
compiler routes. The HTTP and DOM snippets still need the complete
tutorial, service, and browser state to run as a real application.

Root's final two-file `lykn test --docs … --fence lisp` run passed
4/4 with zero skips, and the generated output test shows that expected
stdout was asserted. The Book tool `make test-build` passed formatter,
clippy and 15 real protocol tests. Local configured mdBook 0.5.4 HTML
and EPUB builds passed on the final edition, including an EPUB archive
integrity check. The existing Mermaid plugin 0.5.0 version warning
remains. No Book deployment was requested.

The split between D02 and the eventual nominal Book lesson follows
the [boundary disposition](book-boundary-disposition.md). The nominal
lesson and all migration-dependent pages will be verified at the
exact paired compiler candidate.
