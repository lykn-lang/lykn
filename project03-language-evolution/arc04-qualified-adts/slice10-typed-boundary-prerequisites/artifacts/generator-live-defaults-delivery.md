# Generator defaults and live parameter bindings

Delivery 19 implements the bounded checked generator route from the
[issued assignment](../cc-prompt-iteration19.md). Luna 6 High owned the
native and public compiler paths. The task checkout fast-forwarded to
the independently verified and published
[test-only CI repair](release-generator-cold-ci-repair.md) before committing
the combined implementation. Source candidate
`8c687e5451ed4266f6d2b43f2a329b243912b20c`, tree
`803a3d1f55be8ce3f1128d40a6e9d20943e7893c`, has sole parent
`6f1376bab66552972ce8e4a75d2811f081e75f3d`.

The actual generator still runs defaults at call time and body checks on
first resume. The setup arrow initializes lexical parameter bindings in
source order. Default closures and the original generator body share
those bindings through compiler-owned static get and set accessors.
Bare calls retain their original receiver semantics and member calls
retain the receiver of the selected member. Ordinary JavaScript
parameter initialization remains the oracle in native stripped output.

Rest and discard parameters, typed projection across iteration, owned
body redeclarations, dynamic JS observations, unsupported assignment
patterns and name-sensitive anonymous assignments retain the original
route. The public writer's existing one-element sequence rejection and
the native classifier's existing same-emitted-name rejection are recorded
in the evidence. The public and browser distinct-spelling control
preserved separate bindings for both names.

A supplemental nested-default probe using `do` and `reset!` exposed
an inherited native macro-expansion gap. The published parent emits
unexpanded syntax for that same input and Deno rejects it. The native
checked and stripped candidate reproduce the gap, and the separately
retained public route executes the Source probe. The passing revised
probe uses a named saving function and an explicit sequence to isolate
declaration-order initialization and escaped TDZ behavior. Retain the
macro case under TB-02.

The existing Lykn callable guide's rule about call-time default
evaluation and first-advance body execution was checked directly
against this change. D19 adds compiler lowering for that rule.

## Independent acceptance and publication

Sol 6.1 High independently accepted the exact clean candidate.
The first canonical `make check` passed with 1,338 Rust language
tests, 1,754 JS and Lykn tests with 91 steps, and 486 documentation
tests. All six cold M6 populations, 20 materialization byte
comparisons and ten mirror checks passed. The independent
browser bundle measurement was 75,292 gzip bytes against the
81,920-byte DD-37 limit.

The independent Lykn replay captured 68 Source compile attempts
with two existing native name-collision rejections. Its runtime
matrix recorded 58 successful executions and eight expected control
syntax errors. It also compared 28 checked outputs and exercised 32
native JSON transports through the public writer, with 28 successful
executions and four expected control syntax errors. The full
canonical gate includes the nine-fixture generator transport test
and the two public generator tests with two steps and a fragment
route. The independent escaped mutator observed the same
parameter across writes before, between, and after advances.

GitHub's task ref `codex/adt-typed-boundaries-12` was verified at
`8c687e54` and `release/0.6.x` was verified at `6f1376ba`.
[Accepted task commit](https://github.com/lykn-lang/lykn/commit/8c687e5451ed4266f6d2b43f2a329b243912b20c)

The [release promotion](release-live-defaults-promotion.md) subsequently
published `8c687e54` on `release/0.6.x` after fresh validation.

## Replay evidence

The [replay packet](generator-live-defaults-replay.tar.gz) contains
1686 files with SHA-256
`2e64849edc218a04cecd85b6be81d83ae2562b65348c77b0d4f392c0250cf4d8`.
All files matched byte-for-byte after extraction. Start with
`cdc/review.md` for the independent procedure and classifications.
The packet also contains source and exact build pins, commands and
artifacts, CC observations, and the root release baseline for the
inherited macro gap.
