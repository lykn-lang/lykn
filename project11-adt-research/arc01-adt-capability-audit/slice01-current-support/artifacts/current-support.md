# Lykn ADTs on 0.6.x

## Scope and pins

| Input | Audited copy and revision |
| --- | --- |
| Guides and compiler | `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch `release/0.6.x`, `904b13a5a8564793f2c248461407a534db5e0a64`. Tests used a clean archive of this commit. |
| Lykn Book | `/Users/oubiwann/lab/lykn/book`, branch `main`, `c76ab7102edd63fbdada648d5b9f1687f030c7dd`. |
| Planning inventory | `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch `planning`, `971379bbf3a9d2ad94edda10797caf2ccd5a46de`. |
| Executable routes | Native `lykn check` / `lykn compile`, Rust 1.97.0 offline locked build, and the public `packages/lang/mod.js::lykn(source)` from the same release tree. Deno 2.9.6 executed both emitted JavaScript forms. |
| Tool identities | Native debug CLI SHA-256 `d4e507cbb1cffed8feb6ca70e538f8cf0c9cf77c8e8fd11e0d76858f728c54e2`. Deno SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. |

A focused first pass. It reads the ADT, pattern, annotation, error-handling,
module, object and compiler passages identified across both documentation
trees. Native and public tests below are fresh. Staged and browser evidence
is carried at its original pin. The current Book doctest suite, embedded
compiler, full release test gate and broad compiler/package matrix were
outside this initial run. Source and Book remained read-only.

## Capability assessment

| Dimension | What developers have today | Assessment |
| --- | --- | --- |
| Data declaration | `type` defines a sum of constructors. Each field-bearing case is a named product returned as a JS object with a string `tag`. Payload types are annotated, zero-field cases are constants, and user-defined constructors are ordinary values. Default primitive payload guards check at construction. Stripping assertions removes that check. | Useful for local models and readable JavaScript. A one-case type is a tagged record. |
| Elimination and ergonomics | `match` destructures local named fields, supports literals and nested ADT/structural patterns and guards, and can produce values or run statements. The registered field tests verify order and controlled getter reads. `if-let` and `when-let` cover a one-pattern projection. | Good local ergonomics and JS interop. Reused pinned corpus fixture passed on both routes, including nested, zero-field, falsy and guard cases. |
| Exhaustiveness and redundancy | The native analyzer runs a Maranget-style matrix check for direct top-level matches, excludes guarded arms from totality and emits unreachable warnings. Checked nested-position coverage differs from that rule. The public tested top-level and function-context cases reach a generated runtime fallback. | Partial static assurance. A direct-body native guard diagnostic also reports a reachable fallback as unreachable. |
| Payload types and membership | Primitive field guards work in the default route. Named user-type checks accept non-null tagged objects, including unrelated variants. Ordinary objects can also participate in ADT dispatch by matching the tag and field shape. | Runtime contracts plus structural dispatch. Nominal membership and compiler-propagated branch types are separate guarantees to establish. |
| Modules | Inline exported constructors and matches inside their owner work. Native declarations for the exported `Price` witness are a discriminated union plus constructor signatures. An imported runtime constructor works as a value, while native match lowering lacks its field binding and the public fallback projects positionally. | Suitable today behind owner-module operations. Imported constructor metadata, typed consumer matching and staged declarations require dedicated verification and delivery. |
| Runtime and library | No mandatory ADT runtime is needed. Prelude fixtures establish recognition of Option/Result patterns separately from runtime availability. I found no shipped first-party Option/Result module or general ADT utility package in the audited source package and library inventories. | Developers can define their own local types and operations. A canonical optional composition API is a product gap. |
| Generic and advanced types | The guides explicitly defer parametric types and use `:any` for flexible payloads. Historical decisions defer occurrence typing. No current documented or verified GADT, abstract/opaque ADT constructor contract, or generic derivation API. | Prioritize payload type relationships and source-module guarantees. Advanced features vary by application and have separate design costs. |

