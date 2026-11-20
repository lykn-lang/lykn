# S07 correction06 independent review

**VERIFIED.** NI-01 through NI-06 on the exact source pin below.

Source `698a6ecea1319e94df70a8cf22434384bf113992`, tree
`bf6ef6419e35a4deb4a0c3c6bfa3d9d95d33c929`, direct parent
`c6baa9899a3ab42670223de0854a1155b2b64dbf`, on
`codex/qualified-adt-core` in
`/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`.
Independent CDC is Sol 6.2 High. CC is Luna 6 High.
Stand-alone evidence directory is
`/private/tmp/lykn-s07-cdc-06.jS0TSz`.

## Source and test scope

I verified the clean source identity, direct ancestry, raw and parsed
contiguous Codex and Billo AI trailers, and a clean scoped `git diff --check`.
Correction06 changes only `crates/lykn-lang/src/emitter/runtime_names.rs`
and `crates/lykn-cli/tests/generated_name_hygiene.rs`.

The production delta splits the former shared catch `rest`/`spread`
branches in collection and executable/default visitation. `spread`
recurses on path child 1 in legacy catch mode, which matches the actual
`emit_expr` through the catch writer and array spread. `rest` keeps
ordinary pattern traversal and shorthand registration, matching
`emit_pattern`. The ordinary default/alias pivot retains its existing
registration and writer role. The exact delta leaves catch producer,
raw writer, public writer, serialized schema, CLI policy, and
non-catch patterns unchanged. The test submits eight independently
named Source inputs through real CLI compilation and Deno execution
and checks exact stdout and empty stderr. Six are byte-identical to the
archived independent/root discriminators and two are retained direct
legacy/ordinary nested controls.

## Independent six-case replay

I copied the release build after exclusive handoff. Its SHA-256 was
`41b6adc2d2288af22e6aee2293cb104684f420b0e6e258cc895c6c0dec6c1717`
at `lykn-698a`. All six fixture SHA-256 values matched the bytes extracted
from planning `95269b7b`; see `logs/fixture-sha256.txt`. For each exact
`NAME`, working directory was this owned evidence directory. Environment
assignments are in `prep.md`.

```sh
./lykn-698a compile "fixtures/NAME.lykn" -o "fixtures/NAME.mjs"
deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt "fixtures/NAME.mjs"
cmp -s "expected/NAME.stdout" "logs/NAME.run.stdout"
```

The actual replay captured and retained separate stdout/stderr bytes and
immediate status for each command. All six compile, Deno and exact
stdout comparison statuses are zero; every runtime stderr is empty.
Emitted modules are alongside fixture inputs.

| Archived input | Exact stdout (escaped newline) | Inspected generated key and reference |
| --- | --- | --- |
| catch-array-spread | `100 8\n` | `"someName": someName__lyknName0`, body free `someName` and local suffix |
| catch-array-rest-control | `100 8\n` | same key and distinct body occurrences |
| root-spread-default | `100 41\n` | `"value": item = someName__lyknName0`, body free `someName` and `item` |
| root-rest-default | `100 41\n` | same key, default local, and body references |
| root-spread-shorthand | `100 8\n` | `someName: someName__lyknName0`, body free `someName` and local suffix |
| root-rest-shorthand | `100 8\n` | same key and distinct body occurrences |

The held c6 evidence is retained in planning
`artifacts/cdc/correction05.md` and its exact fixtures/outputs. On that
candidate the spread explicit case emitted both operands as `someName`
and printed `8 8\n`; the spread default read the foreign storage and
printed `100 100\n`; the spread shorthand emitted an incorrect
`alias` key and exited 1 with a missing suffixed binding. Each held
rest control passed its expected values. The new replay distinguishes
all three corrected behaviors with no changed inputs or inherited logs.

