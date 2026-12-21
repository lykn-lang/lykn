> **Archived contributor proposal.** For accepted outcomes and the additional
> independent controls use the [integrated report](../closing-report.md).
> The paths to caches, executables, emitted JS and logs below identify
> disposable scratch outputs. [The original inputs](fixtures), [file data](at01)
> and [replay instructions](current-types.md) are the durable evidence.
> “Same pattern” in the Public paragraph applies to arity and ordinary
> positive cases only. Public accepts the incomplete alias where native
> rejects the direct root. The current example is `release-data-types.lykn`.

# Arc03 S01 baseline — proposed close

Status: **proposed done for bounded evidence capture; awaiting Sol review and arbiter integration.** This is not a design approval, implementation close, Book edit, or release decision. Source checkout is detached at `746202caef35ea18e27a3a20d7bff6b9fd4a3076` (`746202ca`); native release CLI SHA-256 `9fb491ddf1fce24d1b918733284d8d7154d08668b19591f9789d1923dd8f6f1d`. Deno 2.9.6 aarch64 Darwin, pinned binary in `/private/tmp/lykn-adt-parallel.bwAVnkxA/tools/deno`; copied DENO_DIR at `target/deno-cache`. Book pin read-only: `/Users/oubiwann/lab/lykn/book` commit `33abd0697ae2aba797a30240b2accbb018ab1ee6`.

## Intake and contract readback

Read the issued prompt, S01 slice plan/ledger, Arc03 plan/ledger, Arc01 current-support and exhaustiveness-close artifacts, Option/Result API proposal, Arc06 plan/ledger/reference application, Project07 AT-01 close/protocol/final source, 0.6.x `AGENTS.md`, Lykn skill and Guides 03, 05, 19, plus collaboration-framework 3.2 intake, ledger/evidence guidance and testing discipline/gates. Text was loaded in full across separate reads where earlier combined tool output truncated. Book review covered Chapter 7 higher-order functions and Chapter 10 Option/Result plus exhaustiveness at `33abd069`.

Contract readback: this slice records what the pinned source actually checks, emits and runs so the later type contract can distinguish static evidence from runtime assertions, open JS values and declarations. The release has local nominal owner/case machinery, runtime type assertions, and narrow closed-match routes; it does not have generic payload relationships or a canonical Option/Result runtime package. Existing limitation and delivery owners stay with Project03; Project11 owns proposed type relations and their consumer contract; the Book stays at its pinned revision. An especially easy trap is reading constructor or match syntax as proof of payload invariants after a writable field or untrusted module boundary. No syntax or implementation for generics, new library APIs, or propagation was selected here.

## CW dispositions

| Row | Proposed disposition | Evidence and boundary |
| --- | --- | --- |
| CW-01 | Proposed done | Native/Public source routes and checked/stripped output mapped below. Legacy top-level checks must not be generalized to every alias/nested position. |
| CW-02 | Proposed done as a baseline and future contract notation | Actual wrong-return, arity, alias, callback, same-spelling owners, mutation and helper-return controls distinguish today from rank-1 expectations. No generic implementation is claimed. |
| CW-03 | Proposed done for bounded reproductions | Real consl example; historical and current Some controls; representative AT-01 success and malformed sentinel; a Lykn decoder for missing/null/invalid. The historical 66/66 AT-01 matrix was not rerun. |
| CW-04 | Proposed done as handoff | Guide/Book mismatches and Project03/07/15/Book receiving owners are named below. Sol independent review and arbiter disposition remain pending. |

## Source and route map

