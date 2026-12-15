# Published native header owner checkpoint

On 2026-12-14, the operator asked to fetch, rebase, independently validate
and publish the accepted header checkpoint before the next native scope work.
GitHub release had advanced from `0ad98903` to
`7c61da5c94f96a2a4323e43602ffdaa422357e1f` with examples and the native
single-statement `fn` lowering repair. The two accepted patches ending at
`63c98b462d20266650eed01e73549b2fb5e2f167` rebased cleanly on the new
`codex/adt-native-nested-forms` task branch. Range-diff reports equality
for `519b626b` to `533309ca` and `63c98b46` to `ba2c6d8d`.

Sol 6.1 High [independently accepted](release-header-owner-cdc-verification.md)
`ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7`,
tree `3eb6a89b1b3c16c494c0c28235ad47d770cc4a44`. A fresh canonical
`make check` passed 1,982 Rust tests, 1,661 JS/Lykn tests with 76 steps,
and 482 documentation blocks, with 15 documentation blocks skipped.
All 60 header and raw-barrier CLI routes passed. The replay matched 50
header artifacts, 45 warning bags and 18 barrier artifacts. Three actual
Deno TypeScript checks passed. Both current checked and stripped
ordinary `fn` controls executed successfully and discriminated the
intentional upstream statement-block change from the earlier emitter.
The [independent replay](release-header-owner-cdc-replay.tar.gz) has
SHA-256 `47afc92be6c7b676a204cfab038c67197572508084ac4835fc7a369263737ef1`.

The final GitHub fetch confirmed `7c61da5c` as the remote base. The clean
release checkout fast-forwarded to `ba2c6d8d`, committed citations passed,
and the normal GitHub push moved `7c61da5c..ba2c6d8d`.
Direct remote verification recorded `ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7`
at `refs/heads/release/0.6.x`.

Root rebuilt the actual release checkout. The resulting CLI SHA-256 was
`9214f987a605cbdf5d75c027053a7dd20dca06e91d520d8d9e1cc018eb66883c`.
The checked-in sole-statement function fixture checked, compiled and
executed with the expected final `[42,0,42]` and `42` lines.

All six hosted CI jobs passed on the exact pushed commit, including the
bundle size gate and publishing pipeline tests.
[GitHub Actions receipt](https://github.com/lykn-lang/lykn/actions/runs/49230826726)
