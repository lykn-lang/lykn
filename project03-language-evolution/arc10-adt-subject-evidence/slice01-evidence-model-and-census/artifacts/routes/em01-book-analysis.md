# Arc10 S01 route CC — EM-01 and Book lesson analysis

## Intake and pins

- S01 slice prompt/plan/ledger and Arc10 plan read from the canonical planning worktree. The governing Project11 contract is `project11-adt-research/artifacts/exhaustiveness-contract.md`; the originating witness is `project11-adt-research/arc03-parametric-type-contract/slice01-current-types-and-consumer-witnesses/artifacts/selected-case-control.md`. Project03 S25/S26 receipts were used as control provenance.
- Release source worktree: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, clean at `746202caef35ea18e27a3a20d7bff6b9fd4a3076`. Copied CLI reports `lykn 0.6.0`, SHA256 `9fb491ddf1fce24d1b918733284d8d7154d08668b19591f9789d1923dd8f6f1d`. Copied Deno reports `2.9.6`, SHA256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. All work and outputs are in `/private/tmp/lykn-p03-a10.ibqxv6jL/routes/replay/clean/`; runtime invocations used copied release config and `--cached-only`.
- Book source was read directly from `/Users/oubiwann/lab/lykn/book` at `33abd0697ae2aba797a30240b2accbb018ab1ee6` (exact commit available locally). Relevant paths: `src/part2/chapter10/3-match.md`, `4-guards.md`, `6-match-expression.md`, `7-exhaustiveness.md`, `8-option-result.md`, and `src/part1/chapter2/3-the-surface.md`.
- Also inspected pinned source `docs/guides/05-type-discipline.md` and its relevant ADT/match entries. The guide says coverage is for fresh, proved local ADTs and direct simple `:any` parameters require an unguarded fallback; this matches the release behavior below.

## EM-01 replay

Fixtures are source-only files under `replay/clean/fixtures/`. `Choice` has two fielded variants, `Alpha` and `Beta`; incomplete inputs select `Beta` and contain only the `Alpha` arm. `alias` adds a second immutable value alias after the first binding.

| Subject / arms | Native `check` | Native `compile` and `--strip-assertions` | Strict Public Source (`lykn(source)`) | Runtime of accepted output | Native `.d.ts` |
|---|---|---|---|---|---|
| Fresh `Choice:Beta 17`, Alpha-only | Reject, missing `(Beta _)` at 2:14 | Both reject with the same missing case | Compiles with no coverage diagnostic | Defensive `match: no matching pattern` | No successful native declaration output |
| One immutable binding to `Choice:Beta 17`, Alpha-only | Accept | Both accept | Compiles with no coverage diagnostic | Native checked, native stripped, and Public each throw `match: no matching pattern` | Contains the full `Choice` union only |
| Two immutable aliases to `Choice:Beta 17`, Alpha-only | Accept | Both accept | Compiles with no coverage diagnostic | Same three runtime routes throw `match: no matching pattern` | Contains the full `Choice` union only |
| Fresh, bound, or aliased `Choice:Beta 17`, both arms | Accept | Both accept | Compiles | All three routes print `17`, exit 0 | Same full `Choice` union |
| Two aliases to `Choice:Alpha 17`, Alpha-only | Accept | Both accept | Compiles | All three routes print `17`, exit 0 | Still contains both Alpha and Beta |

The Alpha-only positive is the useful caution: running that input succeeds even though the code has no Beta arm. Substituting the omitted `Beta` value exposes the gap. Native static acceptance, runtime behavior and declarations are separate observations: `.d.ts` is emitted by successful native compilation and says only `Choice = Alpha | Beta`; it has no match-site coverage fact. The strict Public API returns generated JavaScript only; it supplies no native coverage diagnostic or declaration evidence here.

### Reproduction

Use a fresh scratch directory. Copy the tracked [clean inputs](replay/clean/fixtures/)
and [driver](replay/clean/public-driver.lykn) into the same relative layout
under `clean/`. Put a clean built release clone at `release/` beside it and
the pinned Lykn and Deno executables at the paths shown. The original
temporary checkout is unnecessary. Compile the driver beside its source
so its relative import resolves. Run each negative control independently.

```sh
mkdir -p clean/target
./lykn-release compile clean/public-driver.lykn -o clean/public-driver.js
./lykn-release check clean/fixtures/direct.lykn
./lykn-release check clean/fixtures/bound.lykn
./lykn-release check clean/fixtures/alias.lykn
./lykn-release compile clean/fixtures/bound.lykn -o clean/target/bound-native.js
./lykn-release compile clean/fixtures/bound.lykn -o clean/target/bound-native-stripped.js --strip-assertions
./deno run --allow-read --allow-write --cached-only --config release/project.json clean/public-driver.js clean/fixtures/bound.lykn clean/target/bound-public.js
./deno run --cached-only --config release/project.json clean/target/bound-native.js
./deno run --cached-only --config release/project.json clean/target/bound-native-stripped.js
./deno run --cached-only --config release/project.json clean/target/bound-public.js
```

