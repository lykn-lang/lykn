# Warm dist reproduction and verification

2026-12-13. The starting source was release merge
`f0504067475ba9772b7a861082e1bab8774624e3`. Use Rust 1.97.0 and Deno
2.9.6. The released CLI frozen for comparison has SHA-256
`66d14692fdaaedb0ac17f62b73a746097168a6baf35f88a6009847dfe4e00648`.

## Released behavior

CDC built a runtime package with current exported Lykn, handwritten
JavaScript, and an unreferenced `nested/removed.lykn`. After removing the
unreferenced source, real `lykn build` and `lykn dist` succeeded. Build
retained `removed.js` and `removed.d.ts`, and dist staged both. In a
separate fixture, CDC built `nested/reused.lykn`, replaced it with an
authored `nested/reused.js`, and set the authored mtime to January 2000.
Direct dist shipped the previous generated `oldValue` body. The
independent reviewer reproduced both failures from an exact base archive.

## Candidate behavior

Source `02070b35bc0585b864402203924635104a281df0`, tree
`924aec64662aa47364ea005844109efdc795430f`. The new Rust integration suite
invokes real `lykn build` and `lykn dist` across runtime, tooling, macro,
and the reused-path cases.

CDC built new runtime and macro fixtures using the released binary that
carried the bug. After removing the unreferenced sources, the candidate
staged directly from those warm directories. The candidate omitted the
removed JS and declaration in both packages. The macro sibling retained
its source and compiled output. The current authored JS exactly matched
the staged reused path and original build-cache files did not require
manual cleanup.

CDC copied the staged runtime package into a sibling consumer, compiled
its Lykn entry, and ran `deno check --no-remote --config deno.json
target/entry.js` and `deno run --no-remote --config deno.json
target/entry.js`. Resolving the configured root and two subpath exports
printed exactly `live handwritten authored now`. The fixture is
`/private/tmp/lykn-dist-acceptance.KjVkSZeF`, with the candidate release
gate binary frozen at SHA-256
`ed0b30548bf8f95368eba9e84766d0f04894886d1db1750c0d7f8fcc18c85703`.

The exact clean candidate passed `make check` in
`/private/tmp/lykn11-gate`, including 482 documentation examples. The
transcript is `/private/tmp/lykn-live-dist-final-make-check.log`,
SHA-256 `70e55f81b892b5488a2b1ac86061677a26544bdd6ee08731e2fddc4f011947b1`.

## Final guide revision

The final local head is `bd47c3e9e46823e4e49c9e8ca3050356a859028f`,
tree `f89b1cd1a28cd5ba31fae069cc93a745fb6301a8`. The independent reviewer
checked the sole guide copy edit from `02070b35` and accepted carrying
the implementation receipts forward. CDC reran full `make check` at
the exact clean final head. All phases passed, including 482
documentation examples. Transcript
`/private/tmp/lykn-live-dist-bd47-make-check.log`, SHA-256
`083478882ea1bd51783c09b47976b941b81048b46f6c3db490cd4a305b136146`.

## Linear release rebase, 2026-12-13

GitHub rewrote `release/0.6.x` to linear history. The old #11 merge
`f0504067` and its linear replacement `fef3d9bd` have identical trees.
The local release checkout was rebased to the verified GitHub tip
`345cdfcd30edd6e26a16e7713780d64ab6df9433`, which carries the
linear integration rule in `AGENTS.md`.

The two maintenance patches rebased unchanged by `git range-diff`.
The local branch `codex/lykn-live-dist-outputs` contains exactly
`b2dc5638` and `9e67f980` above that release tip. The final head is
`9e67f9800a15e6747977ea5ba83a0ae389d8a4cf`, tree
`02dbbc8b81df1291dbe0128b75015da072754c43`. Git verified the release
tip is an ancestor and the branch-only range contains zero merges.

The exact rebased head passed `make check`, including 482 documentation
examples. Transcript `/private/tmp/lykn-live-dist-rebased-make-check.log`,
SHA-256 `0912f533da0e28a96461d2b683d85809dfb086907f2d7e5fd5cc1f29d151f6c2`.
A final GitHub ref read still returned `345cdfcd`. The old branch tips
are recoverable at `backup/lykn-release-0.6.x-before-linear-sync` and
`backup/lykn-live-dist-outputs-before-linear-rebase`.

## Release integration and CI, 2026-12-13

The local `release/0.6.x` branch fast-forwarded from `345cdfcd` to
`9e67f9800a15e6747977ea5ba83a0ae389d8a4cf`. The integrated range is two
linear commits. The full `make check` passed again on the exact integrated
head, including 482 documentation examples. Transcript
`/private/tmp/lykn-live-dist-integrated-make-check.log`, SHA-256
`991d4b18f3dd486dc232b9fdf2c8af565cbab8525eb36a2fb7fb62585579e89a`.

GitHub read back the exact head after the push. [CI run 49196210506](https://github.com/lykn-lang/lykn/actions/runs/49196210506)
completed successfully on that commit. All six jobs passed, including
lint, documentation, bundle size, publishing, Rust integration, and the
combined Rust, JavaScript, and Lykn suite.
