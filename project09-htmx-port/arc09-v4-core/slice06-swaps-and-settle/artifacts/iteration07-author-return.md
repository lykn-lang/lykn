# Slice06 iteration07 author return

## Frozen source

- Worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`
- Branch: `codex/project09-arc09-core`
- Commit: `bd4b047bd99a03470fd5d33dcb25f428cfaafd31`
- Tree: `b990190d51051763291d39bd6835368ef3a3034c`
- Status: clean
- Changed path: `lib/htmx/v4-runtime.lykn` only
- Source SHA-256: `31fe3b7e206d06a861f7e144c6f84282938f02538cc9267dfbdf9f45d8588f7c`
- Normal build output: `target/lykn/build/htmx/v4-runtime.js`
- Output SHA-256: `1a9f71e51169535c33765bbd1ce0e91581579cfb05b1247ff2694fce8b8d9aa0`
- Immutable source/output snapshot: `/private/tmp/lykn-p09-s06-cc07/final-pair-01/`
- Commit message has the required contiguous Codex and Billo AI trailers.

## Implementation and emitted review

The new early branch handles only connected non-body `textContent`, `beforebegin`,
`afterbegin`, `beforeend`, and `afterend`. It preserves the empty-data plus
`swapEmpty:false` skip. Text replacement snapshots and cleans only powered
descendants before assigning fragment text. Placement operations use actual
`Node` references: target, firstChild, append, and nextSibling as appropriate.
The branch keeps the original target, adds/removes the swapping class around
insertion once, emits the existing per-task settle hooks with the original task,
newContent and settleTasks references, and processes the retained incoming nodes.
The settle delay and await occur only when hooks add settle tasks. Existing
delete, outerHTML, innerHTML/custom paths and Promise.all aggregate/source-rebind
flow remain separate.

I reviewed the saved generated pair through the new branch and old insertion
tail, including emitted lexical scopes, native method receivers, async returns,
Node anchors, class ownership, settle references and process endpoints. No
fixture, server, protocol, API, unit or package input changed. No receiver or
browser/native case was run by CC.

## Gates and attempt history

Commands were run from the assigned source root using
`PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`
and `target/release/lykn`.

1. First source check and lint attempt on the initial draft: check exit 1,
   `unterminated list at 697:1`; lint exit 2, same parse error. The closing
   parenthesis was corrected.
2. Corrected source check: exit 0, `lib/htmx/v4-runtime.lykn: ok (81 top-level expressions)`.
3. Corrected Lykn lint: exit 0, `no lint findings (1 file(s))`.
4. An initial workspace build before the empty-data guard correction exited 0;
   it does not bind the final source. The final workspace build after the
   correction exited 0 and built `@lykn/lang`, `@lykn/browser`, `@lykn/testing`,
   `@lykn/htmx` and `@lykn/consl` under ignored `target/`.
5. The first unchanged host-unit command exited 1 with `PermissionDenied` writing
   ignored `target/lykn/test/test/surface/htmx-v4-host_test.js`. One escalated
   retry call was aborted before dispatch. The final same unit command ran with
   the narrow target write grant and exited 0: 2 passed, 0 failed.
6. Pinned Deno check of `target/lykn/build/htmx/v4-runtime.js` exited 0. Its
   actual stdout/stderr redirection files are `final-pair-01/deno-check.stdout`
   and `final-pair-01/deno-check.stderr`.
7. `git diff --check` exited 0 before commit. The commit touched only the
   authorized runtime path.

Lykn check/lint/build/unit output was returned directly by the native tool call,
not redirected to raw stream files; those results are transcript-backed. The
Deno check streams are retained as files. No claim is made that the pre-correction
build output or failed unit attempt validates the final source.

## Scope boundary

This return covers the five connected non-body insertion styles only. Body
downgrade, general task/string-target/spec edge cases, timing equivalence,
transition queues, broader styles and all other open RF owners remain outside
this increment. The unchanged calibrated fixture and backend evidence remain
applicable only by their exact retained input identities. CRC review of the
saved pair is independent and separate from this author return.
