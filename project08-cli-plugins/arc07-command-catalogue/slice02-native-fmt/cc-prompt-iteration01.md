# CC — S02 correction01: filesystem capability proof

2026-12-14; root approved this exact fixture adjustment. Same CC/context and
initial contract; used1/5. Read this complete short direction and acknowledge
before CDC renews the lease. No source/test write until that explicit transfer.

Initial native_fmt session41022 exited101:3passed/1failed at fixture mkdir,
before Lykn launch, Darwin errno92/EILSEQ at test222. Preserve original
`artifacts/native-fmt-process.raw`, native result and failed fixture receipt.
This demonstrates the local temporary filesystem's filename restriction, not
a native provider failure; do not reconstruct or overwrite the original run.

Change ONLY `crates/lykn-cli/tests/native_fmt.rs`: keep the full successful
non-UTF8 cwd+existing operand+roothelp test/assertions intact under explicit
`#[cfg(target_os = "linux")]`. Add a real `#[cfg(unix)]` process control passing
a nonexistent raw non-UTF8 operand, expecting formatter read-error/status1,
not Clap/external-JSON status2. No runtime probe/skip/ignore, weakened Linux
assertion, mount/VM survey or product/config/environment change.

The common Unix control proves only that native argument bytes reach file I/O;
it does not prove successful non-UTF8 file/cwd operation on macOS. That full
filesystem case MUST run in actual Linux proof before final arc acceptance.
Keep this applicability limit explicit in row04/final platform handoff.

The existing uncommitted eight-path implementation stays preserved. After
coherent ack CDC transfers the one fixture-edit path plus index/nativeGit/
build/test outputs; remaining seven source paths stay unchanged. Re-run full
native_fmt into a NEW direct raw, then finish the original final focused proof.
Any other necessary source correction/failure stops affected work for CDC.
Before committing the complete original eight-path candidate, request root's
fresh GH/local-release receipt; literal message file/adjacent trailers and
explicit named-path --only commit remain. Then normal package-list and ONE
unchanged fullmake with direct raw/whole native objects. No post-focus edits,
bypass/serialization/assertion relaxation or unrelated gate. Return all leases
promptly before the existing execution/closing append. No remote actions.
