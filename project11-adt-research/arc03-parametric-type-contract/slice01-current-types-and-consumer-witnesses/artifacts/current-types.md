# What a Lykn type establishes today

2026-12-19. Luna 6 High audited release `746202caef35ea18e27a3a20d7bff6b9fd4a3076`
and Book `33abd0697ae2aba797a30240b2accbb018ab1ee6`. This is the arbiter's
integration of the CC proposal, [Sol's separate checks](../cdc-verification.md)
and the discriminating replays. It incorporates the guide and fixture
corrections from review. The private optimization candidate was excluded.

## Start with a number that becomes a string

[Construct an Alpha](fixtures/mutation.lykn) with the number 17, assign
`"mutated"` to its value, then extract that field in the Alpha arm.
All three routes print `mutated`. The owner and tag survived the write.
The type of the payload changed.

Now pass that object to [a separate module](fixtures/foreign-mutation.lykn)
and return through [a named boundary](fixtures/foreign-consumer.lykn).
The imported function writes a string. Checked native and strict Public
code catch a TypeError on re-entry. Stripped code reads `foreign`. The
constructor checked the original input. Access through the pattern did
not repeat that check. Re-entry supplied an independent check only while
assertions were enabled. This is the reason a future static contract needs
an explicit policy for writes through aliases and foreign calls.

## What each layer knows

| Layer at the release pin | Evidence and limit |
| --- | --- |
| Native analysis | In `crates/lykn-lang/src/analysis/`, `prelude.rs` registers named families with `type_registry.rs`. `mod.rs`, `local_types.rs` and `lexical_owners.rs` track the current unit. `match_subject.rs` distinguishes safe fresh local subjects from unproved uses. `match_check.rs`, `pattern.rs` and `maranget.rs` implement coverage and diagnostics. See the [selected-case control](selected-case-control.md). |
| Runtime representation | In `crates/lykn-lang/src/emitter/`, inspect `forms.rs`, `type_checks.rs` and emitted JS. Owner identity comes from the producer token held under the shared brand key. A fielded case has protected tag and brand but writable, configurable payload. The [two Node cases](fixtures/ambiguous-constructor.lykn) have distinct owners despite sharing a name. |
| Native CLI and TypeScript | In `crates/lykn-cli/src/`, `main.rs`, `compile.rs` and `dist.rs` connect native analysis and emission. `crates/lykn-lang/src/emitter/dts.rs` describes exports. The [producer](fixtures/module-producer.lykn) declares its helper result as `:any`. Its declaration returns `unknown`. The [ESM consumer](fixtures/module-consumer.lykn) prints `alpha:23` via a structural pattern and fallback. The import transports a real value without proving a closed result type. |
| Strict Public Source | `packages/lang/mod.js` calls the reader, expander and writer with strict expansion by default. Inspect `surface-type-context.js`, `surface-helpers.js` and `compiler.js`. Constructor arity is checked. Native match analysis is a separate path. The API does not offer the native assertion-stripping switch. |

An uncalled [wrong-return body](fixtures/wrong-return.lykn) passes native
checking and strict Public compilation. [Calling it](fixtures/wrong-return-call-logged.lykn)
raises a return TypeError in checked native and Public output. Native
stripped output prints 5. The [callback mismatch](fixtures/typed-callback-mismatch.lykn)
likewise compiles, then fails at the callback argument in both checked
routes. Stripped output prints 6. A `:function` check leaves the relationship
between its input and output unspecified. By contrast, [wrong arity](fixtures/wrong-arity.lykn)
is rejected before execution across these routes.

## Reproduce the observations

Use a built release checkout, real Deno 2.9.6, and a fresh writable copy
of [the fixtures](fixtures). Set `config` to the checkout's absolute
`project.json`. Run `lykn build` there first. The CC also ran
`deno test --config project.json -A test/forms/qualified-adt-pattern.test.js test/forms/public-adt-exports.test.js`
with 13 passing tests. For each case, substitute its filename for the
decoder below. Record rejection at the step where it occurs. Never reuse
a previous output after a failed compile.

```sh
lykn check decoder.lykn
lykn compile decoder.lykn -o checked.js
lykn compile decoder.lykn --strip-assertions -o stripped.js
lykn compile ../compile-source.lykn -o emit-public.js
deno run --config "$config" --cached-only --allow-read=. --allow-write=. \
  emit-public.js decoder.lykn public.js
deno run --config "$config" --cached-only checked.js
deno run --config "$config" --cached-only stripped.js
deno run --config "$config" --cached-only public.js
```

Copy [the Public invocation](compile-source.lykn) beside the fixture
directory. For module controls emit the sibling producer to its imported
file name first, e.g. `module-producer.js` or `foreign-mutation.js`.
Keep each route in its own directory. The [decoder](fixtures/decoder.lykn)
assumes a record and distinguishes a missing own property, null, wrong
type and valid string. Output is `rejected:missing`, `rejected:null`,
`rejected:invalid`, `decoded:ok`. It does not attempt the future path
and cause model.

## The three prelude observations

1. The [historical example](fixtures/original-data-types.lykn) comes from
   `57182213:examples/surface/data-types.lykn`. On today's pin, native
   checking and both compile modes reject five missing `:any` fallbacks.
   Public compiles the example, then fails at the first unbound `Some`.
2. The [isolated Arc01 control](fixtures/arc01-prelude.lykn) reaches
   execution. Four names have type `undefined`. Applying `Some` throws
   ReferenceError. Analysis metadata supplies no runtime import.
3. The [release example](fixtures/release-data-types.lykn) declares local
   families. With the actual built consl it prints 14 lines successfully.
   This keeps the example usable while [RP-07](../../../arc06-option-result-and-propagation/ledger.md)
   still owns the optional import and migration proof.

The CC also ran the [original incrementer](fixtures/at01-increment-json.lykn)
with a [real file caller](fixtures/at01-run.lykn). The [input](at01/input.json)
and [output](at01/success.json) preserve distinct key spellings and unusual
keys while incrementing n from 1 to 2. The [malformed input](at01/malformed.json)
gave a SyntaxError cause and left the [sentinel](at01/sentinel.json)
unchanged. The [independent file replay](file-replay.md) covers the
missing-file case and all three output routes separately.