The already-isolated c6 release binary was copied separately to
`before/lykn-c6`, with SHA-256 matching the correction05 record
`d330f8ab16bdb4d5b2bd1a5b8c5a569f0ad6debd28d0cdc6f146fc1bc476f46d`.
I reran all six unchanged fixture files with that binary and the same
offline Deno command, writing `before/NAME.mjs` and separate streams
and statuses under `before/`. The three held spread failures reproduced
exactly. All three rest emitted modules compare byte-for-byte with the
new candidate. All three spread emitted modules differ. No historical
build or source switch occurred.

## Materialized M6 child

Read the actual command, source, generated module, config, stdout/stderr,
status and every comparison under `m6/m6-embedded-*`. Source code
`crates/lykn-cli/tests/macro_dependencies.rs:1000–1172` establishes
a fresh temporary standalone cwd, copied CLI, absent canonical package
fallback, and a cold distinct child XDG. Its recorded materialization
compile exited 0 and generated 16,179 JavaScript bytes. The child
macro runtime resolves Deno 2.9.6 with the explicit warm `DENO_DIR`.
The strict import map resolves `lang/` to the newly materialized
owned XDG package and `browser/` to the fresh workspace package.
The subsequent strict Deno process exited 0 with 78 passed and no
failures, and stderr contains eight ordinary `Check` lines. The
actual argv selects these eight paths:

```text
test/forms/embedded-adt-pattern.test.js
test/forms/surface-type-context.test.js
test/forms/reserved-binding-output.test.js
test/forms/icu-generated-names.test.js
test/forms/public-generated-names.test.js
test/expander/lexical-regions.test.js
test/forms/discard-bindings.test.js
test/forms/remaining-discard-bindings.test.js
```

All 15 files have both comparison fields true; individual file
names and byte counts are collected in `m6-comparisons.txt`.
The test asserts equality to the bytes it reads within the owned
materialized package before the fixture cleans up. This verifies cold
materialization using a warm dependency cache. It does not exercise
a cold Deno network fetch or external publication.

## Runtime identity and retained criterion proof

I independently reran the four native Source inputs from the a170
baseline record on this candidate. Compile and Deno ran with status zero
in every case, with exact stdout and empty runtime stderr: shadow
`1\n` (before: `2\n`), hoist `41\n` (unchanged), foreign
`41 1\n` (before: `1 1\n`), and escaped shadow
`1\n` (before: `2\n`). The sources, statuses, streams and emitted
modules are under `baseline-replay/`.

The fresh candidate's canonical Rust phase exercised the following
named tests and populations. Prior held reports remain historical
evidence. I used their witnesses to interpret what the unchanged
current tests prove.

| Row | Independent disposition | Current and retained evidence |
| --- | --- | --- |
| NI-01 | Verified | Native Source baseline replay plus exact-spelling, escaped shadow, genuinely foreign read, and same-spelling/same-scope diagnostic witnesses from the planner and existing negative suites. |
| NI-02 | Verified | All 22 planner cases pass within the current Rust run, including forward declarations, TDZ failure, defaults, split and coupled parameter/var IDs, catch-var, loop/switch/class, disjoint preferences, deterministic fresh plans and lexical scope. All three newly proven spread modes and paired rest outputs are exact. |
| NI-03 | Verified | Actual native assignment, static and computed property data, shorthand, imported local/remote roles, multiple and live exports, DTS, importer-observed update, private field and labels from the 18 CLI cases and current planner/source suites. New spread shorthand keeps stable public property and suffixed local. |
| NI-04 | Verified | Current structural/opaque bracket tests, contextual quoted and physical compound operand controls, and actual protected-host Source and completed-kernel modes. Protected-host CLI 4/4, source-policy library 18/18. Scoped ambiguity produces the operator-selected diagnostic; physical-preserving and escaped controls execute. This retains the earlier independent quoted, status, host and policy fixture receipts. |
| NI-05 | Verified | The 18-case CLI suite executes real .lykn/.lyk native check/compile, stripped/non-stripped and serialized public consumption. Normal same-source public preflight replay, native package build 6/6, real raw catch boundary and fragment tests, serialized bound and tagged foreign calls/catch controls, existing public backend and M6 strict consumption all pass on this pin. |
| NI-06 | Verified | Exact committed scope, fresh canonical full gate, M6 materialization and strict execution, citations, and gzip passed. Exact status and artifact paths follow. |
| NI-07 | Pending root metadata | Root owns retrospective, BS-07 outcome, LC/QA continuation and guide/API/research routing. No external release or promotion is claimed here. |