Native sources for these distinctions include
`crates/lykn-lang/src/analysis/{mod,match_check,maranget,prelude,type_registry,local_types,lexical_owners}.rs`,
`crates/lykn-lang/src/emitter/{type_checks,dts}.rs`, and
`crates/lykn-cli/src/compile.rs` at the pinned release. The public route
is `packages/lang/{mod,surface-type-context,surface-helpers}.js`. Its
unregistered-constructor fallback is explicitly preserved in the previous
repair record. [Project03 Arc04 S02](../../../../project03-language-evolution/arc04-qualified-adts/slice02-existing-adt-correctness/closing-report.md)

## Guide and Book reconciliation

| Teaching surface | Current disposition |
| --- | --- |
| Guide 00 Types & Pattern Matching, lines 525–625 | Local tagged construction, zero-field constants and runtime fallthrough describe the observed shape. Its prelude text describes names in the type registry. Its label “exhaustive” needs a clear compiler-route and position qualification for readers. |
| Guides 01 ID-30, 02 error-return variants, 03 error dispatch and 05 IDs 03/04/18/24/25 | The modeling and runtime field-check examples are valuable. Statements that new variants force updates to every match overstate the probed behavior. Guide 05 itself describes a generated runtime throw. Guide 05 ID-19 explicitly postpones parametric types. |
| Guide 05 ID-21 and Book Chapter 10 §2 | The guide's local Option example calls a zero-field value as `(None)`. Constructor prose and the zero-form corpus control support the bare constant spelling. The existing Project03 backlog records this as NE-D02. The Book's field checks and zero-field representation agree with the bounded probes. |
| Book Chapter 10 §§3–7 and Chapters 2, 9 and 33 | Local matching, guard fallback and nesting have runtime evidence. The unconditional compile-time coverage claim and the implication that the matrix algorithm runs on every match fail the position/route controls. The Book's short description of expression lowering also needs reconciliation with the Guide 00 position distinctions before editing. |
| Book Chapter 10 §8 and examples that rely on it | The Book promises automatic `lykn/core` runtime imports. A no-declaration source emitted bare names in both compilers. Pattern metadata does not create constructor values. The Chapter 13 worked example explicitly declares its Option. |
| Book Chapter 13 §5–6 and Part 4 Chapter 18 §6 | The distinction between JS nullish threading and ADT patterns is useful. Conditions, plain-object shape and closed ADT membership need to be taught as separate guarantees. |

Guide paths are `docs/guides/00-lykn-surface-forms.md`,
`01-core-idioms.md`, `02-api-design.md`, `03-error-handling.md`,
`05-type-discipline.md` and `09-anti-patterns.md` in the pinned release.
The Book's central chapter is `src/part2/chapter10/`, especially
`2-type.md`, `3-match.md`, `4-guards.md`, `5-structural.md`,
`6-match-expression.md`, `7-exhaustiveness.md` and `8-option-result.md`.
The related sections are `src/part1/chapter2/3-the-surface.md`,
`src/part2/chapter9/6-match-preview.md`, `src/part3/chapter13/5-nil-safe.md`,
`src/part3/chapter13/6-if-let.md`, `src/part4/chapter18/6-obj-vs-type.md`
and `src/part7/chapter33/{4-three-phases,5-maranget}.md`.

## Executed witness results

All compile and runtime success cells exit 0. All named compile rejections and
runtime exceptions exit 1. Fixture facts and diagnostic severity are
observations. Priorities below are proposed routing judgments.

