# Iteration10 gate-output retention note

This is a transcript-backed transcription, not a copy of raw stdout/stderr.
The iteration10 scratch directory was inventoried after the commit. It contains
the source/emission/kernel artifacts and author receipt, but no per-command
stdout/stderr files. No gate was rerun to reconstruct logs. The exact argv,
cwd, pinned tool paths, PATH, DENO_DIR and exits below are transcribed from the
author receipt and retained tool-session summary. Text explicitly marked as a
summary is not represented as verbatim output.

## Pinned environment

- PATH: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin`
- DENO_DIR: `/private/tmp/lykn-p09-s10-cc/deno-dir`
- Lykn: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`
- Deno: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`
- Source root: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`
- Example cwd: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`

## Final focused gates

1. Cwd: source root. Argv: `lykn check examples/htmx-v4-host/fixture/trigger-host.lykn`. Exit: 0. Transcribed stdout: `ok (3 top-level expressions)`. No stderr was retained.
2. Cwd: source root. Argv: `lykn lint examples/htmx-v4-host/fixture/trigger-host.lykn`. Exit: 0. Transcribed result: no findings. Exact stdout/stderr were not retained.
3. Cwd: example cwd. Argv: `lykn build`. Exit: 0. Transcribed result: example built under its normal ignored target. Exact stdout/stderr were not retained.
4. Cwd: example cwd. Argv: `deno lint target/lykn/build/htmx-v4-host/trigger-host.js`. Exit: 0. Transcribed stdout: `Checked 1 file`. No stderr was retained.
5. Cwd: example cwd. Argv: `deno check target/lykn/build/htmx-v4-host/trigger-host.js`. Exit: 0. Transcribed result: no diagnostics. Exact stdout/stderr were not retained.
6. Cwd: example cwd. Argv: `deno bundle --no-check --platform browser --output /private/tmp/lykn-p09-s05-cc-iteration10/trigger-host-browser-bundle.js target/lykn/build/htmx-v4-host/trigger-host.js`. Exit: 1. Actual failure, as retained in the tool-session summary: Deno emitted its experimental warning and could not resolve `@esbuild/darwin-arm64` because network DNS was unavailable. The exact warning/error lines and stdout/stderr files were not retained. No retry, install, or fallback was performed.
7. Cwd: source root. Argv: `git diff --check -- examples/htmx-v4-host/fixture/trigger-host.lykn`. Exit: 0. No diagnostics; raw streams were not retained.

## Earlier nonzero outcomes

The source-authoring history included intermediate parser/form-boundary diagnostics and one shell-quoting failure (exit 127). The retained session summary does not contain their exact argv or diagnostic lines, and no raw files for those attempts exist in the inventoried directory. They are therefore disclosed as historical nonzero attempts with exact text unavailable, not transcribed or reconstructed. They preceded the final source hash and final successful focused check/build.

## Existing files and provenance

The directory inventory found `author-return.md`, `commit-message.txt`,
`trigger-host-compile-draft.d.ts`, `trigger-host-compile-draft.js`,
`trigger-host-current.kernel.d.ts`, `trigger-host-current.kernel.json`,
`trigger-host-pre10.js`, `trigger-host-pre10.kernel.d.ts`, and
`trigger-host-pre10.kernel.json`. None is a raw gate stdout/stderr capture.
This note is newly authored from the retained tool-session summary and is not
an original gate log.
