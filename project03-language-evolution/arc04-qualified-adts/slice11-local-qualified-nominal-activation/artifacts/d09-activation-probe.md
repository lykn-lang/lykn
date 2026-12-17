# D09 scratch receipt — local qualified nominal activation

Date: 2026-12-17. Evidence-only probe; no release or promotion claim.

## Intake and readback

- D06 source is exactly `ce45825269290288f3f117d3f568bdff4b4f7753` in the private source worktree, branch `codex/s11-local-qualified-adt`; before and after the experiment its status was clean. `git archive` exported that commit into this new scratch tree. No Git repository was initialized there and no product, Book, planning, branch, ref, or commit was changed.
- Read D09 prompt, S11 plan and ledger, native compiler `AGENTS.md`, the S01 qualified ADT contract, D07 source census, D07 independent preflight, and D06 named-guard receipt. Loaded Rust, JavaScript/Deno, testing, work-verification, and the repository Lykn guidance. No Python, mocks, or replacement compiler logic were used.
- Public Source and browser baselines are the actual canonical modules pinned by the existing preflight helper/config. Native baseline is the real copied D06 CLI at `/private/tmp/lykn-s11-migration/cdc/lykn-d06` (SHA-256 `436c26752278613ed7b85eaffe62da1385fd89af54e40970167a86607304727c`). Deno 2.9.6 was used for runtime/test routes; the official pinned Deno 2.7.7 was used for the bundle measurement.

## Treatment

Only two scratch source hunks differ from D06:

1. `crates/lykn-lang/src/analysis/mod.rs`: inside the existing `strict_source` branch, after qualified call/pattern validation, enumerate top-level source ordinals and call the existing `LocalTypes::activate_private_owner` for each actual owner. Its existing exact-unit and inline-export checks remain in force.
2. `packages/lang/surface-type-context.js`: in the existing sealed `activateQualifiedDeclarations` pass, remove the qualified-request-derived active set and select every emitted owner admitted by `moduleOwners`, still excluding `exportedOwners`. Qualified validation, strict route gating, inline-export exclusions, raw/lax code paths, and fragment APIs were not edited.

This is the intentionally overbroad “all strict top-level private owners” treatment, not a proposed source policy. The actual treatment build succeeded with `cargo build --release -p lykn-cli`; it emitted only the expected unused-method warning for the now-bypassed qualified-use selector. The exact diff is reproducible by comparing these two files with the D06 source worktree.

## D06 controls and treatment observations

- Annotation-only witness `proof/annotation-only.lykn`: native, Public Source, and browser compile/run under D06 all print `accepted` for a plain tagged object. Treatment keeps compile success but each route prints `TypeError`, showing strict annotation-only owners now receive their named runtime guard.
- Qualified private migration witness `proof/migration.lykn`: D06 and treatment print the same six lines on native, Public Source, and browser: `41`, `missing`, `offline`, `foreign`, `Alice`, `42`.
- No-qualified-use `(type Label (Text ...)) (bind Alias Label) (exports Alias)`: D06 native/Public/browser modules fail at evaluation with `ReferenceError: Label is not defined`. Treatment modules load, and importing them reports `Alias` as an object with key `Text`. This is an additional observable namespace-valued ESM export that requires ABI disposition; it is distinct from flat case exports.
- Plain named case exports (`cdc/exports-flat.lykn`): D06 native/Public/browser modules load. Treatment modules fail at ESM instantiation with `SyntaxError: Export 'Accepted' is not defined in module` on all three routes. Existing active-flat D06 controls already fail with that same missing flat export. The valid macro-emitted active-flat control also has the same failure before and after treatment.
- Ordinary function sharing a case spelling remains intact: `exports-ordinary.lykn` and valid macro counterpart `exports-macro-ordinary.lykn` compile and print `ordinary qualified` on native/Public/browser, both before and after treatment. The ordinary `Text` function still supplies the real named export.
- The older `exports-macro.lykn` draft was not used as evidence: it fails under both baselines (native reports unknown exported `Accepted`; Public Source fails macro type parsing). The valid macro active-flat and ordinary controls above were used instead.

Exact outputs and compile/runtime logs are retained under `baseline/` in this directory.

## Existing corpus measurement and mismatch ownership

