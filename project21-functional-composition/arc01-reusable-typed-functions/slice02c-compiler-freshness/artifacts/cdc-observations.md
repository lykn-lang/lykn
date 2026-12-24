# Independent CDC observations — S02c

## Dispatch and scope

Lead opened the bounded [assignment](../cc-prompt.md) on planning. CDC read the
prompt, plan and ledger, then dispatched a separate Luna 6 High CC with
`fork_turns: none`; the existing S02a CC continues independently. Freshness source
home is `lang/.worktrees/p21-compiler-freshness`, branch
`codex/p21-compiler-freshness`, initial commit
`c69dbae38678bd0ebf096cb9f0315c5c1e65827d`. Live branch/HEAD matched. No Git
mutation or source edit is performed by CDC.

CC read back workspace/package parity, framed full-tree identity, warm repair,
locking/siblings and delivery boundaries. Its first focused regression failed
with exit 101: zero passed, one failed, because matching metadata accepted a
missing compiler file. This is CC-reported red evidence pending durable CC log.

## Initial independent review feedback

CDC inspected the build support, build script, extraction changes, Make refresh
and both cache-path consumers. Sorted relative paths and length-framed bytes
feed the existing locked SHA-256 dependency at build time. This is payload
identity, with no compiler semantics change. Full-tree comparisons replace the
previous partial file census. The expected runtime behavior checks remain.

Lead identified a build-support warning, potential added public API and empty
refresh hazard. CDC relayed these immediately. CDC additionally flagged an
extra closing parenthesis in the new Lykn path helper, requested real repair
assertions after missing/damaged payload (including equal-length changes), and
asked for owned-cache ancestor symlink handling. These are in-flight review
items, not accepted behavior or evidence of final failures.

CDC authorized replacement of `bin/lykn` in the isolated freshness worktree
only, for focused real CLI checks; lead was notified. The lead still owns full
checks, two-build A/B evidence, publication dry run and Git. S02a binaries and
source remain separately controlled. All five CF rows remain open.

CDC's initial ancestor feedback was insufficiently precise. CC subsequently
checked all path ancestors; lead identified that this rejects standard macOS
`/tmp` and `/var` aliases and legitimate linked configured cache roots. CDC
clarified that the external configured base is trusted/resolved, while symlink
checks belong to Lykn-owned descendants and should avoid repeated ancestry
stats per payload file. A real `/tmp/...` control is required. This review
correction is retained; the all-ancestor variant is not accepted.

## Independent focused verification

CDC ran `cargo test --offline --all-features -p lykn-lang --lib expander::embedded::tests`:
5 passed, zero failed/ignored, 1,482 filtered. After the final guard-only Clippy
correction CDC repeated it: again 5 passed, zero failed/ignored, 1,482 filtered.
The final embedded source SHA-256 was
`46e3c0941655efbe19129c40256bf325279544a0ea446cbeca16e40ab2747d6f`.
The two runs select the same five tests, not ten unique tests.

CDC independently ran the existing M6 test through Cargo's freshly built CLI:
1 passed, zero failed/ignored, 13 filtered. This compares complete canonical,
embedded and extracted path sets/bytes and executes the standalone/Public
compiler controls. It is one selected Rust test with internal route checks,
not a claim that all 14 macro tests were independently rerun by CDC.

A separate Lykn fixture expands an identity macro and logs 42. CDC compiled it
twice using `target/debug/lykn`, a fresh absolute cache under the actual macOS
`/tmp` alias and normal `DENO_DIR`. Both commands exited 0; Deno execution
printed `42`. Cold/warm generated output compared byte-identically. After
execution the extracted compiler.js compared equal to canonical compiler.js.
The directory was
`0.6.0-fda8db5f3be4fc0fd505de9897266fca24bfef8960734b26f1f244d4e6eed422`;
debug CLI SHA-256 was
`4b722b9611e4d67549ff9aaedd5f5f95df79824745e7c56514492903f2f9610f`.
Single wall-time observations were 0.70 seconds cold and 0.29 seconds warm;
these include subprocess work and do not establish a benchmark or overhead
comparison. Scratch fixture/output is `target/p21-fresh-cdc/observe.lykn` and
its generated JS in the isolated freshness worktree.

CC's durable [execution record](cc-execution.md) preserves its initial red,
macro 12/14 prerequisite/helper failures, abrupt-tail syntax/stale-bin failures,
three correction passes and strict Clippy/fmt results. Lead owns final rebuilt
binary, all full gates, package verification and cross-build A/B evidence.
CDC has not closed any row before receiving those final receipts.

Final frozen source pin independently read by CDC:

| Path | SHA-256 |
| --- | --- |
| Cargo.lock | e914b601a78544b69cebf4acdf1252542760f7aa83cfe5e5dd81a027d521a69e |
| Makefile | 73236475ac770c6ff895f19e375c687fa4c7687f99cd71c3ebbf77caf39b2ac4 |
| crates/lykn-lang/Cargo.toml | e56a585302fb31c09d0dbdc24c797e891065540b06e52195cf3497f15ad1966c |
| crates/lykn-lang/build.rs | dad99f6ed38976b9b724747c904cc5e96dec029544be72c769d5b17927ed5ee7 |
| crates/lykn-lang/build_support.rs | b9f53101f1177844c6afc2009e1b24a3b10f4a9a3bce1427541cef5ce0aa8b8a |
| crates/lykn-lang/build_refresh.rs | 887729a58e6453cc7cb0b7e97742dad0f95591f38ac1f21eb7d90fb203e7b91e |
| crates/lykn-lang/src/expander/embedded.rs | 46e3c0941655efbe19129c40256bf325279544a0ea446cbeca16e40ab2747d6f |
| crates/lykn-cli/tests/macro_dependencies.rs | 0b60a06fc333b8bbea848a3298577e6599138ff3fd6bcba9abfc7c897f2cfb03 |
| test/forms/abrupt-tail_test.lykn | 24e8b27c6878982adc90f196c2f27d0faec2860530a28338b8ac152dd2bb4d2c |