| Concern | Pinned source path | Observed contract |
| --- | --- | --- |
| Prelude metadata | `crates/lykn-lang/src/analysis/prelude.rs`, `analysis/type_registry.rs` | Registers blessed `Option` (`Some` fielded, `None` zero-field) and `Result` (`Ok`/`Err` fielded) in analysis. This registry is not runtime binding injection. |
| Native checked unit / owner facts | `crates/lykn-lang/src/analysis/mod.rs`, `local_types.rs`, `lexical_owners.rs`, `match_subject.rs` | Unit-local owner and case handles; subject proof is conservative and local. Fresh fielded producer evidence is distinguished from aliases, calls, mutation and foreign evaluation. `match_subject.rs` records unproved causes including zero-field producer and mutated producer. |
| Native match diagnostics | `crates/lykn-lang/src/analysis/match_check.rs`, `pattern.rs`, `maranget.rs` | The legacy pattern-derived root checker rejects top-level direct/alias incomplete families; the native proved-subject path checks an authenticated owner. Unproved nested positions do not inherit the root diagnostic guarantee. This matches the explicitly bounded S25 position/subject policy; it is not a newly found regression. |
| Native representation and guards | `crates/lykn-lang/src/emitter/mod.rs`, `emitter/forms.rs` | Current emitted local ADT has a per-evaluation owner token and `Symbol.for("lykn.adt.owner.v1")` key; qualified match checks brand and tag. Fielded constructor checks its payload on construction. The field descriptor is writable/configurable; the pattern guard does not revalidate the field's declared type. |
| CLI pipeline | `crates/lykn-cli/src/compile.rs`, `main.rs`, `dist.rs` | Surface file route reads, expands, classifies, analyzes, emits; `--strip-assertions` strips runtime guards but not native static diagnostics. `dist.rs` calls the native DTS emitter when staging configured packages. |
| Public source compiler | `packages/lang/mod.js`, `reader.js`, `expander.js`, `compiler.js`, `surface-type-context.js`, `surface-helpers.js`; built route `target/lykn/build/lang/` | `lang/mod.js` exports strict-default `lykn(source)`; Public producer/consumer path was invoked by a Lykn driver in `fixtures/public-compile.lykn`. Public wrong-return body compiles; incomplete ADT coverage compiles; qualified constructor arity is rejected. The Public API has no assertion-stripped mode. |
| DTS | `crates/lykn-lang/src/emitter/dts.rs`; caller `crates/lykn-cli/src/dist.rs` | Native writer emits declaration shapes for exported local ADTs/functions during package dist. DTS is an emitted TypeScript description; it does not establish runtime membership/provenance or a Lykn static closed-subject guarantee. No Public-JS DTS writer was found. A fresh packaged ADT declaration consumer was not run in this baseline. |

## Discriminating cases and commands

Environment for native/public invocations: `export PATH='/private/tmp/lykn-adt-parallel.bwAVnkxA/tools':"$PATH"; export DENO_DIR=/private/tmp/lykn-adt-parallel.bwAVnkxA/baseline/target/deno-cache`. `lykn build` from the pinned clone built lang/browser/testing/htmx/consl into ignored `target/lykn/build/` (all five success lines). Pinned Deno command: `/private/tmp/lykn-adt-parallel.bwAVnkxA/tools/deno test --config project.json -A test/forms/qualified-adt-pattern.test.js test/forms/public-adt-exports.test.js` — **13 passed, 0 failed**.

Native `lykn check` against portable fixtures in `fixtures/`:

- `current-positive.lykn`, `wrong-return.lykn`, `wrong-return-call-logged.lykn`, `typed-callback.lykn`, `module-boundary.lykn`, `ambiguous-constructor.lykn`, `module-producer.lykn`, `module-consumer.lykn`: accepted.
- `wrong-arity.lykn`: error, qualified `Choice:Alpha` expects 1 argument, got 0.
- `incomplete-match.lykn` and `incomplete-alias.lykn`: top-level missing `Beta` diagnostic. The uncalled wrong-return body and its actual call both pass `check`; running `wrong-return-call.lykn` throws `TypeError: wrongReturn: return value expected string, got number` at the call. `wrong-return-call-logged.lykn` adds a consl observation; native `compile --strip-assertions` emitted `logs/wrong-return-call-stripped.js`, which pinned Deno runs and prints `5`. Thus `:returns` is a runtime guard, not a body type-check.
- `nested-incomplete-match.lykn`: native `check` accepts an incomplete match nested as a `consl:log` argument on a bound alias. The direct root and this nested shape are kept as separate fixtures. S25 preserves only its stated narrow root routes; this nested/unproved position is a recorded route boundary, not evidence that aliases are generally proved.
- `mutation.lykn`: construct `Choice:Alpha 17`, mutate writable `value` to `"mutated"`, then match and read it; actual native checked execution prints `mutated`. Owner/tag remains meaningful while field-type invariant is not enforced on read. Sol independently supplied a foreign ESM mutation control; its separately authored results are not substituted for these owned fixtures.

