# Iteration05 author return

## Frozen source

Assigned source root: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x` on `codex/project09-arc09-core`.

Commit: `2f698487d8f9523691b061a9a631fe7ebf0155af`  
Tree: `a761a51c427356754dfa122d6ba4fef6607cc74d`  
Authorized path: `lib/htmx/v4-runtime.lykn` only; worktree clean after commit; trailers are contiguous.

Final source SHA256: `963a9f1bf0d3793c1e245d3bd394aaa7988d2b8b8cb1d61ecce5242cd58f34b1`  
Final normal emitted runtime SHA256: `dcd6608cd77f1d7d760750962110e606947c48e0697c7303a3d1e2973d761429`  
Saved pair: `/private/tmp/lykn-p09-s06-cc05/pair02/`.

Superseded pair01: source `3203cf018a349e210d84777b9ad87a9ddc3d0bc0c7f255d5b073085f61b64397`, emitted `251ffe3c5ab5972fdee98e871a2e9d1ae85a18567eff9a78bf896fb095c9402f`. It was replaced by a source-only early-return reshape to leave the old swap tail in its original shape. No source changes followed pair02.

## Final checks

Pinned executable directory: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ`; owned `DENO_DIR=/private/tmp/lykn-p09-s06-cc05/deno-cache`.

- `target/release/lykn check lib/htmx/v4-runtime.lykn` — exit 0, 81 top-level expressions. Output files: `checks/source-check-02.stdout`, `.stderr`.
- `target/release/lykn lint lib/htmx/v4-runtime.lykn` — exit 0, no lint findings. Output files: `checks/source-lint-02.stdout`, `.stderr`.
- `target/release/lykn build` — completed successfully in the assigned source root, emitting `lang`, `browser`, `testing`, `htmx`, and `consl` under `target/lykn/build/`. Native tool output was captured in the tool result; no redirected build stream files were created.
- `target/release/lykn test test/surface/htmx-v4-host_test.lykn` — 2 passed, 0 failed. Native tool output was captured in the tool result; no redirected test stream files were created.
- `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check target/lykn/build/htmx/v4-runtime.js` — exit 0. Output files: `checks/emitted-check-02.stdout`, `.stderr`.
- `git diff --check` — clean before commit.

A first build process creation attempt used the nonexistent workdir `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/worktrees/project09-arc09-core/0.6.x`; it failed before process start with `No such file or directory (os error 2)`. The corrected command used the assigned source root and completed successfully. No fallback source tree was used.

## Emitted-flow review

The new branch returns early only for a connected non-body target with `style === "delete"`. It adds the swapping class before reading/awaiting the optional raw swap delay. After the delay it checks the live parent, calls cleanup, then reads the target's live parent again for removal. It returns the original target without retargeting, settle, processing, custom handlers, or swapping-class-finally cleanup. The preexisting none/empty, outerHTML, innerHTML, and extension branch bodies remain in their original order. The ordinary task list, `Promise.all`, aggregate source rebound, and single after/finally swap events remain unchanged.