- `cargo test -p lykn-lang`: **1,358 passed, 2 failed**. The two failures are the intended selector seam: `strict_source_activates_only_exact_private_owners_with_qualified_case_uses` expects an unused local owner inactive; `strict_source_active_owner_uses_binding_reserved_name_rules` expects the legacy type name `package` to remain admissible while inactive. Treatment activates it and reports the JavaScript-reserved binding diagnostic.
- `make test-rust`: builds the scratch release CLI and generated packages. The CLI/Rust targets preceding `contract_predicate_lowering` passed (122 CLI lib, 268 main, plus six integration groups shown in `make-test-rust.log`). That integration target was **14/15**: `builtin_type_boundary_fixture_passes_checked_and_stripped_native_cli` now sees the annotation-only `Box` field and named `Envelope` boundary change instead of the pre-treatment `ReferenceError`/structural fallback. The command stopped at this first failing integration target.
- Full real `make test-suite`: **1,767 passed (95 steps), 26 failed (3 steps), 22s**. Failures fall into these owner groups:
  - Fixture migration of bare local cases: `TailOption` (`tail-try_test.js`); unqualified `Celsius` and `TooHigh` (`ported-surface-examples_test.js`); `Some`, `None`, `Red`, `Circle`, `Rect` (`type_test.js`); `Sample` in discard/raw-formal tests and public-generated-name tests; `Some` in embedded-ADT and runway fixtures; `Entry` in the qualified-guard legacy scope fixture; and `E` in `semantic-roles/adt-unexported-fields.lykn`. The ownerless names no longer bind after their private declarations activate. These are fixture/source migrations, not evidence that the treatment is releasable.
  - Changed annotation/compatibility boundaries: Public/browser `builtin-type-boundaries.test.js` now runs the annotation-only `Box`/`Envelope` path rather than its previous missing-owner/structural result; `qualified-adt-guards.test.js` changes the `Legacy` flat case expectation; `reserved-binding-output.test.js` expects `(type Metadata package)` to throw for an erased flat binding, while treatment no longer creates that case binding.
  - Treatment-wide strict-module activation reaches explicit kernel forms in a strict Source unit: `qualified-adt-pattern.test.js` expected `typeof Label` to remain `undefined` when the only reference is in `kernel:if`, but observed `object`. The actual whole-lax generic analysis test and the Public direct-call test's `strict:false`, kernel escape, `compile` fragment, and `prepareExprExpansionUnit` fragment checks passed. This does not claim that every raw syntax nested in a strict unit is unchanged.
  - Direct owner-selection expectations: Public `surface-type-context.test.js` still expects a declaration-only type to emit a flat case and expects its inactive owner to have no namespace; those assertions no longer hold. Its special-atom test lists owners `true`, `false`, `null`, `this`, and `super`; execution stops at `true`, which now errors as a JavaScript-reserved binding. Only `true` was individually reached there; native tests independently observed the analogous `package` rejection.

The focused Public Source/browser activation file completed **27/30**. It independently passed cold prelude metadata without runtime bindings; strict unregistered PascalCase positional fallback (`Legacy` yields `13`); Public strict-source qualified validation with kernel/lax/fragment branches; prepared fragment isolation; caller-bound fragment exports; root inline exports; and macro-produced inline exports. It failed the three declaration-only-flat, inactive-flat, and first special-atom expectations above. The separate late-Pass-2 failure isolation test passed: after `(type B1Failure ...) (not 1 2)` raises the expected arity diagnostic, the next compilation still produces the structural `B1LateFailure` fallback. The nested successful/failed compile isolation test also passed. The similarly named test that failed stopped earlier at its old `function B1State` emission assertion, before its later isolation checks.

A first `make check` attempt stopped at `check-cited-paths` because this real `git archive` has no `.git`/HEAD; it was not a code test result. `make bundle-size-check` has the same Git-HEAD dependency. To retain the real size observation, the existing `make bundle-size` meter was run on the built treatment with official Deno 2.7.7: **raw 634,923; minified 294,437; gzip 84,303**. This is **2,383 gzip bytes over 81,920** and 59 bytes below the D06 84,362 measurement. The cap was not changed.

## Disposition

This probe demonstrates the intended annotation-only runtime guard, but also confirms that broad activation removes live flat constructor bindings and can break real named case exports. Alias exports become namespace-valued. Bare-usage fixtures require migration, the strict-kernel interaction remains a design seam, and the official browser meter still fails by 2,383 bytes. Activation, precise S12 ABI, and the bundle gate therefore do **not** compose into an accepted bounded compiler follow-up on this evidence. Keep the D06 bridge, resolve the migration/export policy with its owners, and do not promote this scratch treatment.

## Repro commands and limits

The broad native gates were run from this scratch directory with the configured real Deno executable and cache:

```sh
export PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH
export DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno
export CARGO_NET_OFFLINE=true NO_COLOR=1
export CARGO_TARGET_DIR=/private/tmp/lykn-s11-migration/activation-probe/target
export XDG_CACHE_HOME=/private/tmp/lykn-s11-migration/activation-probe/cache
make test-rust
make test-suite
cargo test --manifest-path Cargo.toml -p lykn-lang
```

The focused Public corpus command was `./bin/lykn test test/forms/surface-type-context.test.js`; the full route run is `./bin/lykn test` (through `make test-suite`). The real official-runtime size command was `make bundle-size` with `PATH=/private/tmp/lykn-s11-migration/ci-deno:$PATH`; that target invokes `deno run -A --frozen --config project.json scripts/bundle-size.js`.

Additional non-result attempts are retained honestly: `make check` and `make bundle-size-check` stop because the Git archive has no `.git`/HEAD for their source-citation/baseline lookup; they were not interpreted as code failures. A direct `deno eval` isolation query against `packages/lang/mod.js` with the deliberately minimal Public config could not load `esbuild` from the shared cache; it was discarded. The existing built-package Deno suite then supplied the isolation evidence above. An early ad-hoc native command also used the wrong annotation witness filename and lacked Deno on PATH; all claimed native witness results are from the corrected D06 paths and configured environment. The invalid `exports-macro.lykn` draft is recorded above and excluded from conclusions.
