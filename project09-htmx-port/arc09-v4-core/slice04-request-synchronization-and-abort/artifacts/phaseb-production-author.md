# S04 PhaseB CC author checkpoint

## Frozen source

- Assignment: committed `cc-prompt-iteration01.md` at planning commit `73a67c955fe30af64e75ac064d017e142b33d1e0`, SHA256 `57bd6a65d14d812abe8a0b2baaf201dc75ff088cb8546918f23f6b02f6700e07`. Active correction: `cc-prompt-iteration01-addendum01.md`, committed planning change `fbb2999119f15250eb1e9bf9be3b8e2e73f63015`; confirmation guest MUST use `execute-guest(..., true, true)` (async expression), as implemented. It supersedes the issued prompt's mistaken “synchronous expression” phrase.
- Source home/branch: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, `codex/project09-arc09-core`.
- Base: PhaseA commit `a337eedeaac1baa482ebe1c6c4b63b3882ce6e11`, tree `414860ec5f7434d2974f23720aecbd3da6011fcd`, clean at PhaseB intake. Commit: `8edc648ff7e5cd96415bf9278939ee06696bd52c`, tree `a2c16768214300fb16fadfcde6a5796e389e0ef4`; title `Complete confirmation and timeout request flow`; only `lib/htmx/v4-runtime.lykn`, 37 insertions/36 deletions. Required contiguous co-author trailers present; Git identity untouched; source worktree clean post-commit.
- Before runtime SHA256 (HEAD source): `a61a72d69c96663f9fcfe15fbd55400632eac8020728773e9a4b3f3ac365be61`. Final runtime SHA256 `2a3398ed6bd2c75c9007a2ad5f73e3dd70446d54f6225124c3dd4b4977485bdb`. `deno.lock` unchanged: `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`; `project.json` unchanged: `6c87aae5329749ae2011dff30a0952f4766575b898e14ca56c406fc0ae2ad3fb`.
- Compiler `bin/lykn` SHA256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`; pinned Deno SHA256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`; pinned esbuild SHA256 `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.

## Commands and environment

All commands ran with cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, `PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`, and `DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir` where relevant. Raw stdout/stderr retained in this scratch directory.

- `bin/lykn check lib/htmx/v4-runtime.lykn` — exit 0; output `ok (70 top-level expressions)`.
- `bin/lykn lint lib/htmx/v4-runtime.lykn` — exit 0; `no lint findings (1 file(s))`.
- `bin/lykn build` — exit 0; built `@lykn/lang`, `@lykn/browser`, `@lykn/testing`, `@lykn/htmx`, `@lykn/consl`.
- `bin/lykn compile lib/htmx/v4-runtime.lykn -o target/lykn/test/v4-runtime-phaseb01.js` — exit 0. Normal build output `target/lykn/build/htmx/v4-runtime.js` and explicit compile output are byte-identical; SHA256 both `f732aef5cb21350bb251fa176f12a2ba5c69fc896326d240f0e88b14401c48b2`.
- No test suite or PhaseA seven-unit set was rerun: runtime-only assignment and no unrelated duplicate gates. Native fixture/browser/server actions remain unissued and unperformed.

Log hashes: check stdout empty `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`; check stderr `cc89a85d6687834deb733d25671b2ad3afbb69f06a0653dc1785780d71ab8454`; lint stdout empty (same empty hash); lint stderr `75c8793eca1a1530a843c07e80685556060d68a2b98791dcc64f5dc8ebbd76c5`; build stdout empty; build stderr `c6f174fe0079e0268e271781ff39a6c4ec995ce064ab26776632cbeb5659887b` (five package lines, zero warnings); compile stdout empty; compile stderr `adfc0d2cb8c162310aa564525bb7e1fd73dd883439dbb9371d1912c3aa2bae50` (16 unused-binding warnings). Focused check/lint had zero findings/warnings. Do not attribute compile warnings to build or suppress them.

## Emission readback and scope

Normal ESM was inspected across the whole affected chain. `createRequestContext` stores `confirm` from `inheritedAttr(element, "hx-confirm", config.implicitInheritance)`; request options have no preseeded `timeout`. Admitted `issueRequest` emits a real Promise and `triggerEvent(source, "htmx:confirm", detail)` with same ctx and `issueRequest`/`dropRequest` resolving true/false. JS confirmation calls `executeGuest(source, {ctx}, code, true, true)`; a returned async result is assimilated by Promise resolution; otherwise the real `window.confirm` is called. Cancellation leaves the Promise pending until callback use. False returns via real finally without timer/acquisition/request event.

After confirmation, non-nullish explicit timeout runs `parseInterval`; otherwise current `config.defaultTimeout` is read. Native setTimeout is entered only on JS-truthy timeout; only then is `ctx.requestTimeout` assigned. Its callback guards current `ctx.request?.abort?.("timeout")`. Resource acquisition follows timer and remains within try. Catch preserves error object/detail and status via native string addition; nullish errors do not read `.name`; AbortError suppression follows actual signal reason. Finally binds optional catch result, awaits it as a plain statement (`await extensionResult`, no await inside a sync IIFE), clears the handle unconditionally without deleting it, retains HX-Trigger, then finally event, resource restoration and last exact-owner queue continuation.

Out-of-contract boolean/object timeout parsing remains the explicit S09 boundary from the addendum; no parser broadening, feature/API/reprocess changes, diagnostic suppression, tests, or other path edits were made. All eight S04 RF rows remain OPEN pending independent CRC and native fixture assignment. This receipt is author evidence only.

## Initial self-check note

One historical receipt transcribed the PhaseA baseline SHA incorrectly. The verified grouped digest recorded above is authoritative.