Public strict compilation was driven through actual built `lang/mod.js` (`lykn` strict default), not inferred from Rust. Driver reads each `.lykn` source and calls Public `lykn(source)`. Seven witnesses were invoked: positive, wrong-return, wrong-arity, incomplete alias, typed callback, module boundary and mutation. Same pattern as native: positive/wrong-return/incomplete/callback/module/mutation compile; wrong constructor arity rejects. Public incomplete match compiled and ran; nested incomplete alias printed `17`. Public route has no stripped mode. Existing Public tests additionally pass the 13 assertions above. The unchanged public user function evidence is therefore separate from native `--strip-assertions`.

Native checked/stripped emissions were inspected in `target/logs/module-boundary.js`, `module-boundary-stripped.js`, `typed-callback.js`, and `typed-callback-stripped.js`: checked function arguments/returns contain runtime guards, stripped versions remove these while keeping constructor/match representation. Callback annotations establish only `:function` and `:number` at that function boundary; no `A -> B` or payload relation is expressed. A mismatch inside a callback body is not statically related to the caller's value type.

Separate Lykn ESM producer and consumer were compiled and executed: `module-producer.lykn` exports local type namespace and `produce`; `module-consumer.lykn` imports the helper, receives its `:any` return and matches a structural tag with fallback. Native emitted consumer executed with real ESM and consl, printed `alpha:23`. This proves this dynamic helper-return shape only; it does not grant imported type identity to Lykn coverage checking. Sol's independent run also reports the Public consumer output `alpha:23`.

## Some, decoder and file controls

- `examples/surface/data-types.lykn` at `746202ca` ran through built real `@lykn/consl` using `lykn run --no-prompt --cached-only --allow-read examples/surface/data-types.lykn ...`: **14 console lines** — unwrap `Some`/`None`, Ok/Err, tree sum, four guarded Option classifications, host fields, and nested names. Its source explicitly defines local `Option`/`Result`/`Outcome`; it is not evidence of an implicit prelude.
- Arc01 reproduction copied as `fixtures/arc01-prelude.lykn`: native `check` succeeds, native run prints four `undefined` `typeof` values then `ReferenceError: Some is not defined`. Public strict compile succeeds and running its emitted JS produces the same ReferenceError. This isolates no runtime constructor injection.
- Historical Book-era source obtained with `git show 57182213:examples/surface/data-types.lykn` and retained as `fixtures/original-data-types.lykn`: native 746202ca `check`/checked and stripped `compile` reject **five** direct `:any` matches for missing unguarded fallback; strict Public compilation succeeds, then execution reaches `ReferenceError: Some is not defined`. Keep this distinct from the current local-type example and the minimal Arc01 runtime reproduction.
- `fixtures/decoder.lykn` is an actual authored Lykn decoder returning local `DecodeResult`, with an own-property check before null/type checks. Real run outputs `rejected:missing`, `rejected:null`, `rejected:invalid`, `decoded:ok`. It distinguishes these four states, but does not yet carry the richer path/cause policy required by Arc06.
- AT-01 final source SHA-256 `af504459e9265bf1466833c174b3f64937cb690698d3867ad7da002943a58e17`, unchanged source copied as `fixtures/at01-increment-json.lykn`. Its real Lykn caller imports the generated module; with scoped read/write permissions it increments representative J-08 data (`n: 1` to `2`) and preserves keys `first-name`, `firstName`, empty string, `a:b`, `a/b`, `~`, `__proto__`, `constructor`, `toString`. Malformed JSON throws contextual Error with SyntaxError cause; existing destination remains exact `AT01-SENTINEL\n` (SHA-256 `9ac2ab2bb4c40680859cab0e4081d99c586ffa4ca4fba9f74c84ac14b4e149d3`). This is **one success plus one malformed sentinel control**, not a rerun of AT-01's old 66/66 matrix. Missing-file, all forms/routes, exact tree matrix and old denominators remain prior Project07 evidence only.

## Freeze as contract notation for later slices

These are proposed relationships/acceptance cases, not Lykn syntax or current executable promises:

