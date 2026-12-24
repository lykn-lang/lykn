# S02 CDC observations

Independent Sol 6.1 High CDC; Luna 6 High CC implements. Opening source is clean
`f388e1494be9c30079b9d1a3f6e1eda2deccc0ed`, dedicated
`codex/p21-a01-callbacks` worktree. Baseline CLI is the accepted S01 compiler,
SHA-256 `2ea43e8b02bd09e94edb8ab81671132a8ebc8c4f385412ec89d665d109e86ada`.

## Independent baseline

CDC placed three Lykn fixtures under ignored `target/p21-cdc/s02/`:

```lykn
;; exact.lykn
(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))
(console:log (step 40))
;; broad.lykn
(func make-step :args (:number by) :returns :function :body
  (fn (:number n) (template "not a number " n by)))
(bind (:function (:number) :number) step (make-step 2))
(console:log (step 40))
;; string-offset.lykn
(bind by "2")
(bind (:function (:number) :number) step (fn (:number n) (+ n by)))
(console:log (step 40))
```

Each was compiled from the source root with
`bin/lykn compile target/p21-cdc/s02/NAME.lykn -o target/p21-cdc/s02/OUTPUT.js`,
then executed with `deno run --no-config --cached-only OUTPUT.js` (using the
full target path). Exact output names were `exact-baseline.js`,
`broad-baseline.js` and `string-baseline.js`. All six commands exited 0.
Stdout respectively was `42`, `not a number 402`, and `402`, each with newline.
The latter two are missing-proof failures, not accepted precise behavior.

These independently executed native checked observations supplement the lead's
frozen and expanded four-route evidence. They do not claim CDC execution of
all initial or extended controls. Public/browser rejection of the original
ordinary exact bind is separately recorded by the lead and supported by the
inspected validator early exits and generic-only specialization branch.

## Source/design inspection

CDC read the full lead stored-signature and finite-offset designs, C1/C2
acceptance and rank-one decision, existing Public/browser parametric product
tests, Public validator entry/parse/equality/inference/local/top-level mapping,
and native initializer/inline/call/arithmetic/return paths. In particular:

- Public exact slot handling only specializes a named generic initializer;
  ordinary slots need proof before annotation lowering.
- Native `is_parametric_term` excludes `TypeTerm::Function`, so missing exact
  initializer evidence can silently fall through. Existing mismatches must not
  be replaced by a generic missing-proof diagnostic.
- Both arithmetic inference paths require a finite literal right operand.
  A captured string or arbitrary :number cannot justify relaxing that rule.
  Only actual finite immutable source provenance can support the new capture.
- The lead's original `exact-in-local` captures an arbitrary :number argument;
  it is not an assumed finite success. Nested local literal capture and ordinary
  result-slot checks remain separate tracked boundaries.

No production or test source was modified by CDC. The new S02 open set was
committed by the lead as `c599ccb0`; implementation remains with CC.

## Separately reproduced boundary controls

CDC copied the lead's `local-valid.lykn`, `local-invalid.lykn` and
`known-result.lykn` into its ignored S02 scratch with direct `cp` invocations.
Native stripped compile commands (one per source, output suffix `-baseline.js`)
and `deno run --no-config --cached-only` commands all exited 0:

| Input | Relevant setup | Observed stdout |
| --- | --- | --- |
| local-valid | Ordinary function body binds immutable `by 2`, then an exact numeric closure, then calls with 40. | `42` |
| local-invalid | Ordinary function body binds exact `n + 2`, then calls with `"tea"`. | `tea2` |
| known-result | Top-level exact numeric slot is called from an ordinary function annotated `:returns :string`. | `42` |

This confirms local/ordinary-return traversal are distinct boundaries; a
positive local runtime result alone is not static validation.

CDC also ran baseline `bin/lykn check` separately against three lead inputs:

- `wrong-skipped.lykn`: exit 1, `value type :string does not match expected :number`
  at the exact callback with `(? true 42 "tea")`.
- `return-slot.lykn`: exit 1, `constructor payload type :number does not match expected :string`
  at a string binding initialized by a known numeric slot call.
- `wrong-after-effect.lykn`: exit 1, `constructor payload type :string does not match expected :number`
  at the second, invalid call after a console effect.

These existing native static protections must survive; Public's new ordinary
slot path must establish equivalent relevant checks. Diagnostic output here is
baseline evidence, not an S02 acceptance claim.

## Early cost gate and continuation

CC's coherent readback preceded source edits. Its new focused Public test first
failed at classification (`bind requires 2 arguments, 3 typed arguments, or
grouped name/value pairs`). After top-level proof/lowering became functional,
the mandated early cost gate stopped expansion before finite/local/result work.
Size sequence and ownership are preserved in `slice-plan.md`; final Public near
variant 114,734 bytes is 46 over the unchanged limit and independently confirmed
by the lead. No source commit, release or scope reduction is authorized.

