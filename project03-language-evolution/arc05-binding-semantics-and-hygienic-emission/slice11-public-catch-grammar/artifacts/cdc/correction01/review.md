# S11 correction 01 independent verification

Reviewed branch `codex/qualified-adt-core` at
`8898b5ee1f58e5a7166ea4f264e38a5e2e5e85bf`, tree
`970b63da2bf7f661bd0a7ccb08a4d4b496ffa2a3`. The worktree was clean
at review and handback. The correction changes six files with both expected
co-author trailers and a clean cumulative diff check. Source and build
ownership returned to root after terminal tests. The review made no
tracked changes.

## Independent hold

**CG-02 remains open.** Whole public Source leaves executable catch default
RHS and computed-key expressions unexpanded. The opening and candidate whole
Source compilers emit an assignment for a pure Source equality using literal
operands. Candidate protected-host validation also now rejects an admitted
Source equality that the opening public entrance compiled and native compiled
correctly. The existing top-level equality still prints `true` in all pins
and the actual candidate browser IIFE.

| Case | Opening whole Source | Held and final whole Source | Native/fragment |
| --- | --- | --- | --- |
| Equality of two reads in a catch default RHS | Compile 0, emits JS assignment. Compile only | Compile 1, protected-slot diagnostic | Emits strict equality. Native prints `true` and all three fragments emit the same comparison |
| Literal equality in a catch default RHS | Compile 0, child syntax error | Same, including actual candidate browser IIFE | All three fragments print `true` |
| Literal equality in a catch computed key | Compile 0, child syntax error | Same, including actual candidate browser IIFE | Native and all three fragments print `8` |

The protected-looking replay was compile-only at public entrances capable of
emitting a write. No free-host write was executed. Its native module was first
inspected and emitted strict comparison, then safely executed. The two pure
cases yield syntax errors on the incorrect public route without host writes.

In `packages/lang/expander-core.js:949`, Statement and DirectStatement
select `expandTryStatement`; line 1181 passes the catch pattern through
as `catcher.values[1]` and expands only the body. This skips the two real
expression slots. Public `expandExpr` enters with Legacy use at line 1890.
That path expands both slots in the independent fragment witnesses. Browser
whole Source reproduces the Statement-route behavior. Preserve the raw kernel
assignment policy and legacy binder dispatch while expanding the two exact
Source writer positions. The missing Source expansion predates correction 01.
The new case that loses admission first does so on the held S11 pin, where
the guard starts seeing the unexpanded Source assignment.

## Passed evidence

- CG-01. Opening native CLI emitted all six archived JSON inputs byte for
  byte. Opening public JSON rejected the three rest inputs with the 3/4/3
  element errors and ran the three spread controls. The final compiler ran all
  six with rest and spread each producing `100 8`, `100 41`, `100 8`.
- CG-02 controls. Separate Git archives of the opening, held and final public
  packages reproduced the held scalar failures and corrected outputs. Final
  rest, default and alias scalars run as `[8]`, `8` and `8`. The actual
  ordinary array hole still runs as `9` and emits an elision. Source direct
  and nested discards, legacy marker pairs, nested rest beneath spread,
  computed-key/default calls and shared bound-head dispatch retained their
  expected results. Final local assignment controls print `0` and `7 7`;
  both original free-write controls failed compile only with the protected
  slot diagnostic.
- CG-03 evidence. Actual `lykn build --browser` from a committed candidate
  archive produced fresh minified and development IIFEs. The minified IIFE
  ran all 14 planned Source replay cases and recovered from a malformed catch
  with byte-identical clean output and `[4,5]`. Whole and fragment recovery
  at all three pins behaved identically, with caller syntax unchanged in
  whole. The separate cold release CLI materialization from a standalone
  cwd ran the six JSON and eight original whole Source cases and reproduced
  the new whole Source equality failure. All 15 selected canonical,
  embedded and materialized files were byte-identical in both the targeted
  M6 and independent standalone checks.
- CG-04 evidence. `deno test --config project.json -A test/forms/discard-bindings.test.js`
  passed 12 tests and 6 steps. `make check` exited 0 with 1,591 corpus cases
  and 73 steps plus 482 docs cases. The targeted M6 Rust test passed; its
  actual offline Deno child exited 0 with 83 cases and 6 steps and 15 byte
  receipts. `make check-cited-paths` exited 0 with 64 documents and 601
  historical citations. `make bundle-size-check` exited 0 at 50,669 of
  81,920 gzip bytes. The browser build retains the existing astring export
  condition warning.
- CG-05. Hold overall. Root owns the retrospective, correction 02 and
  disposition before S08. Passing control and delivery evidence stays attached
  to this exact candidate.

## Replay receipts

Private scratch is `/private/tmp/lykn-s11-correction01-cdc.sBFcMjrp`. The setup used Deno 2.9.6, explicit
`DENO_DIR=/Users/oubiwann/Library/Caches/deno`, and scratch-owned
`TMPDIR`, `XDG_CACHE_HOME`, and `NPM_CONFIG_CACHE`. The opening binary
and browser artifacts are hashed in `logs/replay-shasums.txt`.
The archived Lykn launchers were compared to the tracked S08 archive and
compiled again using the copied opening native CLI. The two additional
compile-only helpers were authored in Lykn. No Python or Node research
scripts ran.

`logs/` records immediate statuses, stdout and stderr from each matrix,
the full and targeted gates, the native outputs and the browser runs.
`fixtures/` holds exact inputs. `m6/` includes native and public child
commands, outputs, statuses, generated JS, import map and byte receipts.
The retained original compile-only inputs and helper are in
`after/controls/`. The generated programs for safe fixture comparisons are
in the corresponding `out` directories.

Contributor command shapes used for the replay:

```sh
./lykn-698a compile fixtures/CASE.lykn --kernel-json
deno run --cached-only --no-prompt --config PIN/public.json --allow-read --allow-write=OUTPUT --allow-run=DENO probe.mjs ROUTE FIXTURES OUTPUT BUNDLE CASES...
deno run --cached-only --no-prompt --config PIN/public.json --allow-read lifecycle.mjs ROUTE BUNDLE BAD
deno run --cached-only --no-prompt --config PIN/public.json --allow-read COMPILE_ONLY_HELPER FIXTURE
./lykn build --browser
deno test --config project.json -A test/forms/discard-bindings.test.js
make check
LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR=EVIDENCE cargo test -p lykn-cli --test macro_dependencies m6_embedded_compiler_payload_matches_canonical_and_runs_from_cold_cache -- --exact --nocapture
make check-cited-paths
make bundle-size-check
```
