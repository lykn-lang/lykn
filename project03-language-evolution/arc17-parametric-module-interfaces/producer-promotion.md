# Release review for 86eccc36

Verify the [S03 record](slice03-producer-verification/integration.md)
on the actual release worktree. Luna 6 High CC checks focused compiler
and boundary cases. Sol 6.1 High CDC independently checks the release
source, product identity, prior evidence and selected real consumers
in isolated scratch. Report failures, negative controls and counts.
The coordinator owns full validation, Git and exact hosted status.
No S04 implementation before green CI.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.

## Release worktree · December 23, 2026

The previous GitHub tip was 9829360d. The local branch advanced three
linear commits to `86eccc3633abb76abc2061177de87835f9fb7fba`.
The 21 source digests match the reviewed candidate and cover the exact
diff. A separate native target passed all 13 producer tests. Independent
review reproduced the 54 Public closure observations, real ESM tests,
positive strict TS and seven intended errors on the unmasked negatives.
That replay used fresh Public and retained native products. The focused
native tests built separately. See the enclosed CDC report for scope.

The coordinator ran the repository gate on the release checkout. Rust
unit totals were 122 umbrella, 297 CLI and 1,476 language. JS and Lykn
passed 1,942 tests with 121 steps. Documentation passed 499 examples.
The ordinary browser bundle was 114,406 gzip bytes with Deno 2.7.7.
The ceiling remains 114,688 bytes. The existing astring package
condition warning is present. Publishing tests, committed citations,
six Chapter 16 examples and all 18 product comparisons passed. Fresh
build and dist have identical forwarding JS, ordinary use, physical
companions and normalized-name results.

The second fetch still showed 9829360d. An ordinary push of the one
release ref succeeded and ls-remote returned the exact candidate.
[CI 51278712105](https://github.com/lykn-lang/lykn/actions/runs/51278712105)
passed all six jobs on that SHA before S04 opened. No tag or registry
publication. Book main remains 4f85bf6.

[Receipts](artifacts/producer-promotion.tar.gz) SHA-256
`bcd5c5019a92841c6abb60da9d97af46d380606d1219fe47dd14be83b0ee819f`.
Extract separately. Run shasum -a 256 -c on source.sha256 from the
release worktree. Reproduce products with make check, make test-publishing,
bin/lykn dist and bin/lykn build --browser using Deno 2.7.7 for the
classic build. Compare products.sha256 there. See lead/routing for
the build and dist imports and cdc/release-review.md for controls.
