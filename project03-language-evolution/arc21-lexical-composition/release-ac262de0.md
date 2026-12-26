# Stable callback forwarding on release/0.6.x

[Slice review](slice01-stable-callback-forwarding/closing-report.md) · [Release evidence](artifacts/release-ac262de0.tar.gz)

On 2026-12-26 the lead fetched GitHub and confirmed that the clean
`lang/.worktrees/0.6.x` release branch and remote agreed at
`692c6bdd68af301194035b292abb9db9dd527d0e`. The one child on
`codex/p21-a02-composition` had the reviewed three-file diff.
The local branch advanced with `git merge --ff-only`. The binary diff
SHA-256 before and after was
`867a86ebf330e8077fa31db27a94c4551399f5274262d898ff8c64ef35118fec`.

## Validation on the release branch

- `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 make check` passed.
  Citations covered 66 documents and 601 historical entries. The 70 Rust
  suites passed 2,478 tests without ignores or filters. The language suite
  passed 2,000 tests with 121 steps. Documentation passed 502.
- With the same Cargo settings, `make test-publishing` passed 836 tests
  across 54 suites with 91 filtered by the targeted invocation.
  The 37 tests in `test/forms/parametric-callables.test.js` also passed
  separately with `deno test --config project.json -A`.
- Deno 2.7.7 `make bundle-size-check` measured 116,928 gzip bytes against
  a 122,880-byte ceiling. The rebuilt CLI SHA-256 starts `dee54ec7`.
  Authored, embedded, built and isolated-export expanders all matched
  `45038d8a3aa16e7f7ea4692891bfe8f8227155cc75b089db931376f653080b5c`.
- Replayed the 36 groups in an isolated `git archive` export using that
  CLI and the original observers per the slice review. All 2,112
  observations were compared with the prior release. Strict comparison
  exited 1 for native near-incoming and incoming, and stripped inline-false.
  The existing D-2612-UORD comparison permits only specific complete
  warning swaps. It exited 0 with the same report as the accepted task.
  Both comparisons are retained.

## Delivery

A fresh pre-push fetch still showed the original base. The non-forced
push updated only `refs/heads/release/0.6.x`. The remote readback was
`ac262de08cb94b4ef7b2e6f73af3fcf9d012e21a`.
[GitHub CI](https://github.com/lykn-lang/lykn/actions/runs/52018843453)
completed successfully on that exact branch and revision. All six jobs
passed. A subsequent fetch matched the local release. The evidence
archive SHA-256 is
`68d8ddce20992428c6894661545909f10018be4202d646d239f6c8b4f372115b`.
It includes the patch, gate logs, comparison sources, comparisons and
CI receipts. The [original packet](slice01-stable-callback-forwarding/artifacts/forwarding.tar.gz)
and prior release inputs remain the source of the observers and fixtures.
The release contains no new composition operators or constructor grammar.
