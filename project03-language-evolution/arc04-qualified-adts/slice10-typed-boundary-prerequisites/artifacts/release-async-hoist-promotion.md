# Async body hoist release promotion

On 2026-12-14 the operator authorized a fast-forward of
`release/0.6.x` to `14ead3cda3248eda28a55c5006c225785b9f99c3`
(tree `1b1c0c19eb8e43a6859a1dd75d5087cef4102ca1`) after independent
release validation. The fetched base was `5edc13c3`. The local and
GitHub release branches advanced across the two linear source
commits `2e702085` and `14ead3cd`. GitHub's exact branch tip was
confirmed after the push.

Sol 6.1 High independently replayed the release checkout's first
`make check` and `make bundle-size-check`. Both exited zero.
The Rust gates passed, including 1,309 native library tests. The
JS/Lykn suite passed 1,741 tests and 89 steps. Documentation passed
485 tests with 15 skipped blocks. Cold M6 passed its five test
populations and 20 comparisons. Five embedded compiler mirrors
matched. The measured bundle was 69,661 gzip bytes against the
81,920-byte budget.

The [release replay packet](release-async-hoist-replay.tar.gz) contains
424 files with SHA-256
`2b664d5296d83c631c71cd0ff981fc4f089cce30e19dbcb247e3e8a4e4d8a03a`.
Extraction reproduced the original files byte-for-byte. The pack
contains the exact independent review and logs under
`s10-release-hoists/`. All six hosted jobs passed at the promoted
revision. [GitHub Actions run 49452623068](https://github.com/lykn-lang/lykn/actions/runs/49452623068)
