# Iteration07 companion — scratch emission verification

2026-12-17. Root explicitly clarified that normal pinned-compiler emission of
the already-authored changed Lykn proposal files is part of the requested
review. This supersedes only [issued07](cc-prompt-iteration07.md)'s no-compile
restriction. Preserve that prompt; no implementation pass/cap is spent or reset.

Use exact frozen scratch postimages, pinned compiler ea355b05…914d5 and existing
tools only. Record actual argv/cwd/tool and input/output hashes, exits/warnings;
owned scratch outputs/logs and cache only. No source-worktree/index changes,
application, source commit, tests, server/browser, dependency/tool/compiler
changes or installation. If missing tooling/dependencies/transport prevent the
check, stop that check, retain its actual failure and disclose it; do not delay
the reviewed patch or bootstrap anything to manufacture a result.

Compile only changed .lykn drafts and inspect actual normal emission for the
safe cleanup guard, mode/cancellation predicates, boolean ACK returns, one
awaited accepted-ACK→real detached-click path, full affected lexical/caller
scope and supported async/cell semantics. CRC independently checks the exact
emitted bytes. This is static proposal verification, not native fixture proof.
Any adjusted scratch draft needs a new immutable diff/hash and affected review;
never overwrite the first freeze or apply to the source worktree.

All other07 boundaries hold: authored logic surface Lykn only, no Python,
handwritten JS/Node/shell program, mock or substitute behavior. Approval to
apply and rerun remains pending the actual consolidated deliverable.
