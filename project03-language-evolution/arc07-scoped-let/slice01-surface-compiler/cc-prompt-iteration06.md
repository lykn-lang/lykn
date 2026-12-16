# Correct Clippy in kernel let role traversal

Intake is clean `codex/scoped-let` at the actual Git object
`634e41263056528994c99130ba1a1ef94c162acf`. Read the current plan,
ledger and [verification](cdc-verification.md). At this exact pin
`make check` exited 2 after Clippy denied `needless_range_loop`
in `crates/lykn-lang/src/expander/mod.rs:154`.
SC-05 awaits this gate. Runtime acceptance remains separate.

Own only the implicated loop. Replace the index-only iteration
with `values.iter_mut().enumerate().skip(1)`, or an equivalent
ownership-preserving iteration. Keep the head intact, traversal
order and the first `for` initializer decision. Use the same
role-marking recursion and preserve the previous fixes.
Do not suppress the lint. Run focused Clippy and formatting,
then commit only the changed file and send the actual full Git
object ID promptly for exact-pin full validation and review.

Use the existing Git identity and hooks. Put both required
co-author lines in one contiguous trailer paragraph. Verify both
with `git log -1 --format=%B | git interpret-trailers --parse`.
Preserve the earlier commits. No history rewrite, rebase, merge,
push or external action is authorized.

Use Lykn for authored research helpers, scripts, orchestration,
validation, evidence processing, JSON and command construction.
Shell is for direct invocation and simple filesystem lifecycle.
No Python execution, fake substrate, extra permissions, safety
bypass or Git identity change is authorized.
