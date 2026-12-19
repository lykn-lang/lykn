# Filesystem read independent pre-composition CDC review

Reviewed clean producer source
`f7aaf37a161a698f4f6ce32731add4bd181c88dc`, tree
`f7a5faf0c9d2ddecf495b3eebf08c3fc5374620d`, in
`lang/.worktrees/named-options-fs-producer`, independent assigned Sol 6.1 High,
2026-12-19. Exact HEAD/tree and clean tracked status were checked before and
after independent execution; all 14 declared source hashes and CC receipt
hashes match. No source/Git mutation or new dependencies.

**No substantive pre-composition implementation blocker found. RF-01, RF-02
and RF-03 remain OPEN.** This review verifies the staged package and read
behavior on the explicitly admitted Arc01 compiler. It is not lexical-await
acceptance or final source-composition acceptance. Do not close RF rows from
the positive runtime evidence below.

## Source assessment

`lib/fs/macros.lykn` imports the accepted actual `required`, `choice` and
`parse-options` helper. Its schema declares required path, finite text/bytes
format (default text), and finite sync/async mode (default async). The four
branches emit direct lexical `Deno.readTextFileSync`, `Deno.readTextFile`,
`Deno.readFileSync` or `Deno.readFile`. Async wraps that call in explicit
`await`; no caller signature or mode is inferred. The original parsed path
node occurs exactly once. No wrapping, runtime parser, helper import or host
error replacement is introduced.

`fs-workspace.json` selects only `lib/named-options` and `lib/fs` under the
accepted Apache producer contract. Ordinary project workspace membership and
compiler behavior are unchanged. The staged macro entry uses the real producer
and is relocated alone to the consumer proof; the helper need not accompany
the emitted application. Explicit macro alias `fs:read-file` works. The source
example and guide agree on output selector `fs-read` and
`target/fs-read/current/fs/mod.lykn`, and the example's relative macro path
resolves from `examples/surface`. The bounded runtime read permission is usable.

## Exact independent checks

Compiler `/private/tmp/p15-arc01-book-bin/lykn`, accepted Arc01 source
`ee3ee6e42f984605b121e0e45bed2694ef76b463`, SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Native esbuild 0.25.5 at
`/Users/oubiwann/lab/lykn/lang/.worktrees/native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild`,
source provenance `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
Both binary hashes independently checked. Public compilation uses the exact
candidate's ordinary `target/lykn/build/lang` modules under `project.json`;
compiler implementation remains Arc01 on this branch.

- Pinned ordinary `lykn build`: exit 0.
- Actual `tools/fs-read-test.lykn` with the exact tool paths/hashes: exit 0.
  Fresh workspace `target/fs-read-tests/db58d1de-1cc6-4c78-9f19-ad267634236a`.
  Three fixtures on native checked, native stripped and public compilation:
  **9 successful runtime paths**, **8 negative options per backend**, one
  browser-adapter import refusal. All eight native rejected programs remain
  absent. Public rejects before emission.
- Physical matrix covers five reads: sync text, explicit async text, default
  text/async, sync bytes and async bytes, with options reordered and path event
  count exactly five. Text equals `hello`; bytes equal `[0,127,255]` on all
  three execution routes. Missing and denied files report actual Deno NotFound
  and NotCapable in sync/async modes with bounded read permission. Lexical Deno
  fixture receives its own calls and preserves sentinel identity.
- Independently authored Lykn discriminator uses all four lexical Deno methods
  with distinct results and checks original error identity for four host throws
  (including actual async Promise rejections) plus a throwing path operand.
  All **3 routes** pass: native checked, native stripped, public. Eight host
  calls total are observed; the throwing path causes no host invocation.
  No helper/companion runtime import. Final source/log and command/runtime
  receipts are in the proof archive. The first passing probe used synchronous
  mock throws; a second passing probe strengthens the async cases to real
  Promise rejection. Neither run is a fabricated replacement for the actual
  physical-file tests above.
- Actual documented source example runs with
  `--no-prompt --cached-only --allow-read=examples/surface/fs-read-file.txt`:
  exit 0, prints `Hello from Lykn.`. Independent ordinary no-library program
  runs without read grants: exit 0, prints `42`.
- `lykn fmt --check` over helper companion, example, three runtime fixtures and
  harness: exit 0. Source lint: exit 0, no findings in nine files. Actual
  `lykn check` of fs companion, harness, example and three staged fixtures:
  exit 0. `git diff --check HEAD^ HEAD`: exit 0.
- Independent committed `make check-cited-paths`: exit 0, 66 documents and
  601 admitted historical census citations. Inspected exact CC committed full
  `make check` log/hash: green, **1809 tests / 117 steps**, **491 docs**, zero
  failures. This is inspected CC canonical evidence; an independent full
  canonical replay is reserved for the final composed revision as assigned.

## Required composition/provenance work

The frozen pending fixtures `pending-sync-default.lykn` and
`pending-sync-explicit.lykn` each place an awaited read in an ordinary sync
function. They were read and archived, **not executed as rejection oracles** on
Arc01. After linear composition with accepted Arc02, run both fixtures on
native and public compilers and assert the admitted lexical diagnostic and no
output. Re-run the positive checked/stripped/public package/runtime matrix,
browser refusal, source example, ordinary control and full canonical gate on
that exact committed composed source before final independent RF disposition.

`tools/fs-read-test.lykn` currently accepts a different compiler executable but
hard-codes `ee3ee6e4...` as the producer's compiler-source provenance. That is
correct for this explicit pre-composition pin only. **Before the final composed
gate, accept an explicit actual compiler source ID and forward it to the real
producer**, updating invocation/help/receipts rather than falsely attesting an
Arc02 binary as Arc01. The guide's local producer command must likewise use the
actual composed compiler source ID and appropriate esbuild source/platform
values (prefer explicit approved variables instead of a frozen Darwin-only
example). Preserve coherent `fs-read` output selection with the standalone
source example, or update their mapping together. These are integration
provenance requirements, not pre-composition read-behavior defects.

Native callback option errors report 0:0 and public errors identify the macro
without precise source spans. The guide's lexical Deno and host-error claims
are supported; no browser filesystem or protected global Deno identity is
claimed. No write operation, await-policy completion or publication is accepted.

## Evidence and retrospective

`artifacts/cdc-precomposition-*` retains raw independent logs, source/tool/CC
receipt hash checks and the compact proof archive, including actual staged
producer output/receipt, relocated programs, fixtures, physical inputs,
pending negatives and independently authored Lykn probe. Previous CC failed
attempts and pre-manifest-rename inventory remain untouched. Existing
unused-binding warnings remain in raw logs; no emitted JavaScript was repaired.

The pre-composition boundary is useful precisely because direct host behavior
and static-option validation can be established independently of the remaining
lexical validator. It must not turn green old-compiler runtimes into async
authority acceptance. Final provenance and negative-policy replay remain the
explicit next gate. Producer read/build/runtime lease released after review.
