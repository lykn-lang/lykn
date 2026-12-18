# PhaseA CC author checkpoint receipt

## Frozen source and commit

- Source worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`
- Branch: `codex/project09-arc09-core`
- Opening source base: `d61f63ef42395536b3d1088ef1c64dc9986b82ee` (clean at intake).
- Candidate commit: `a337eedeaac1baa482ebe1c6c4b63b3882ce6e11`; tree: `414860ec5f7434d2974f23720aecbd3da6011fcd`. Commit message: `Implement request queue and synchronization ownership`; required two contiguous co-author trailers present. No Git identity changes. Worktree clean after commit.
- Exact three-path diff: `lib/htmx/v4-runtime.lykn` (109 insertions/41 deletions), new `lib/htmx/v4-request-queue.lykn` (53 lines), new `test/surface/htmx-v4-sync_test.lykn` (111 lines): aggregate commit summary 273 insertions, 41 deletions, 3 files. No unrelated paths.
- Final source SHA256: runtime `a61a72d69c96663f9fcfe15fbd55400632eac8020728773e9a4b3f3ac365be61`; queue `5815418c7addc8049b2ff61d1090f68f9c323b6cb798031a209a26e68cefc0a1`; test `9dab4b0edbab793fe02969a56ec6aea6b854b413d8568ee9cf15236c34bad3ea`.
- Final emitted files under ignored `target/lykn/test/`: `v4-runtime.js` SHA256 `907ecfc98e96620fcae0ad3e05d16c671af5d0bf47a6276f978d5b2d4a3f685d`; `v4-request-queue.js` SHA256 `c20d91f045638615ab6077f47552f78796ceb3efe16fcfebe055f8a53f3fcd60`. These were emitted from final source immediately before the commit; no generated file was staged or committed.

## Actual focused commands

All below ran in the source worktree above. Pinned environment prefix used for compiler/test/build invocations:

```sh
PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin
DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir
```

- `bin/lykn check lib/htmx/v4-runtime.lykn lib/htmx/v4-request-queue.lykn test/surface/htmx-v4-sync_test.lykn` — final source: exit 0, all 3 files `ok`.
- `bin/lykn lint lib/htmx/v4-runtime.lykn lib/htmx/v4-request-queue.lykn test/surface/htmx-v4-sync_test.lykn` — final source: exit 0, `no lint findings (3 file(s))`.
- `bin/lykn test test/surface/htmx-v4-sync_test.lykn` — final source via normal Lykn wrapper, no extra Deno permissions: exit 0; 7 actual production-factory tests passed, 0 failed.
- `bin/lykn build` — final source: exit 0; built `@lykn/lang`, `@lykn/browser`, `@lykn/testing`, `@lykn/htmx`, and `@lykn/consl` under `target/lykn/build/`.
- Normal emission inspections were `bin/lykn compile lib/htmx/v4-request-queue.lykn -o target/lykn/test/v4-request-queue.js` and `bin/lykn compile lib/htmx/v4-runtime.lykn -o target/lykn/test/v4-runtime.js`; overall chained shell command exit 0. Runtime output showed actual queue lookup/admission, literal listener retention, nullish-safe request abort, late indicator/control collection and counters, cleanup, and queue continuation. Compile inspections printed 17 unused-binding warnings (including static `get-request-queue`); warning output was not retained separately. Do not attribute those 17 to the build log.
- Full test suite was invoked once using `make test-suite` in the source worktree, with the same pinned PATH and DENO_DIR. Shell redirections retained stdout/stderr at `/private/tmp/v4-phasea-test-suite.stdout` and `.stderr`; exact argv shell was `export PATH=...; export DENO_DIR=...; make test-suite > /private/tmp/v4-phasea-test-suite.stdout 2> /private/tmp/v4-phasea-test-suite.stderr; status=$?; cat ...stdout; cat ...stderr; exit $status`. The outer tool yielded without preserving a numeric command exit. Raw stdout ends `ok | 1784 passed (94 steps) | 0 failed (21s)` and `Test suite passed`; thus success is evidenced by the suite's own result, while numeric process exit is unknown.

## Full-suite applicability and retained logs

The one full-suite run compiled 109 Lykn test files and executed all 7 then-current queue tests. It preceded final edits to the runtime's absent-indicator default, nullish abort guards, request-queue listener placement/source order, and the test's explicit void-return assertion. Its exact source/test input hashes were not captured. Do not claim it ran on the exact frozen tree. The focused final check/lint and focused 7-test invocation did run on the exact frozen files; the final build did as well.

Raw test/build files were copied without moving or deleting originals into `/private/tmp/lykn-p09-s04-cc-phasea-a337eede/`. Original/copy SHA256 values:

- Fullsuite stdout: `77c90ecd263a578fe2dfd863009df9eeb7679854cd2ad43ce0ec4d5a4c87f421`
- Fullsuite stderr: `e6140b065927332630b008cece269ad05828927b79bf5507e838852ee7e1baab`
- Final build stdout: empty, `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- Final build stderr: `c6f174fe0079e0268e271781ff39a6c4ec995ce064ab26776632cbeb5659887b` (234 bytes, five package-built lines, no unused-binding warnings).

There was an earlier normal inspection command failure with exit 127 because the explicit PATH omitted the `rg` binary. It was an inspection transport failure after build success; later inspection used `/opt/homebrew/bin/rg`. Initial self-check/compiler errors and queue-test corrections were resolved before the frozen candidate; no formal review-return candidate was issued or consumed. Earlier tool-driven static suggestions were treated as self-checks, not review returns.

All 8 slice RF rows remain open. PhaseB timeout/confirmation, browser/protocol fixtures, package/regression/full gate, independent CRC and CDC close remain outstanding. This receipt records author evidence only.
