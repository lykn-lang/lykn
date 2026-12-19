# Iteration 06 execution record

2026-12-19. Luna 6 High ran the [assignment](../cc-prompt-iteration06.md)
on [the composed pair](release-composition.md). This is the arbiter's
summary of that execution, distinct from [the Sol replay](composition-review.md).
The CC read the plan and ledger at v1.8, build policy and earlier receipts,
both repositories' instructions, frozen fixtures and applicable collaboration,
verification, testing, Rust, Lykn and CLI guidance.

## Dead and live code

For each [bundle workspace](bundle-removal-fixtures/README.md) and the
[shared shadow workspace](host-capture-fixtures/README.md), build the
release default, candidate default and candidate opt-in in separate outputs.
All 12 builds passed. Comparing the two ordinary trees for each workspace
found identical JavaScript and declarations. Across 11 entries, two modes
(release default and candidate opt-in) and two output forms (readable and
minified), 44 esbuild bundles built and executed in Deno. Sizes below
are individual minified ESM outputs in bytes, independent of the browser cap.

| Entry | Release ordinary | Composed opt-in |
| --- | ---: | ---: |
| Dead public alias | 517 | 71 |
| Dead public shadow | 582 | 118 |
| Dead private alias | 494 | 71 |
| Dead private shadow | 558 | 118 |
| Shared live consumer | 1,659 | 1,277 |
| Shared shadow live consumer | 2,679 | 1,781 |

The private dead cases regained byte-identical ordinary bundles with
`--ignore-annotations`. The helper contributed zero bytes to dead shadow
output. Live unshadowed and shadowed consumers retained the needed
`Number.isNaN` and `Array.isArray` reads respectively. The independent
replay separately compared the two *candidate* modes and direct ESM.

## Runtime controls

For release and candidate, compile the runtime workspace's `tdz`, `getter`
and `guard` inputs with and without `--strip-assertions`. The CC retained
12 outputs and 11 separate run receipts after correcting a missing log
directory. The arbiter compared the remaining candidate checked TDZ JS
with release and ran it directly. Both the JS and trace matched exactly,
including `tdz ReferenceError 0` followed by `after hello argument`.

Checked getters preserved field reads and caught the original throwing
sentinel. Stripping removed the field checks. The invalid argument logged
before the checked TypeError. The stripped call ran without a guard.
The known bundled TDZ difference persists in both modes.

## Conservative output

Use the [host-support proof](host-support-proof.md) drivers for the alias,
shadow and no-owner producers. The actual CLI browser IIFE digest was
`c1e25725af004452bac37452d46bcf26f41a529c9f810678b339f8fbed750f8b`.
Public Source, that IIFE and the JS writer reading native kernel JSON gave
18 successful observations across the three producers and stock/throwing
host states. Only the shadow producer read the observed slot eagerly,
before source execution, catching the same sentinel on failure. No route
emitted a purity hint. Fresh-cache CLI JS and kernel JSON compilation
preserved conservative output and the alias JS printed its producer effect.
The canonical cold embedded test covers actual embedded materialization.

The following focused checks passed after building the workspace.

```sh
deno test --config project.json -A test/forms/public-adt-exports.test.js \
  test/forms/surface-type-context.test.js test/forms/qualified-adt-pattern.test.js
cargo test -p lykn-lang stable_host_writer_marks_only_authenticated_activated_initializers
cargo test -p lykn-lang ordinary_kernel_json_and_recycled_plain_ir_have_no_native_hints
```

The Deno run passed 43 tests. Each Rust filter passed one test. These
counts overlap the broader gates. The full Public optimization and
adversarial inventory remain outside this checkpoint. Initial browser and
driver invocations lacked Deno on PATH and built workspace imports
respectively. Both passed after the missing prerequisites were supplied.

## Cold macro follow-up

The arbiter separately exercised the embedded compiler. A fresh Deno
cache alone cannot show that a macro subprocess materialized its compiler.
Copy the verified candidate CLI and the Chapter 33 producer and consumer
to a fresh directory outside the repository. Prepend the following three
lines to the Lykn producer input in that scratch directory.

```lisp
(macro declare-owner () `(type MacroOwner None Some))
(declare-owner)
(console:log (= MacroOwner:None MacroOwner:None))
```

```sh
export XDG_CACHE_HOME="$PWD/fresh-cache"
test ! -e "$XDG_CACHE_HOME"
./lykn compile producer.lykn -o producer.js
./lykn compile consumer.lykn -o consumer.js
deno run --no-config --cached-only consumer.js
```

With the pinned Deno dependency cache available, the standalone compiler
materialized `lykn/embedded/0.6.0-compiler-split/packages/lang` under the
new XDG root. Its `compiler-private-atoms.js`, `compiler.js` and
`expander-core.js` compared byte-for-byte equal to the candidate sources.
Ordinary producer output contained no purity marker. The consumer printed
`true` followed by the three original lines. The canonical suite separately
passed `m6_embedded_compiler_payload_matches_canonical_and_runs_from_cold_cache`
and `stable_host_application_compiles_macro_adts_and_preserves_real_deno_trace`.
This does not activate a Public optimization mode.
