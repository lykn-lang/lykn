# LFE example inventory and port design

## Source pins

- LFE `develop` at `0aa820e93bb592a821fe0a50b1db7e8926e56b30` in
  `~/lab/lfe/lfe`. `git ls-tree -r --name-only HEAD -- examples/` lists 22
  tracked files, including two extensionless scripts. The table has one row
  per tracked file. [Pinned LFE examples](https://github.com/lfe/lfe/tree/0aa820e93bb592a821fe0a50b1db7e8926e56b30/examples)
- Lykn `641618012a3fe7b9f3d097431be9963ff621d2e6`, a `release/0.6.x`
  source snapshot inspected in task branch `codex/lykn-11-source-module-imports`
  in the managed `lykn-11-source-module-imports/lang` worktree. Read-only examples and
  formatter observations use the binary previously built from that pin.
  `lykn check examples/surface/*.lykn` passed 8/8.
  `lykn fmt --check examples/surface/*.lykn` exited 1 for 8/8.
  The stdout preview of `data-types.lykn` dropped its opening comments and
  split the function head and keyword/value pairs. The current formatter
  uses a hard-coded 80-byte threshold for the single-line rendering.
  [Source formatter at the pin](https://github.com/lykn-lang/lykn/blob/641618012a3fe7b9f3d097431be9963ff621d2e6/crates/lykn-cli/src/formatter.rs)
- [Issue #10](https://github.com/lykn-lang/lykn/issues/10) is open as of
  2026-12-13. It asks for compact layouts, preserved function heads and
  keyword/value pairs, and a configurable width. The formatter slice also
  covers idempotence, source meaning, comments, Unicode and check/write modes.

## Port decisions

Target names below are proposed `.lykn` files relative to
`examples/surface/`. Consolidation records more than one source for an
example. A partial port carries the listed lesson and omits the identified
runtime-specific portions. If checking a portable route at the execution pin
reveals a need for new infrastructure, discard that candidate and record why.

| LFE file | Disposition and proposed Lykn target | Lesson and discriminating result |
| --- | --- | --- |
| `church.lfe` | Port → `church-numerals.lykn` · Arc 01 starter | Curried closures, successor and composition. Decode zero, three and five, and construct 25. Use bounded inputs. |
| `core-macros.lfe` | Port one idea → `short-circuit-macro.lykn` · Arc 01 | Use Lykn's existing local macro and quasiquote to teach short-circuiting, including a skipped branch with an observable effect. Discard Erlang call and receive forms, cons/tuple helpers and the upstream backquote expander. |
| `ets-demo.lfe` | Adapt record queries → `in-memory-record-queries.lykn` · Arc 01 | Keyed objects in a built-in `Map`, selection and projection with ordinary array operations. Check city results and exclusion of painters. Discard ETS ownership, table lifecycle and match-spec machinery. |
| `fizzbuzz.lfe` | Port → `fizzbuzz.lykn` · Arc 01 starter | Typed functions, array mapping, pattern matching on remainders, and validation. Preserve the LFE sample's 3 → Buzz, 5 → Fizz, 15 → FizzBuzz convention and test all three plus an ordinary number. |
| `gps1.lfe` | Adapt → `goal-planning.lykn` · Arc 01, with PAIP provenance | Teach the small precondition/add/delete algorithm with explicit local state and a finite operation set. Check already-satisfied, solved and unsolved goals. Discard process-dictionary state and the Scheme compatibility include. Retain the pinned PAIP and LFE notices identified below. |
| `guessing-game.lfe` | Port → `guessing-game.lykn` · Arc 01 | Show the high/low/correct game with an explicit answer and scripted guesses. A fixed transcript exercises all three branches and keeps the default run deterministic. |
| `guessing-game2.lfe` | Adapt and consolidate → `guessing-game.lykn` · Arc 01 | Use the richer version's record and status transition ideas in the same example, with local tags or an ADT and a pure transition function. Discard the PID-based client/server loop. |
| `http-async.lfe` | Adapt and consolidate → `fetch-sequential-and-concurrent.lykn` · Arc 02 | Use real Fetch and `Promise.all` to issue requests concurrently. Compare ordered response bodies with the sequential variant. Use `data:` URLs for the self-contained run. Discard `plists`, the Erlang mailbox protocol and TLS service startup. |
| `http-sync.lfe` | Adapt and consolidate → `fetch-sequential-and-concurrent.lykn` · Arc 02 | Use sequential `await` with the same fixtures. Explain that Fetch is asynchronous in each variant. The default run demonstrates Fetch and sequencing without a network service. |
| `internal-state.lfe` | Port closure half → `account-transitions.lykn` · Arc 01 | Show immutable account snapshots, deposits and rejected withdrawals. Check that an original snapshot remains unchanged. Use integer cents for this toy lesson. Discard the process-backed variant, and retain the PAIP lineage in provenance. |
| `joes-fav.lfe` | Adapt → `handler-replacement.lykn` · Arc 02 | Teach changing behavior via a first-class handler, using a local closure or cell. Demonstrate behavior before and after installing the new handler. The exact large factorial calculation is covered by the separate CLI lesson. Discard universal-server process semantics. |
| `lfe-eval.lfe` | Discard | A meaningful port requires the LFE evaluation environment, reader/runtime semantics and an interpreter implementation. |
| `messenger-back.lfe` | Adapt and consolidate → `message-channel.lykn` · Arc 02 | Use a real in-process `MessageChannel` across both examples. Check a reply payload and close both ports. Discard arbitrary PID addressing. |
| `messenger.lfe` | Adapt and consolidate → `message-channel.lykn` · Arc 02 | Start with one-way messages, then contrast the reply lesson. Check actual messages in order and ensure the process exits. |
| `mnesia-demo.lfe` | Discard | The lesson is Mnesia tables and transactions. The related record-projection lesson is already covered by the ETS adaptation. |
| `object-via-closure.lfe` | Port → `closure-objects.lykn` · Arc 01 | A fish factory produces methods over private state. Check seeded identity, movement and the original versus updated parent after reproduction. Use explicit display IDs to keep the lesson reproducible. |
| `object-via-process.lfe` | Adapt → `fish-messages.lykn` · Arc 02 | Contrast the closure example with one bounded native message-channel conversation about a fish's state. Show a query, an update and a readback. Discard dynamic child process creation and PID-based method dispatch. |
| `ping-pong.lfe` | Adapt → `message-counter.lykn` · Arc 02 | Show how an event handler owns a ping count and replies with 1, then 2. Use a native port and close the conversation. Discard OTP registration, link/start/stop callbacks and code upgrades. Retain Tim Dysinger's file-specific permission notice where applicable. |
| `ring.lfe` | Adapt → `message-ring.lykn` · Arc 02 | Use a fixed small ring of native ports to teach a finite hop count and forwarding topology. Verify hop order and close all ports. Discard dynamic process spawning and VM halt. |
| `sample-lfe-shellscript` | Port and consolidate → `factorial-cli.lykn` · Arc 01 starter | Use `Deno:args` through `lykn run`, with correct usage for invalid input. Discard the LFE shebang, VM boot flags and installed shell dependency. |
| `sample-lfescript` | Port and consolidate → `factorial-cli.lykn` · Arc 01 starter | One CLI shows argument parsing and bounded exact `BigInt` arithmetic. Check `12! = 479001600`, a large exact result, zero and rejected input. |
| `simple-erl-exercises.lfe` | Port selected parts → `geometry-and-units.lykn` and `collection-folds.lykn` · Arc 01 | Show unit conversion, shape matching, min/max via reduction and deterministic date formatting from an explicit date. Check 0 °C → 32 °F, correct circle circumference, and empty/nonempty collection behavior. Document the circle formula correction. Discard process exercises and current-date dependence. |

LFE's root license is Apache-2.0, and individual examples can have separate
notices or earlier sources. Keep each adapted source's attribution, original
path and revision, and identify meaningful changes. Check individual notices
and prior-source provenance during preparation, especially the PAIP lineage,
the Armstrong example and the MIT-style ping-pong notice. Record an unresolved
provenance disposition before copying affected material. Source links and
copyright comments remain part of the corpus reviewed for formatter behavior.

## Teaching and formatting handoff

Write each source file to teach one idea or a deliberate comparison. Use
surface `func`, typed boundaries, `bind`, `match`, local data and native
host APIs. Keep support logic in the example. Same-file macros use the
existing toolchain. MessageChannel ports are local Web APIs, without any
claims about distributed transport, BEAM mailboxes, supervision or failure
isolation. The Fetch demo uses real Fetch on data URLs and provides no
evidence about HTTP transport or TLS.

| Layout surface | Examples that exercise it |
| --- | --- |
| Compact forms, function heads, and short `:args` / `:returns` / `:body` pairs | FizzBuzz and factorial CLI |
| Nested values and higher-order calls across lines | Church numerals, collection folds and sequential/concurrent Fetch |
| Multi-clause dispatch, typed ADTs or tagged objects, guard and pattern nesting | FizzBuzz, geometry and units, guessing game, and message counter |
| Comments, Unicode, string literals and meaningful line breaks | Geometry and units, factorial CLI usage, and closure or message examples |
| Quasiquote, unquote and splicing | Short-circuit macro |

The hand-formatted examples are expected default-width output after review
with the #10 owner. For each relevant case, save a real formatter preview
from the pinned baseline and compare against the authored file. Keep accepted
source files byte-exact and use scratch copies for formatter write mode.
Give #10 the source revision, path list, case-to-lesson map and exact expected
behavior. Use alternate input layouts in the formatter slice to prove that
real formatting occurs. Issue #10 owns narrower/wider expectations, token
and supported-comment preservation, and repeated-format idempotence. Its
original reproduction remains a targeted fixture alongside the new corpus.

Validate each lesson with the real Lykn CLI, including its documented
`lykn run` inputs and output or message effects. Use offline deterministic
inputs for routine regression checks. The existing `make check` includes the
documentation suite. Record per-example runtime results as separate evidence
because the combined gate and syntax checks do not establish every demo's
observable behavior.

## Prerequisites checked for the later batches

The PAIP upstream source at `9cea73837e439d331fe78d7b585e994c7113aac2`
contains the original goal-planning and closure-account examples and an MIT
license notice. This identifies the upstream lineage needed to prepare the
GPS and account ports. Keep both the PAIP authorship and license notice and
the applicable LFE attribution and notice when authoring those adaptations.
[Pinned goal-planning original](https://github.com/norvig/paip-lisp/blob/9cea73837e439d331fe78d7b585e994c7113aac2/lisp/gps1.lisp)
[Pinned account original](https://github.com/norvig/paip-lisp/blob/9cea73837e439d331fe78d7b585e994c7113aac2/lisp/clos.lisp)
[Pinned license](https://github.com/norvig/paip-lisp/blob/9cea73837e439d331fe78d7b585e994c7113aac2/LICENSE)

On the accepted starter source pin `256a11fa`, the real Lykn CLI and
Deno 2.9.6 ran three scratch examples. A same-file macro using quasiquote
and splicing printed only the selected branch. A native MessageChannel
delivered a message and both ports closed. Real Fetch read a data URL.
The latter two initially reported false unused-binding warnings for
colon receivers. Equivalent native computed-member calls linted clean and
produced the same outputs. These probes establish available primitives,
with final demos and their verification still owing in their respective
batches. The probes added no dependencies or source infrastructure.
