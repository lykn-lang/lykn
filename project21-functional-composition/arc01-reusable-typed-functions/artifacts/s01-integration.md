# Callback expression review across projects

[Arc01](../arc-plan.md) · [S01](../slice01-callback-expression-bodies/slice-plan.md) · [Original matrix](../../artifacts/inventory.md)

## What changed

The small example below used to return undefined. The emitted braces
began a statement block and JavaScript treated `value:` as a label.
A second field could instead trigger a syntax error.

```lisp
(bind wrap (fn (:any value) (obj :value value)))
(console:log (JSON:stringify (wrap 0)))
```

```js
const wrap = value => ({ value: value });
```

The native emitter handles actual blocks first. For one expression, it
remembers the writer position, emits the expression once, and groups the
whole expression when its first emitted character is a left brace. This
also handles a member read such as `() => ({ value: 7 }["value"])`.
The same writer retains invocation, host reference and resolver state.
The difference from the JS backend's grouping around the receiver alone
does not affect the value.

## Lead evidence

Source worktree lang/.worktrees/p21-a01-callbacks on codex/p21-a01-callbacks
based on release/0.6.x c69dbae3. Old CLI SHA-256
`4844f9c6ea9ffc0eae6a8dfed6263f999b2522017eda35e4c2a2fe9169e5a061`.
The original matrix replayed byte for byte. I required these deltas
before running the candidate. Both candidate checkers failed on the old
observations. No changes to the frozen evidence.

| Stripped native case | Original | Required and observed |
| --- | --- | --- |
| object-one | undefined | {"value":42} |
| object-two | SyntaxError | {"a":42,"b":7} |
| collection-folds | SyntaxError | {"range":[-2,9],"single":[7,7],"empty":null,"date":"240207"} |

Across 36 programs × 4 routes there were 42 rejections, 31 runtime
failures and 71 completions. All 141 other matrix rows were unchanged.
The matrix includes negative and unresolved cases. A matching row
indicates the expected observation for S01, without declaring every
underlying behavior correct.

I replayed three additional cases from [D-2612-AROB](../../../backlog/discoveries.md#d-2612-arob--native-zero-argument-fn-object-body-emits-invalid-arrow-syntax).

- Project09's original callback excerpt with a local window stand-in
  and output statement. No browser graph or HTTP service is implied.
- Project03 Arc10's unchanged typed-arrow-object.lykn in a map.
- Arc20's one-field callback with 0 as a falsy runtime control.

All six native baseline observations failed semantically or syntactically.
The other six succeeded. All twelve candidate runs matched exact output.
CDC's contextual fixture was also replayed by the lead on all four paths.
The same twelve fields included nested async results, a computed member,
logical and conditional bodies, a single effect and ordinary value 5.
Public and browser compiler entries ran under Deno 2.9.6. No DOM claim.

## Replay from the source root

Use the original Project21 extraction in target/fp-inventory, built
workspace packages and matching release CLI staged at bin/lykn.
Extract the S01 packet in target/p21-lead, separate from that inventory.
The following commands regenerate observations and check them.

```text
deno run --config project.json --cached-only --allow-read --allow-write=target/fp-inventory --allow-run=deno,bin/lykn target/fp-inventory/observe.js
deno run --no-config --cached-only --allow-read=target/fp-inventory --allow-write=target/fp-inventory/s01-matrix.txt target/p21-lead/check-s01.js
cmp target/fp-inventory/s01-matrix.txt target/p21-lead/s01-matrix.txt
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/history --allow-run=deno,bin/lykn target/p21-lead/history.js
deno run --no-config --cached-only --allow-read=target/p21-lead/history target/p21-lead/check-history.js
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/contexts --allow-run=deno,target/release/lykn target/p21-lead/contexts-observe.js
```

For captured replay, copy the packet's observations.json into
target/fp-inventory before running check-s01.js. Run check-history.js
against the extracted history directory. The Lykn observer and checks
also have generated output for reproducibility. Compilation emitted
unused-binding warnings for some references inside loops. The old
observations and negative logs are included.

## Committed verification

Source `f388e1494be9c30079b9d1a3f6e1eda2deccc0ed`, four files on
codex/p21-a01-callbacks. [Packet](s01-integration.tar.gz) SHA-256
`8e62d29a3727ec0d01296daad784392101cdce82567da12b317bbdebebc7a5e2`.
After extraction the matrix, observations, final full log, historical
and contextual inputs and outputs and initial run directory matched.

The preliminary binary e6d9e43c was superseded after formatting and
test edits. I repeated the four-route and historical runs with the final
CLI `2ea43e8b02bd09e94edb8ab81671132a8ebc8c4f385412ec89d665d109e86ada`.
Matrix and context results matched. The first integrated check passed
but overlapped the correction of a Lykn nested test. Only the final
committed run counts. All four source hashes matched final-s01.sha256.
The earlier formatting diff, test-order deviation and process-permission
failures are retained here or in the [slice record](../slice01-callback-expression-bodies/artifacts/cc-execution.md).

- Full `make check` passed. 2,447 Rust tests across 70 summaries,
  zero ignored or filtered. 1,969 suite tests with 121 steps and
  501 documentation tests passed. The subprocess-enabled library
  control passed all 1,490 tests. Do not add it to the full totals.
- `make check-cited-paths` passed after commit, 66 documents and 601
  historical citations. The dependency check reported available updates.
- Pinned Deno 2.7.7 DD-37 measurement at the unchanged browser source
  was 114,627 gzip bytes of 114,688. No public API, annotation,
  declaration output, syntax, library or browser source change.
  No packaging step applies. Later slices retain their own delivery gates.
- Readability review by the lead supports the small single-writer change.
  No new author-facing idiom was introduced. Duncan's review of future
  composition examples and project acceptance remain separate.
