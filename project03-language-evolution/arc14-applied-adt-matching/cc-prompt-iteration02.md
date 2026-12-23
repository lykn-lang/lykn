# Arc14 correction 02 · embedded payload and guidance

Use the same Luna 6 High CC on `codex/p03-a14-do-prefix` at
`lang/.worktrees/p03-a14-do`. Start at `9c5e45cf`. Follow the
[initial scope](cc-prompt-iteration01.md). Do not change accepted
compiler logic or tests for this integration failure.

The coordinator's clean `make check` failed M6 at macro_dependencies.rs:1092.
The tracked `crates/lykn-lang/embedded/packages/lang/expander-core.js` still
contains the base compiler. Synchronize it byte for byte with the reviewed
canonical source, check both paths are tracked and identical and run M6.
Do not alter the drift test. Preserve focused receipts in
`target/arc14-do/cc02`.

Clarify Guides 00 and 01 at the typed bind and initializer explanations.
Use a concrete selected numeric field and a distinct local name to illustrate
early rejection of an incompatible binding inside `do`. Distinguish runtime
checks for unknown values. A same-spelling lexical `bind` self-read can
raise ReferenceError (Arc05 S07). Avoid implying it reads the enclosing
name. Keep sequential surface `let` separate. No new runtime semantics or
Book changes. Coordinate with the lead before committing only these paths.

All authored research helpers, scripts, orchestration, validators, evidence
processing and command-construction logic must be Lykn. No Python execution
or parity exception, Ruby, Fennel, handwritten JS/Node or shell substitutes.
Direct invocations and basic filesystem lifecycle only. No push, integration
or planning edits. Coordinator and independent Sol 6.1 High CDC recheck
the final candidate and the six original claims.