| Witness | Native | Public | Inference |
| --- | --- | --- | --- |
| `local` | `42 0` from the local constructors and `17` from a same-tag plain object | Same | Local sum and field matching works. Dispatch admits structurally matching objects. |
| Existing `adt-pattern-correctness` | Same full output as public, including nested field value 7, guarded fallback, zero-field constants and getter trace. Exit 0 with existing warnings. | Equal full runtime output | Earlier nested/zero repairs are present for the committed fixture. |
| Existing `adt-exported-fields` / `adt-unexported-fields` | Both print `[42,["getter-text",29],["a","b"],"guard-fallback"]` | Same | The original #9 owner-local boundary still works after the Arc07 pin. |
| `top-incomplete` | Check and compile reject missing `Point` | Compile succeeds. Runtime throws `match: no matching pattern`. | The public compile path does not provide the tested native diagnostic. |
| `return-incomplete` | Check and compile succeed. Runtime throws `match: no matching pattern`. | Same compile and runtime split | Moving the incomplete match into a named function changes the native guarantee. |
| `guarded-fallback` | Warns `unreachable match clause` at the unguarded arm. Runtime prints `fallback 0`. | Compile succeeds and prints `fallback 0`. | Native usefulness includes guarded prior rows, producing a false warning. Exhaustiveness itself filters out guarded rows. |
| `prelude` | Compile succeeds. Four `undefined` type results, then `ReferenceError: Some is not defined`. | Same | Registry recognition and runtime binding availability differ. |
| `invalid-field` | Default compile succeeds, runtime TypeError. With `--strip-assertions`, runtime returns a tagged object containing the string. | Default compile succeeds, runtime TypeError | Primitive payload guards are run-time checks on the tested routes. |
| `user-annotation` | `Stop Other` for a different declared family and a plain tagged object passed into `:Shape`. | Same | Current annotation is not a closed membership check. Confirms existing NE-T02 at this release. |
| `cross-owner` + `cross-consumer` | ESM producer exports real constructors and generated union declarations. Consumer compiles, then `ReferenceError: value is not defined`. | Same native producer, public consumer returns `42` using `Object.values(...)[1]`. | Runtime import passes, while typed constructor/field metadata is missing. |
| `cross-reordered` | Native baseline above already misses the field binding. This variant was not rerun natively. | Prints `42` for the constructor and `Dollar` for `{amount: 42, tag: "Dollar"}`. | The public compatibility path depends on property order when fields are unregistered. This is a boundary witness, not a new regression claim. |

## Initial findings and owners

1. **Correctness-grade documentation mismatch.** The prelude claim teaches
   code that compiles and fails immediately. Decide whether to correct the
   text to explicitly declared values now and whether a future optional
   package would provide equivalent convenience. The Book and guide owners
   need concrete example checks. DD-17's historical design is context.
2. **Correctness-grade coverage gap.** The top-level/function and
   native/public boundaries determine whether adding a variant fails at
   compile time. The compiler audit should enumerate positions and preserve
   diagnostics. Project03 owns the compiler contract. The guarded reachability
   false positive is a separately reproducible warning defect.
3. **Correctness-grade module and membership limitation.** Imported runtime
   values, typed matches and nominal checks need their own guarantees.
   Existing Project03 Arc04/06 work already owns these. The audit supplies
   current release examples and documentation boundaries.
4. **API/product gap.** The statement “no runtime library required” is
   compatible with optional helpers. The audit found local patterns and
   type-registry metadata, with no shipped comparable Option/Result API in
   the inventoried packages. The [comparison](language-comparison.md) gives
   a small candidate set and composition gates.

## Reproduce

Copy [fixtures](fixtures/) into `cases/` of a new scratch root. Materialize
the pinned release tree under `source/` using the repository archive. With
Rust 1.97.0, compile the actual CLI. Use Deno 2.9.6 and a scratch Deno cache
containing the project's locked dependencies for the public route. Keep
generated outputs under `target/`.

```sh
mkdir -p target/probes
cargo +1.97.0 build --manifest-path source/Cargo.toml --offline --locked -p lykn-cli --bin lykn
source/target/debug/lykn compile cases/public-compile.lykn -o target/probes/public-compile.js
source/target/debug/lykn check cases/return-incomplete.lykn
source/target/debug/lykn compile cases/return-incomplete.lykn -o target/probes/return-incomplete.js
deno run --no-config target/probes/return-incomplete.js
deno run --cached-only --config source/project.json --allow-read=cases --allow-write=target/probes target/probes/public-compile.js cases/return-incomplete.lykn target/probes/public-return-incomplete.js
deno run --no-config target/probes/public-return-incomplete.js
```

Replace the input/output basenames with other cases. Compile
`cross-owner.lykn` natively to `target/probes/cross-owner.js` before running
either consumer. Use the release's `test/fixtures/semantic-roles/` for the
three existing fixtures and scope Deno read permission to that directory when
calling the driver on those inputs. Assert each expected exit and text
separately, including the diagnostic cases. The public driver is written in
Lykn, compiled with the real CLI and calls the pinned public compiler. The
current local scratch run is under `/private/tmp/lykn-adt-audit.l4HMfp`;
that directory is disposable. The tracked witness sources and commands are
the durable reproduction inputs.
