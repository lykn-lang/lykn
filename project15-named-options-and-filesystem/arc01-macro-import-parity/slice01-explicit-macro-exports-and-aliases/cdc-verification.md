# S01 independent CDC verification

Reviewer role: independent Sol 6.1 High CDC. CC role: Luna 6 High.
Framework: collaboration-framework 3.2.0. Review is diagnosis and evidence;
root owns planning disposition and Git/integration. No source or Git edits
were made by this reviewer. The dedicated source/build/runtime lease is
released at this handoff.

## Exact candidate and verdict

Source worktree `lang/.worktrees/named-options-fs`, branch
`codex/named-options-fs`, commit
`26d9863974cbff9b4b46657039aac437018636c6`, tree
`ca51e681fef18d0ab184e130960696af28ed75a3`, compared with immutable base
`44630d6c93f9e0a162894435f075a72b386a495e`.
HEAD/tree and clean source status were checked before and after validation.
All eight entries of CC's `artifacts/source-sha256.txt` matched both times.
Read all changed production/test/example/guide files, the unchanged mirrored
loader, and affected native/public registration, cache and dispatch contracts.

**ACCEPT the bounded S01 candidate.** No new blocking implementation defect
was found. This is not Arc01/project completion or release authorization.
The expressly permitted distinct surface-module instance gap remains HOLD
for Arc01/S02, with its exact witness and broader acceptance obligation
retained below. General executable helper composition is not established by
privacy tests and remains a separate actual composition obligation.

| Row | Disposition | Independent evidence and limit |
| --- | --- | --- |
| EX-01 | ACCEPT | Original native/public declaration/import matrix; canonical `alias` and compatible `as`; checked/stripped/public execution; distinct ordinary same-spelled owners produce `41 43`; portable filesystem alias produces identical text and byte count 8. |
| EX-02 | ACCEPT | Private local and imported-helper names reject; unknown original, overlong alias and duplicate local reject; native actual per-expansion warm cache admits two distinct aliases and rejects private/missing warm lookups. Public retained repeated-path rejection and persistent-cache success/failure/recovery behavior were exercised. |
| EX-03 | ACCEPT for S01's specified compatibility scope; explicit S02 HOLD retained | Existing encoded-file-URL bare native test passes, bare-only native direct/alias execution remains accepted, public bare-only import remains rejected. Single surface alias preserves original implementation and executes. Distinct same-name surface registrations still fail native and require S02 disposition before MI-02 can close. |
| EX-04 | ACCEPT | Unchanged canonical make check passes on authorized local-process retry; committed citation gate included; browser cap and staging pass; real staged testing consumer runs in all three replay modes; cold extracted loader matches candidate; runnable surface example prints `The guard passed.` |

## Independent replay

Owned scratch `/private/tmp/p15-cdc-review-26d9863`. Deno dependency cache
was copied into this scratch from already available cached inputs; XDG
materialization and research outputs use independent owned directories.
No release-worktree build outputs were reused for candidate validation.
Candidate compilation used its dedicated `target/release/lykn`.
Research orchestration was authored in Lykn, compiled normally; no Python,
new dependencies or manual generated-code repairs were introduced.

`replay.lykn` runs native checked, native assertion-stripped and actual public
strict Source compilation, then executes successful generated output through
Deno with cached-only resolution and the individual input-file read grant.
The public runner resets macro bindings/gensyms between source units while
retaining the actual persistent module cache. It does not reset that cache
to manufacture cold-path success. Native warm paths are two imports inside
one expansion, not separate CLI invocations.

- `replay.log`: 16 inputs x 3 modes = 48 records, including a repeated valid
  explicit alias after negative cases. Successful runtime records have exit
  0, exact expected output and empty stderr. Negative diagnostics are retained
  verbatim. Private/transitive control proves visibility, not arbitrary
  executable macro-body helper calls.
- `surface-fs.log`: 4 inputs x 3 modes = 12 records. Surface alias prints
  `Hello, CDC` in all modes. Portable fs emits and runs sync, awaited and
  default text reads plus byte read, producing three identical JSON strings
  and length 8. Legacy fixed-name native checked/stripped reads work; public
  rejects the unexported legacy module, as documented.