`clean/public-driver.lykn` imports `lykn` from `../release/packages/lang/mod.js` relative to the replay directory, reads a fixture and calls `lykn(source)` with default strictness. It was compiled with the copied native CLI; its output and inputs are included in the scratch directory. Repeat the command block with `direct`, `alias`, `complete`, `direct-complete`, `alias-complete`, or `alias-alpha-only` as appropriate. Public compile is a driver/API observation, not a native `lykn check`.

Key fixture hashes: direct `4c70461cc9724f701cce3a05e345722fdf859a505d33d91b24e8a58b0aa672fa`; bound `f0d2b6afffed9d82efd45cfe80a33706728ffd898d0f42493765bac14b65ef67`; alias `cf27979d55d243dae78dad5a6fa99b32cb0ec212dead8dfa6d057088ac715277`; alpha-selected partial alias `21c04f5d5e7a0a7588bd6f2deba63001ac8bf5e7ed189c287454f3fb69f5a6fd`.

## Scope, guards, and compatibility controls

- Scope/lexical controls: S25 `default-before-body-shadow.lykn` passes `check` and runs as `7`; `shadowed-constructor.lykn` passes with the expected shadow warning and runs as `7`. These are scope controls, not evidence transfer through a value alias.
- Guard controls: S25 `guard-only.lykn` rejects at 2:1 with missing `(Filled _)`, even for `:when true`; `guard-fallback.lykn` accepts and prints `fallback`; `duplicate.lykn` warns the later row unreachable and prints `first`. `guard-mutates-subject.lykn` passes static checking but a false guard that changes the tag makes later arms miss and reaches the defensive runtime throw. Static acceptance does not certify the guard's side effects.
- Root/legacy controls: S25 `direct-partial.lykn` and `shape-top-partial.lykn` retain missing-`Empty` rejection; the complete top-level `shape-top-complete.lykn` is accepted. S26 `fallback-forms.lykn` separately rejects the guarded-only direct `:any` fallback at 12:9. These older paths remain distinct from the new value-alias question.
- **Additional scoped-`let` emission defect, separately owned by D-2612-QLTM and independently reproduced:** `shadow-value.lykn` passes native check and both native compiles. Native checked and stripped execution both raise `ReferenceError: n is not defined` instead of an unmatched-pattern error; strict Public execution reaches the expected `match: no matching pattern` defensive throw. This is a separate native emission/runtime defect, not the generic result for accepted alias matches. Sol CDC reported it to the arbiter; this replay independently reproduced it. Fixture hash: `2d344f96de9359487b32eecc92ce51df9e53df87f599b77d5c5c0432ea79e259`.

## Reader handoff and boundaries

The current Book lesson is accurate for 0.6.0's bounded direct proof. Section 10.3 demonstrates a fresh fielded constructor; §10.6 explicitly tells readers to add a fallback for aliases outside that proof; §10.7 limits coverage to fresh local fielded subjects and says aliases are outside it. Those statements must remain until the implementation slice actually ships. For S02's paired teaching, update the value-flow wording narrowly: a fresh resolved local fielded value carries its owner through the specifically supported immutable `bind`/alias forms; still require the full owner family, and keep explicit fallback guidance for unsupported inputs and lost evidence. Pair the accepted complete example with the same bound/aliased subject missing Beta, so the runtime-failing Beta control proves the compiler catches the omission before execution. Exercise binding initializer, call argument and function-body result positions as the arc plan specifies, plus the Book's binding lesson; do not imply that namespace aliases, mutable cells, arbitrary JS objects or imported values inherit this proof.

The type-discipline guide's ID-24/25 and summary table also use the fresh-proved-ADT boundary. Apply the same narrowly scoped correction only with delivered behavior. Keep direct `:any` fallback teaching separate (it is already enforced) and avoid teaching future `let` transfer until the scoped-let emission defect is understood. §10.8's Option/Result and primitive Boolean claims are not resolved by this EM-01 matrix.

Limits: this is a focused release replay, not a full Book fence sweep, rendered-edition review, build/staging/browser parity test or census. No compiler source was changed. The strict Public check used the actual copied release JS compiler API but does not claim assertion-stripped Public parity. Declarations were inspected only where successful native compile emitted sidecars; they do not prove runtime or static coverage.