## Canonical gates and handback

Working directory for the three Make targets was the source worktree
above. Exact environment settings are in
`/private/tmp/lykn-s07-cdc-06.jS0TSz/prep.md`. Every command wrote
complete combined stdout/stderr directly to its log and its immediate
exit status to the separate status file alongside. One canonical
`make check` included dependency freshness, the release build, all
lint and format checks, and the full test sequence. The Rust phase
included 1,250 language unit tests, 194 CLI unit tests, 18 CLI hygiene
cases, 22 planner cases, both language discard suites (23 and 24),
14 macro dependency tests, native package 6/6, the remaining
workspace integrations and Rust doctests. Focused cases were counted
from this actual Rust run. The corpus passed 1,586 tests with 67
steps, and the one documentation phase passed 482/482.

| Exact command | Absolute log | Exit |
| --- | --- | ---: |
| `make check` | `/private/tmp/lykn-s07-cdc-06.jS0TSz/logs/make-check.log` | 0 |
| `make check-cited-paths` | `/private/tmp/lykn-s07-cdc-06.jS0TSz/logs/check-cited-paths.log` | 0 |
| `make bundle-size-check` | `/private/tmp/lykn-s07-cdc-06.jS0TSz/logs/bundle-size-check.log` | 0 |

The committed-HEAD citation gate covered 64 documents and reconciled
601 historical citations. The gzip gate measured 388,047 raw,
184,990 minified and 50,162 gzip bytes against the unchanged 81,920
budget, with a 27,630-byte DD-37 baseline and +22,532-byte delta. The
normal astring conditional-export warnings and esbuild download line
remain in the log. No independent gate failure, skipped population,
or unknown status arose at this pin. CC's earlier stale-release
attempt and all held version receipts remain separate.

The branch is clean at the exact verified pin after all commands
terminated. The current release binary SHA-256 still matches the
independent copy used for replay. No source, planning or index edit
occurred. Exclusive source/build ownership returned to root. A
repository-ready evidence inventory is
`/private/tmp/lykn-s07-cdc-06.jS0TSz/durable-inventory.md`.

## Root receipt archive

The [command environment](artifacts/cdc/correction06/prep.md), [paired
before and after CLI replays](artifacts/cdc/correction06/correction06-cli-replays.tar.gz),
[full check log](artifacts/cdc/correction06/make-check.log.gz),
[committed-HEAD citations](artifacts/cdc/correction06/check-cited-paths.log.gz),
[bundle measurement](artifacts/cdc/correction06/bundle-size-check.log.gz),
[materialized receipts](artifacts/cdc/correction06/correction06-m6.tar.gz)
and [15 comparison summaries](artifacts/cdc/correction06/m6-comparisons.txt)
are archived here. The three direct command exits are preserved in the
same directory. The [retrospective](cdc-retrospective.md) records the
parent and downstream disposition.

## Closing metadata verdict

On 2026-11-20 Sol 6.2 High independently passed NI-07 at
planning `94750bfa` (tree `a70f3120`) and verified source
`698a6ece` (tree `bf6ef641`). The current prompt records the
operator-authorized sixth pass and earlier holds remain intact.
The CC focused receipts and the independent replay, M6, citation,
size and aggregate archives byte-compare to the owned originals
after decompression where applicable. The retrospective and routing
carry the exact source range into LI-04. The original LC/QA rows
retain their dispositions. BS-08, BS-09 and Project07 retain their
separate criteria. Sol authorized NI-07 and BS-07 closure in the
metadata successor and requested a code-span correction in NI-01.
That correction is included in this close.
