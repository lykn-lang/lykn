# S08 native owner and case release promotion

2026-12-14. GitHub and the clean local `release/0.6.x` agreed at
`fc7b5277f0467d64f69f670f91fac3276b95eece`. The accepted S08 task
already descended from that tip. `git rebase github/release/0.6.x`
confirmed it was current. The promotion candidate retained the three
linear commits `74a29251`, `4c3d5e44`, and
`1435a8065dedfec3105a372af7f638969e54e775`, tree
`39d01e681f55a92e5d1c1355cf5634c83b42f79d`.

Sol 6.1 High [independently accepted the promotion](release-native-owner-case-promotion-cdc.md)
at that exact pin. Fresh `make check` passed 2,053 Rust tests, 1,662
JS/Lykn tests with 76 steps, and 482 documentation tests. Both baseline and
candidate ran 60 native routes, with 200 receipt and artifact comparisons,
16 actual runtime executions, and six TypeScript sidecar controls.
Using the same Deno authorization for both executables reproduced the
expected fielded macro type-keyword diagnostic. The original
permission-denied receipt and the corrected replay are retained.
The freshly built native CLI matched the previous accepted executable.
[Independent replay archive](release-native-owner-case-promotion-replay.tar.gz)
SHA-256 `54c4f7fb4fb4b5c577e0efe471940e5aa5ea1f46f465b621e600449e5b4e8255`.

A final GitHub fetch confirmed `fc7b5277`. The clean release checkout
fast-forwarded to `1435a806` and a normal push published
`fc7b5277..1435a806`. Direct remote verification confirmed that exact
commit on `release/0.6.x`. The source tree matches the independent
check. All six hosted CI jobs passed on the exact published commit,
including the bundle size check and publishing pipeline tests.
[Hosted CI run](https://github.com/lykn-lang/lykn/actions/runs/49348910737)

[S09](../../slice09-public-resolved-owner-case-unit/slice-plan.md)
opened from the published tip in the dedicated
`codex/adt-public-owner-unit` task checkout.
