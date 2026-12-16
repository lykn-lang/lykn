# Release replay of named synchronous generator bindings

The published `release/0.6.x` tip
`b131ac88647178a1eb3dbc6f34e44771d984dbd0` already contains the two
requested emitter deliveries. [Live defaults](generator-live-defaults-delivery.md)
at `8c687e54` added call-time initialization and shared parameter binding
access. [Body redeclarations](generator-body-hoist-delivery.md) at
`bc11e714` added the call-time seed for the original generator body's
separate scalar `var` binding. Both commits are ancestors of the published
tip. Sol 6.1 High independently matched these facts against the native and
public source. The public helper and its embedded mirror share Git blob
`5b5e4ecfe8845dff8ef54cf0bc57181965f38f31`.

## Fresh replay on 2026-12-15

The read-only source export came from the exact GitHub release SHA above,
tree `c2c02b974d537328490cbde2c2c92e79db5b0454`. The worktree
`.worktrees/0.6.x` stayed at `c12e0da7`. In the export, the optimized
native CLI was built with `cargo build --release --locked --offline -p lykn-cli`
and isolated Cargo output. Executable SHA-256
`86695fd8d842561c9c37351c532f870f01d60a15b166a5fd905b67b149a0220f`.
The public route used the actual `lykn(source)` export, the existing Lykn
driver in the replay packet, and the export's `packages/lang` and
`packages/browser` through a Deno import map. Both ran generated modules
in Deno 2.9.6. The [hosted run](https://github.com/lykn-lang/lykn/actions/runs/49709548766)
was also verified at the same SHA, with all six jobs passing.

The [D19 packet](generator-live-binding-replay.tar.gz) remains frozen.
The exact `d19-final-candidate.lykn` compiles and runs on both released
emitters. Both stdout files match the two archived traces byte-for-byte,
SHA-256 `77cabe5dda7110da74ca3489b94ef049f84e72eb72e13286b2d7e888010cd74f`.

The three archived Source controls have two escaped setters each written as
`(=> (value) (= leaf value))`. The old native oracle emitted assignment
there. Both released routes emit equality, consistent with the documented
[surface operator](https://github.com/lykn-lang/lykn/blob/b131ac88647178a1eb3dbc6f34e44771d984dbd0/docs/guides/00-lykn-surface-forms.md#L1212-L1220).
Fresh unchanged runs agreed across routes and performed no escaped writes.
To test binding changes, the scratch copies replace only those two forms
with `(=> (value) (kernel:= leaf value))`. This reproduces the original
oracle's explicit assignment intent while retaining the earlier input and
outputs as historical evidence.

| Archive Source | Corrected input SHA-256 | Checked native and public result |
| --- | --- | --- |
| `source-live-binding-oracle.lykn` | `550a942e2a5094b50a1f946c8d03dddab78cd1efd07b62d07dac50b69547bfc0` | Exact `d19-baseline-live.stdout` |
| `resume-guard-ownership.lykn` | `aef49e78a79bd9bd1f85fcb834a98a9b082bd88a254968b96f6ae6b1bd976b93` | Exact `d19-baseline-guard.stdout` |
| `closure-name-oracle.lykn` | `3983754c2a9570cfdcdcf0bf4a4dc55a591021ac5321149b12b5eb99535fabe8` | Exact `d19-baseline-names.stdout` |

All 11 final compile/run route pairs exited zero. Native
`--strip-assertions` matched the live and closure-name traces. Its guard
control correctly ran the shared body with the late string mutation and
yielded `foreign1`, while the separate `var` still yielded `6` with the
default reader returning `foreign`. An initial stripped CLI invocation
used the wrong flag and failed before compilation. The results above use
the documented flag. Generated output and logs remain in the isolated
target. No compiler, Book, release branch or hosted state changed.

Luna 6 High independently ran four existing delivery witnesses on the
same release compiler. `generator-live-formals.lykn`,
`generator-body-hoist.lykn`, `body-copy-clock.lykn`, and
`body-function-winner.lykn` compiled and executed on all three routes,
with 12 successful compile/run pairs. Checked native and public stdout
matched for all four. The two stripped differences were the expected
absence of parent guards in the invalid selector controls.

The interleaved shared cases see writes before and between resumes. The
separate body case yields `12` and `22`, while the escaped reader sees
`60` and `80`. The checked first-resume guard follows the same binding
owner as the resumed body. This verification covers the two named
synchronous cases and leaves the wider ledger criteria open.