- `staged.log`: 1 real staged package consumer x 3 modes = 3 records. All
  compile/run exits 0 and print `staged testing passed`. The emitted testing
  runtime import is actually resolved and executed.
- Native `macro_expansion` integration gate: 11/11, including the existing
  encoded-file-URL witness and new exact member-call/alias controls.
- Public targeted macro-module gate: 3/3, including both rename spellings
  and short/overlong binding rejection.
- `lykn run examples/surface/macro-alias.lykn`: exit 0, expected message.
- Browser adapter: exit 1 with `import-macros not available in browser`.
  File-backed macro loading remains unsupported there.

## Canonical and delivery gates

`CARGO_NET_OFFLINE=true DENO_DIR=<owned>/deno XDG_CACHE_HOME=<owned>/xdg
make check` first exited 2: the existing plugin runtime local-listener test
failed under sandbox restrictions (268 passed, 1 failed in that suite).
The unchanged command was retried with authorized local-process permission
and exited 0. No assertion, test selection, recipe or permission forwarding
was altered. Complete logs retain all Rust suite denominators and zero
failed/ignored results on the successful run; JS/Lykn reports 1806 passed
with 117 steps, and docs reports 491 passed (17 pre-existing skipped fence
blocks during extraction). The canonical gate itself contains existing
registry reachability/JSR and publishing dry-run checks; this is not a claim
that the entire canonical gate is network-free. Direct research executions
use cached-only inputs; Cargo remained offline.

`make check` includes committed-HEAD cited-path validation, release build,
Clippy, formatting, source checks/lint, Rust, full source corpus and docs.
No redundant second documentation gate was substituted for that full gate.

`make bundle-size-check`: exit 0, gzip 84960 bytes against 92160-byte cap;
historical baseline 27630, delta +57330. Existing astring export-condition
warnings remain in the log.

`make build-dist`: exit 0, five actual packages staged. Source canonical,
embedded, staged and freshly cold-materialized `macro-imports-deno.js`
all hash to
`7d27d02680b3335322f746040627a6a1b554f83ac7d6c6fccaca2b210e00be65`.
Staged testing `mod.lykn` is byte-identical to source. This proves staging
and a staged consumer, not registry publication or release propagation.

## S02 carryover: distinct surface registration owners

Retained `surface-a` and `surface-b` independently register `greet`, with
Hello versus Other implementations. Caller imports one under `alias` and
the other under `as`, then invokes both. Independent replay reproduces:

- native checked and stripped: compilation exit 1,
  `macro 'greet' not exported by ./surface-b/mod.lykn at 2:40`;
- public: compilation and execution exit 0, `Hello, A` then `Other, B`.

Native surface registration reports only newly added global names and dispatch
looks up a global registration by original name. Preserving original name
under one alias repairs S01, but is not distinct module-instance identity.
S02 must disposition module-owned surface implementation identity, cached
and fresh loads, mixed aliases, registration overwrite/isolation and actual
staged consumers. Keep MI-02 and MI-03 open pending that evidence; do not
close Arc01/FS-01 from this S01 acceptance. Do not broaden this into a global
evaluator redesign without the required bounded design and authority.

The attempted direct macro-body helper invocation limitation remains an
original unsupported route recorded by CC. Neither this report nor corrected
visibility fixtures erase it or claim reusable helper execution is proven.
Project examples/guide/Book obligations remain with their owning later gates.

## Evidence preservation

CC receipt archive SHA-256 was independently verified as
`cbe50eaaa694b0030d4d9495dce4c75b143f2a02954bd59ec65869db9b10e066`.
Its stale-binary gate, initial sandbox failures and failed helper-body
fixtures remain untouched. Reviewer scratch harness first failed parsing
because of one surplus closing parenthesis; correction and successful
compilation did not change product source. Bootstrap emitted an existing
unused-binding warning for the decoder; the compiled harness actually
decodes runtime observations and its raw outcomes are retained.

Independent [raw receipts](artifacts/cdc-receipts.tar.gz) exclude dependency
caches and contain exact Lykn inputs/harness, emitted files, full failed and
successful canonical logs, targeted gates, staging/browser/example outcomes,
and reviewed patch. Archive SHA-256:
`45b1cf015eac36b1592aee0cee34c501cf5579c7125bb6dfa748825f292905d1`.

No integration, publishing, release propagation or new slice was performed.