- `identity<A>(x:A)->A`: accept returning abstract `x`; reject constant `42` even uncalled; independent fresh instantiation at each call.
- `map(Result<A,E>, A->B)->Result<B,E>`: transform Ok and preserve Err payload/type.
- `map-error(Result<A,E>, E->F)->Result<A,F>`: preserve Ok and transform only Err.
- `and-then(Result<A,E>, A->Result<B,E>)->Result<B,E>`: selected callback once; compatible error type required; invalid family/result rejected under proposed contract.
- `fold(Result<A,E>, A->R, E->R)->R`: both handlers join to one `R`; selected callback once, unselected skipped, exceptions propagate.
- Inference: `Some(42)` supplies `T`; bare `None` needs context or a missing-argument diagnostic; `Ok(42)` leaves `E` unresolved; `Err("missing")` leaves `T` unresolved. No silent `:any` fallback.
- Same-spelling constructors remain owner-qualified: `Left:Node` and `Right:Node` are different cases. An imported owner/helper needs trusted owner plus result evidence; matching tags/ESM names/declarations alone are insufficient.
- Generic mutable containers are invariant. A write through a mutable alias or foreign call invalidates payload facts; validation/reconstruction is the restoration boundary. Type arguments erase in ordinary JS; owner token proves family only. Check paired checked/stripped behavior before claiming retained invariants.

## Readers, guides and receiving owners

At Book `33abd069`, Chapter 10 §8 says Option/Result are auto-imported prelude constructors and shows unqualified `Some`, `None`, `Ok`, `Err`; current native/Public reproductions show those runtime names are absent. Chapter 10 §7 describes the narrower current native proof and explicit `:any` fallback, but its stated coverage must stay aligned to actual S25 routes. Chapter 7 §5 shows higher-order callbacks with `:function`/`:any`, not generic relationships. These claims need paired future Book delivery; no Book was changed.

Guide 05 ID-02 says `:returns` provides “compile-time return value checking”; the pinned native body check passes and the wrong return is detected only at runtime. This is the existing D-2611-RTCK discovery. Guide 05 also describes runtime-enforced annotations (ID-01), constructor field validation (ID-03), recommends Option (ID-21), says `:any` is the `@template` alternative while parametrics are planned (ID-19), and gives a bounded match guarantee (ID-04/25). Public strict accepts incomplete coverage and wrong-return bodies, and mutation bypasses field validation after construction. Book Chapter 10 §8 is the actual unqualified prelude mismatch. Guide 03 ID-25 instead defines a local Option and uses qualified `Option:Some`/`Option:None`; it is not the source of the unqualified `Some` claim. Guide 19 was read; filesystem macros were not part of this slice's execution contract.

Receiving owners: Project03 Arc01/S25 owns its narrow current closed-match gate and broader position deliveries; Project03 Arc04 owns qualified local nominal value representation/writes; Project03 Arc06 owns trusted module interfaces and runtime linkage; Project11 Arc03 S02–04 owns type parameter/callable/inference contracts; Project11 Arc06 S01–05 owns local Result propagation, optional package integration and typed file consumer; Project07 retains the AT-01 file behavior/evidence; Project15 owns existing staged filesystem macro delivery; Book chapter work remains in the Lykn Book home after a planned paired delivery. Arc03 S01 does not assign those implementation owners.

## Evidence inventory and limits

`fixtures/` contains portable Lykn inputs, including the exact historical source and Arc01 reproduction. `at01/` contains actual success input/output, malformed input and sentinel. `logs/` retains inspected native and Public emissions. Commands above use only release CLI, pinned Deno, shell file lifecycle and Lykn-authored logic; no Python, handwritten JS harness, fake service, generated-JS edits, dependency changes, repository identity edits, or remote publication. No 66-case matrix claim, generic implementation claim, DTS consumer proof, module-interface trust claim, full AT-01 replay, or Book acceptance is made.

Suggested ledger handling: all four CW rows may be marked **proposed done** for this bounded baseline after Sol verifies the fixtures/report; retain the described known route limitations and don't close Arc03 S01 until arbiter integration/independent verification is recorded. No new discovery is proposed beyond existing D-2612-SOME, Arc01/S25 position policy, and the stated receiving Project03 contracts.
