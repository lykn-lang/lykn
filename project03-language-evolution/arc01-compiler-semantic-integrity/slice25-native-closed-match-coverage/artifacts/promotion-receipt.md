# Slice 25 compiler and Book promotion

On 2026-12-15 the Operator authorized promotion to `release/0.6.x` and
Book `main`, with the planning close to be published after verifying the
hosted checks and Book deployment.

## Compiler release

GitHub `release/0.6.x` had advanced from the accepted base
`e4d431b7612c785ee624df5e69434d41926de7db` to
`cd99f102428e10174636ee9945181d1bc93321aa`. The isolated promotion branch
rebased dormant proof commit `ad8281de` to `60f21a9e` and enforcement
commit `b58e10eb` to `5718221306e695cb4cc4d126e5c3e570d6d1f2a7`.
The rebase had no conflicts. Git range-diff matched both patches and the
promotion touched the five reviewed source paths. The GitHub branch and
clean canonical local checkout both fast-forwarded to the integrated tip.

Canonical `make check` exited 0 at the integrated tip. It passed 266 CLI
unit tests, 1,330 language unit tests, 1,748 JS/Lykn corpus tests with 89
steps, and 486 documentation tests with 15 annotated blocks skipped. The
unchanged gate used the actual Deno and approved loopback access. The
transcript is under the source worktree's ignored
`target/s25-promotion/make-check-57182213.log` with SHA-256
`b96e42939a94e073ef8dc0ffd81187593bd2a398172a30067f15cde3caedcba8`.

The integrated compiler rejected all 17 incomplete occurrences through
`check` and both compile modes, producing no negative output files. Both
accepted JavaScript outputs matched their independently reviewed counterparts
byte for byte and printed `85`. Real warm `build`, `dist`, and `run`
accepted the complete package and rejected the partial package with missing
`Empty`. The partial build's cached JavaScript and source hashes matched
the original fixture, and the failed distribution staged no files.

All six hosted CI jobs passed on the exact integrated revision. The final
job completed at 00:09:48 Central time.

[Integrated compiler commit](https://github.com/lykn-lang/lykn/commit/5718221306e695cb4cc4d126e5c3e570d6d1f2a7)
· [Release CI](https://github.com/lykn-lang/lykn/actions/runs/49476489436)

## Lykn Book

GitHub `main` and the clean canonical Book checkout fast-forwarded from
`6461a26dfd4dca82125de40a8637c9a8397e626d` to the exact six-file reviewed
commit `2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5`. With the integrated
compiler and the real built `@lykn/consl`, the two complete Book examples
printed `filled 7` and `7`, `17`, `17` respectively.

The hosted build and Pages deploy both passed on that commit. Deployment
completed at 00:08:20 Central time. Live in-app reading confirmed Chapter 10
§§6–7 show the match results, the missing-case and all-guarded examples,
and the named setup reference. Chapter 33 §6 displays the native and
JavaScript/browser route distinction. GitHub reports the rolling
`lykn-latest.epub` at 143,716,192 bytes, updated at 00:07:58 Central time.
Its published SHA-256 is
`023bb1720556351768a47ff92ad2059faf7b82de99c8f29f265a6d7e221bf150`.
The successful Pages workflow reported Node.js 20 deprecation annotations
for existing actions.

[Book commit](https://github.com/cnbbooks/lykn/commit/2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5)
· [Pages and EPUB workflow](https://github.com/cnbbooks/lykn/actions/runs/49476511172)
· [Live exhaustiveness lesson](https://cnbbooks.github.io/lykn/part2/chapter10/7-exhaustiveness.html)
· [Live compiler routes lesson](https://cnbbooks.github.io/lykn/part7/chapter33/6-parallel-compiler.html)
· [Rolling EPUB release](https://github.com/cnbbooks/lykn/releases/tag/latest)

## Planning publication

The five Slice 25 planning commits were replayed onto GitHub planning
`23edcfc8dba8d377ef21859a73451a3d608e3d93` in an isolated publication
worktree. Conflicts in the backlog, Arc01 plan, and ADT roadmap preserved
the existing GitHub planning records and the Slice 24 promotion references.
The original Slice 25 close is `3d642e2f`. Its replay `6adfaf0b` preserves
the entire slice directory byte for byte before this receipt and the dated
rollup. Other unpublished local planning work stays on the canonical branch.
