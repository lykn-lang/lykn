# Typed bindings inside do · verification packet

Source task `codex/p03-a14-do-prefix` in `lang/.worktrees/p03-a14-do`.
The starting compiler is `5b895dcd`. Candidate
`64b8b2e859025187076cbbf4c512f459c1f7626c` includes analyzer and tests
at `9c5e45cf`, then the matching embedded analyzer and Guides 00/01.
The Book remains at `9c769baf9405f0ae01360d013f4afa51acae874e`.
Only local commits are in scope. See [replay](replay.md), [manifest](SHA256SUMS)
and the [independent check](independent/README.md).

## Why the old compiler missed it

The direct arm tail already checked an admitted primitive payload at
a typed binding. Earlier expressions in `do` only recorded a simple
untyped alias. The corrected analyzer checks each classified binding
against the current evidence before installing its name. It tracks
aliases and shadowing within the local scope, visits genuine nested
blocks and preserves abrupt completion. The invalidation walk keeps
nested declarations local while updating affected outer facts.
No public API, syntax, runtime representation or profile switch changed.

For the [original input](../acceptance/independent/typed-prefix.lykn),
strict Public and browser now reject `typed bind ':string' found 'number'`.
Native continues to diagnose at 4:48 with assertions enabled or stripped.
A numeric binding followed by its name prints zero. The same check applies
after the captured host value is reconstructed, wrapped in a typed
match result and projected through the nested applied pattern.

## Evidence and corrections

- [Baseline and first candidate](first-pass.tar.gz) include coordinator
  `before/`, `driver/`, `first/` and Luna 6 High CC `cc/` records.
  The initial test needed a workspace build. After building, the new
  assertion failed on the original compiler as required. An intermediate
  alias implementation regressed a mutating guard. A scoped invalidation
  walk restored it. The focused suite then passed 24/24.
- The initial classic run could write modules but lacked permission for
  its result file. The retry added that exact output. The original checker
  compared console stderr including its final newline to an exception
  message. `verify-initial.lykn` and `verify-initial.log` preserve this
  harness discrepancy. The corrected checker includes the terminal newline
  only for the captured classic error. It preserved all genuine failures.
- At `9c5e45cf` the isolated syntax gate hit a sandbox I/O restriction.
  On rerun the cold-cache M6 test detected the tracked embedded copy
  still at the baseline. The first CLI digest was unchanged. Correction 02
  replaced the embedded file exactly, then rebuilt the CLI and rechecked
  the affected documentation. The first example checker attempted a bare
  `set!` and failed compilation. The working Lykn checker uses a cell.
- [Final candidate](candidate.tar.gz) contains the corrected probes,
  logs and outputs. The four expander copies have the same digest in
  `pin.log`. M6 passed individually and inside the full gate.
  The first separate bare-tail invocation ran before copying its helper.
  Its missing-module logs remain under `after/initial-tail`. After copying
  the helper, the inherited defect reproduced unchanged.

| Coordinator replay | Result |
| --- | --- |
| Clean detached `make check` | Passed build, citations, lint, Rust, JS/Lykn (1,888 tests and 121 steps) and 496 documentation tests. The independently built CLI matched the replay CLI byte for byte. |
| 14-source grid, both profiles | Before 156/168 per stage. After 168/168 on both build and dist, including the same 28 classic results. |
| Retained composition and nested results | 276/276 and 72/72 on each stage, including 46 and 12 shared classic rows. Both JSON pairs matched byte for byte, as did 60 generated Public/browser files. |
| Consumer behavior | 11 compile cases, nine audit checks, eight runtime assertions, stripped package and declaration parity passed. Strict typed consumer passed. The write and foreign-owner negatives failed as required with TS2540 and TS2322. |
| Erasure and cost | Repeated the [cost comparison](../acceptance/cost/README.md). All 17 generated helper/output hashes matched. The unused selected frozen case still retains 751 extra minified bytes. |
| Browser | 104,375 gzip bytes on pinned Deno 2.7.7, up 326 from the previous 104,049. Headroom 6,217 bytes under 108 KiB. Browser compiler API and classic executed under Deno. |
| Book and guides | 50 enabled examples passed across eight sections with four explicit skips. All 24 checked/stripped teaching replays passed. CC verified 109 and 52 enabled guide examples (five and four skipped), direct positive/negative controls and the original surface `let` output `126 41`. |

The earlier [HTML and EPUB verification](../acceptance/publication.md)
still covers the unchanged published Book. No new interactive browser
session or hosted release is claimed.

## Scope checks

A same-spelling `bind` that reads itself can raise `ReferenceError`.
The [Arc05 contract](../../../arc05-binding-semantics-and-hygienic-emission/slice07-native-exact-source-binding-emission/cc-prompt.md)
requires that behavior. Surface `let` has separate initializer semantics.
Use a distinct name for a checked value inside `do`.

A sole declaration in a value-returning arm can still produce invalid
JavaScript on Public. [D-2612-BTAL](../../../../backlog/discoveries.md)
reproduces without type parameters, including at the release pin.
It concerns statement-only arm lowering. This repair retains the existing
static rejection of the bad typed tail and executes the corrected
value-bearing block. It does not claim successful emission for a bare
declaration as a result.
