# Slice 10 scope proposal for two selections from one iterator

## Baseline

The live-binding [replay receipt](release-generator-live-binding-replay.md)
is published on `planning` at `d4eebd78`. A newer planning tip
`079dd108` carries it and opens a separate [D27 typed positional
discard](https://github.com/lykn-lang/lykn/blob/079dd1080c76e6b28492e7198a69e968f32150e4/project03-language-evolution/arc04-qualified-adts/slice10-typed-boundary-prerequisites/cc-prompt-iteration27.md)
increment for ordinary single-clause callables.

[D24](https://github.com/lykn-lang/lykn/blob/b77671278e3f388a8b573e7f1c1af0590fc181d5/project03-language-evolution/arc04-qualified-adts/slice10-typed-boundary-prerequisites/artifacts/generator-iterator-projection-delivery.md),
[D25](https://github.com/lykn-lang/lykn/blob/b77671278e3f388a8b573e7f1c1af0590fc181d5/project03-language-evolution/arc04-qualified-adts/slice10-typed-boundary-prerequisites/artifacts/ordinary-iterator-projection-delivery.md),
and [D26](https://github.com/lykn-lang/lykn/blob/b77671278e3f388a8b573e7f1c1af0590fc181d5/project03-language-evolution/arc04-qualified-adts/slice10-typed-boundary-prerequisites/artifacts/multi-clause-iterator-projection-delivery.md)
already cover a single projected object element inside one array formal
for generators, ordinary callables and winning clauses, respectively.
The accepted D26 source `d7ab04f41c6e3b52706956a65ff3a0fb457fa457`
was verified as promoted to GitHub `release/0.6.x` on 2026-12-16.
The read-only compiler export for this proposal came from that commit,
with `.worktrees/0.6.x` as the designated release home. It was built with
`cargo build --release --locked --offline -p lykn-cli` and isolated Cargo
output. All module evaluations used Deno 2.9.6. The original D24 regression
fixture compiled and executed successfully on native and public. Both
output traces matched byte-for-byte, SHA-256
`af10dc7bd73f4a55433917fecb7c4a729e3326d5c1152f391f88cbabd7d8bc77`.

Duncan selected Luna 6 High for the probe and Sol 6.1 High for independent
review. The delegated draft used an unauthorized inline Python edit.
Root discarded that draft as evidence, authored a fresh
[Lykn-only baseline witness](two-selections-one-iterator-baseline.lykn),
and ran native `lykn compile`, native `--strip-assertions`, and the actual
public `lykn(source)` export. The retained input SHA-256 is
`d1d7b11c191a9476f82ec3c98d8c1c55c8d9dcf29fb0ed3e870ff9c39c90a84a`.
All three compiles and
Deno executions exited zero. Their identical stdout has SHA-256
`9c9410b5bb46177f586a752ff55f515c5c67ba4d29a0875dfb81f2da4902f640`.
The valid case yields `alpha` and `beta`. A string parent on either
side also reaches the body, after both selections and the iterator close.
Inspection explains the same outward failure in the checked routes.
Native omits the projected parent checks. Public checks the unrelated
valid outer `left-parent` and `right-parent` bindings. Sol 6.1 High
independently reviewed the source boundary and recommended increasing
capture count before expanding iterator geometry.

## Proposed increment

Start with a named synchronous `genfunc` whose one top-level array formal
has exactly two projected object elements. Each element has one static,
non-`:any` typed selector with a distinct selector name and a nonempty
flat object of distinct named leaves. Fixed scalar slots and bare elisions
can use the existing rules.
This exercises two independent captures while keeping one iterator and the
existing call-time versus first-resume boundary. Defaults, rest, typed
discards, formal/body overlaps, multiple array formals, nesting, and three
selections stay outside this increment. Proof for the other callable
families can follow with their own timing, dispatch and binding oracles.

The [native recognizer](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/emitter/forms.rs#L6512-L6571)
currently requires one selection, though its preparation loop can build
distinct captures per element.
The [public implementation](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/packages/lang/surface-helpers.js#L581-L646)
stores one alias and uses it for all object elements it encounters.
A future implementation should keep one engine-driven destructuring
assignment. Give each selector occurrence its own capture and setter and
rewrite its guard by origin, keeping the original static property key.
The first two-selection lane should opt in at the named synchronous
generator call sites. Re-check the D27 diff before editing shared helpers.

## Discriminating verification

- Trace one iterator acquisition, distinct left and right getter/leaf reads
  at their respective steps, and closing at call time. Include an elision
  whose result value would throw if read. An unopened `return` preserves
  those setup effects. A valid first resume observes both distinct leaves.
  Keep the original generator's receiver, arity and iterator prototype.
- Use distinct selector names and valid outer bindings with those names.
  Try invalid-left with valid-right, then valid-left with invalid-right.
  Both setups and closing complete before first resume. Each invalid case
  fails on its own captured parent before user code. The reversed controls
  expose a lost or overwritten capture. When both parents are invalid,
  the first position fails first. Keep the existing descendant-before-parent
  guard order per position. A nominal check can also verify that a later
  iterator step changing a getter's result leaves the first capture intact.
- Let a right leaf getter throw after the first selection succeeds. Give
  the iterator a throwing `return` too. Setup should close once and
  preserve the original leaf error object. Include exhaustion and a
  close-only error as controls. The language substrate defines this order
  in [IteratorClose](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-iteratorclose).
- Keep the D24 one-selection case and a held three-selection case as
  adjacent controls. Compare real native checked/stripped, public and
  browser Source, actual native KJSON through the public writer, and cold
  embedded compilation. Require canonical `make check` and existing
  materialization, parity, cold transport and bundle-size gates for
  implementation acceptance.

## Book pairing

On implementation acceptance, add a short runnable Source example to
[Book §21.3](https://github.com/cnbbooks/lykn/blob/28d1e050a36a82c6ee5f4fc3f08737a522fae30d/src/part4/chapter21/3-genfunc.md)
showing iterator consumption during a call and boundary checks on first
advance. Use observable output to distinguish both moments and explain
which form is covered. Validate the example against the accepted compiler
and render the page. The proposal leaves the paired Book work for that
implementation and keeps the existing TB-04 requirement.
