# Published native lexical field checkpoint

GitHub and the clean local release were at
`9e67f9800a15e6747977ea5ba83a0ae389d8a4cf` after an exact fetch.
The release carried the live dist staging repair and a CLI guide
clarification. The published task checkpoint
`792bd5c597c7be3984b67cc8beaf201f3e1bc08f` branched from their common
parent `345cdfcd`. Its one patch rebased cleanly on a new local task
branch, `codex/adt-native-header-scopes`. Git range-diff showed equality
and all six scoped files matched byte for byte.

Sol [independently accepted the composition](release-lexical-field-cdc-verification.md) at
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`, tree
`fdfaacf9accb00d66b6dd8e6dd9bc70c40f37018`. Fresh canonical
`make check` passed 1,970 Rust tests, 1,660 JS/Lykn tests with 73 steps,
and 482 documentation blocks. The four live dist tests passed.
The replay matched 70 prior JS, kernel and DTS artifacts, passed three
Deno declaration checks, and reproduced both ordinary runtime controls
and both known boundaries. Explicit citations passed on the candidate
and again after the release fast-forward.
The [composition replay](release-lexical-field-cdc-replay.tar.gz) has
SHA-256 `9219b0951eacbbe8548802d3fb39b86c0d27c8551a80504b6dd1bfcdeeac9fd1`.

A fresh GitHub fetch confirmed `9e67f980` immediately before integration.
The release checkout fast-forwarded from `9e67f980` to `72c7e3e5`.
A normal GitHub push succeeded and a direct `git ls-remote` returned
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830` for
`refs/heads/release/0.6.x`. This records the local gates and remote ref
verification. The branch workflow runs its own normal hosted checks.

Root then ran `make build-release` in the release checkout. The resulting
binary SHA-256 was `fac5a48d27bdfd7bcf12efb2fe030b19da49dccdfc4efba5df8fa17abdc31384`.
It passed `lykn check` and real file compilation on the grouped
forward alias fixture. Both fields and both constructor parameters in
the emitted DTS resolved to `WirePacket`.

All six hosted CI jobs passed on the exact published commit, including
DD-37 bundle size and the publishing pipeline tests.
[GitHub Actions receipt](https://github.com/lykn-lang/lykn/actions/runs/49209671902)

The next GitHub fetch brought in exported ADT field regression tests at
`0ad9890341de5350f9da662a52d8a9bd0f91ac70`. The local release checkout
fast-forwarded to that published descendant of `72c7e3e5`. The new commit
contains test changes, and its hosted CI passed.
[Newer release CI](https://github.com/lykn-lang/lykn/actions/runs/49212509957)