Lead directs native missing-proof and finite-literal capture work to continue,
with reassignment/shadowing controls and test hardening. Additional Public
implementation is frozen pending Duncan's policy decision. CDC will perform
native focused reproduction when the source/test inputs are stable.

CDC's in-flight branch-policy reminder was too broad: on complete inspection,
Public's existing checkingCallback guard already prevents literal-boolean
shortcutting during callback result proof. CDC corrected this with CC; no new
branch policy is needed. One S02 planning update patch failed atomically due to
an unnecessary context line; the corrected patch was then applied. No source
or acceptance criterion was affected.

## Stable native checkpoint — independent verification

CC handed off the native module while continuing Public work. CDC verified its
SHA-256 before and after checks:
`f5041f52fc55d3940675ee1bd1d0c91dba653aa0f241d443eaf296c5fb22eb36` for
`crates/lykn-lang/src/analysis/parametric_construction.rs` on source HEAD
`f388e149` plus the working changes. No native input changed during these runs.

| Command | Exit | Actual selected result |
| --- | --- | --- |
| `cargo test --all-features -p lykn-lang --lib test_exact_callback_can_capture_only_its_finite_literal_offset -- --exact` | 0 | **0 selected**, 1,492 filtered: CDC's incomplete exact selector; not acceptance evidence. |
| `cargo test --all-features -p lykn-lang --lib test_exact_callback_can_capture_only_its_finite_literal_offset` | 0 | 1 passed, 0 failed/ignored, 1,491 filtered. |
| `cargo test --all-features -p lykn-lang --lib test_exact_function_bind_requires_checked_initializer_evidence` | 0 | 1 passed, 0 failed/ignored, 1,491 filtered. |
| `cargo test --all-features -p lykn-lang --lib analysis::parametric_construction::tests` | 0 | 66 passed, 0 failed/ignored, 1,426 filtered. |

The 66-test module population includes both new tests; do not add the individual
runs to produce a fictional unique-test count. Existing ADT construction,
callable identity/alias, branch, effect and invalidation controls are included.
These are native reader/classifier/analysis product tests, not CDC CLI execution
on all four routes or a final source/bundle/full-gate acceptance.

The native implementation retains the existing function-specific missing-proof
boundary with a callable suggestion and adds narrow finite-literal provenance.
The initially attempted bare `set!` control was inadmissible at classification;
CC removed the unused Set/Reset additions and the misleading test. Typed literal
`:number offset 2` is now positive, while arbitrary numeric/erased/opaque
initializers remain negative. A finite marker can soundly survive unrelated
fact clearing for an immutable literal; scope installs must still remove it.

Public near-variant and lifecycle evidence remains separately lead-owned at
`../artifacts/s02-early.md` from the slice root. In-flight Public do/group/typed
shadow failures (`40tea`) and grouped positive rejection are being repaired;
they are not accepted outcomes. Duncan subsequently kept the cap and authorized
full functional authoring followed by measurement/freeze and a focused size
refactor if needed, as recorded in continuation01 and the slice plan.

## Frozen functional input — final focused reproduction

After the final lifecycle repairs and lesson correction, CDC independently ran
`cargo test --all-features -p lykn-lang --lib analysis::parametric_construction::tests`:
66 passed, zero failed or ignored, 1,426 filtered. Final native source SHA-256 was
`b4ed710a822caf2947c5f98ae36f60ae16b0405b23f53708941d2861b6043c45`.
CDC also ran the staged Public/browser parametric-callables, higher-order-calls
and contextual-callback-throw suites: 25 passed, zero failed.

The raw/staged expander comparison passed before this window. The first S02a
metadata edit landed during the window, but CC held staging and mirror refresh
until these checks finished. Thus these results verify the frozen functional
input, not the subsequent size refactor. The full functional gate and final
380-observation packet are lead-owned in [s02-functional.md](../../artifacts/s02-functional.md).
The hard size cap and local/ordinary ST-04 obligation remain open. Bare evaluation
of the lesson array is tested, but visible CLI output still needs disposition
before the teaching gate closes.

M6 caught a packaging omission: CDC's initial S02 product allowlist omitted the
tracked embedded expander mirror. Lead copied it verbatim, rebuilt and reran the
full gate successfully. S02a explicitly includes both compiler mirrors. The
[freshness reproduction](../../artifacts/embedded-compiler-freshness.md) separately
requires fresh absolute XDG cache roots and post-execution byte comparisons for
macro-sensitive native replay; it is not repaired by mirror synchronization.
