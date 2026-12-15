# Native nested formal binding prerequisite

Source candidate `e4d431b7612c785ee624df5e69434d41926de7db`,
tree `14940deb2d0ad70ef90024707dde16b27a333f01`, is based on
published `1f538e33`. Luna 6 High changed only
`crates/lykn-lang/src/emitter/runtime_names.rs`.

The existing formal-pattern walk now reports whether it visited a
parameter expression. Named functions, generators and arrows use
that result to distinguish the body var binding from the parameter
when a nested binding has a default. The two bindings retain one
physical spelling for the native JavaScript implicit copy. An
expression-free pattern still uses the shared binding. The native
kernel writer also treats negative numeric alias keys as computed
properties, so they participate in the same rule. This delivery
retains the existing class-method scope boundary.

## Independent verification

Sol 6.1 High accepted the clean candidate. The focused ownership
test covered nine cases, six split and three shared. The numeric-key
writer test passed. A direct Lykn fixture with two nested defaults
observed both once, in order, and produced the same JavaScript as the
historical baseline. Full `make check` exited zero on the exact
candidate with 1,309 native library tests, 1,732 JS/Lykn tests and 80
steps, and 485 documentation tests. The raw record retains 15
skipped documentation blocks, the initial sandbox file-read failure,
and the superseded focused filter that selected zero tests.

The [replay packet](nested-default-binding-replay.tar.gz) contains 81
entries and SHA-256
`dcffb48e7466a91720a813ac8a14296e169547b785154e54181b083d20b7c7cc`.
The independent verdict and exact command receipts are under `cdc/`.

## Release promotion

GitHub and the local release were both at `1f538e33` on refresh.
The independently accepted commit was its immediate child, so its
reviewed commit and tree carried directly into a fast-forward.
GitHub ref readback confirmed `e4d431b7` on `release/0.6.x`.
The [hosted CI run](https://github.com/lykn-lang/lykn/actions/runs/49435209101)
passed at that commit.

## Connection to ordinary projection

The public writer's live binding transport already exposes the
corresponding facts. A Lykn-authored projection of an expanded
ordinary callable observed `live` as a single parameter binding
and `copied` as a parameter and a body binding. Both `copied`
rows carried the `parameter-body-var` relationship and the same
physical name. The first scratch callback reproduced the previously
recorded [native arrow object expression emission issue](../../slice09-public-resolved-owner-case-unit/artifacts/delivery01-cdc-hold.md).
An explicit return produced a valid callback and preserved the
actual binding census. Both scratch attempts are retained.

The [ordinary lowering design](ordinary-formal-lowering-design.md)
uses these facts to choose the bindings an isolated body must copy.
The independently replayed control demonstrates that copying a
non-redeclared leaf exposes a stale value to its default closure.
TB-02 remains open for production projection.
