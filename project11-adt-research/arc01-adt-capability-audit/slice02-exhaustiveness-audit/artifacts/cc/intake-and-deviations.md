# Intake and process record

## Required intake completed

- Assignment `cc-prompt.md`, adjacent `slice-plan.md` and `ledger.md`.
- Pinned task source `AGENTS.md`; repository `skills/lykn/SKILL.md`; full `docs/guides/09-anti-patterns.md`.
- Installed `testing`, `javascript-deno-guidelines`, and `rust-guidelines` entrypoints; collaboration-framework implementation-prompt-authoring intake section.
- Prior Slice01 `current-support.md`: scope and executed-witness/reproduce sections, plus `fixtures/public-compile.lykn`.
- Current `analysis/mod.rs`, `analysis/match_check.rs`, and `analysis/maranget.rs` relevant traversal/check implementations; `packages/lang/mod.js`; browser compiler exports and actual build/dist recipes.
- Historical Project08 reproduction/build/browser recipe portions and Project09 toolchain/build-stage/browser recipe portions. These were used as historical mechanics only, not current behavior.

## Process deviations and substrate failures

1. **No-Python violation:** executed `python3 - <<'PY'` immediately followed by the heredoc terminator `PY`, with no body. Exit 0; stdout empty; stderr empty; no file/output created. This was not authorized and is disclosed as a process deviation. No further Python execution occurred. Reviewer was notified.
2. First real browser build failed with `failed to run deno: No such file or directory` because the existing Deno directory was not on PATH. Repeated the real recipe with the existing Deno path on PATH; it succeeded.
3. Initial loopback server start failed with Deno `PermissionDenied` in the default sandbox. Operator-authorized escalated local start succeeded. Initial default-sandbox curl returned connection failure; escalated curl reached the actual server and confirmed `/` and fixture URL. These are substrate issues, not compiler findings.
4. Successful browser bundle recipe emitted esbuild warnings that package export condition `browser` was after `import` and `require`, plus one registry Download line despite copied real caches. Preserved as build output; not represented as exhaustiveness failures.

Full `make check` was not run because this was a bounded evidence-only audit with no implementation edits. See `proposed-close.md` for route limits and exact build/compile commands.
