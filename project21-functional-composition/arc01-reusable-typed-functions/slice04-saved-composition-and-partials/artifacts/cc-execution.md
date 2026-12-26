# S04 CC execution and proposed disposition

> Preserved implementer attestation across the initial freeze and corrections04/05.
> Current acceptance is in [CDC verification](../cdc-verification.md). Pending-gate
> statements below describe their respective report cutoffs, not the final gate state.

OpenAI Luna 6 High CC → Sol 6.1 High CDC. Product frozen and task Cargo/staging
returned to lead. This is an implementation handoff, with three substantive
corrections of five allowed. Independent CDC disposition and lead's committed
pin, full gates, historical review, citations, size and Book gates remain open.
No Git mutations or release/main writes were performed.

## Intake and corrections

The active prompt was issued against planning f0d7dffd05e3d3ee67a2904763b9860a7035268d.
The source task began clean at 6e5a551336a356f23af1d52fc05c6b9244021138 and the
Book task at 94d727e6f87ad82788c684ef71e85337cf682655. The source
`target/p21-cc/s04/intake.md` records loaded extents, readback and conditional
reads before dependent edits. It also records recovered truncated output.

1. `cc-prompt-iteration01.md` narrowed the new native proof to exact callable
   inference. The first draft also admitted ordinary generic bodies. Direct
   generic product and equality retain rejection, while returned/saved exact
   callbacks prove the product. Existing +/- inference remains unchanged.
2. `cc-prompt-iteration02.md` required proved scalar String/template operands
   in native precise callbacks. Previously a wrapper could supply string proof
   around a bad inline call or opaque result. The new native path checks each
   part once in source order and invalidates after effects. Ordinary template
   and generic rigid-template behavior remain unchanged. Native exact Any,
   opaque, array/null and unproved inline wrappers now reject intentionally,
   matching the existing JS boundary. The existing exact scalar and named-call
   controls succeed. No general inline-call inference was added.
3. `cc-prompt-iteration03.md` repaired teaching that hid insertion position.
   Binary collection-last helpers and noncommutative prefixing now distinguish
   first/last insertion. Nil stops subsequent effects while zero and false
   continue. Host receiver guidance and headings now agree.

The original partial helper name `label` ran on native but collided with JS
statement-marker dispatch in lead's probe. I renamed it to `format-item` after
CDC's live relay and before correction02 was dispatched. The original native
output is retained in attempt04. No JS success is claimed for that draft.
The marker and native object-literal statement boundaries remain with their
existing owners. The skill example now binds the object before threading.

## Frozen paths and SHA256

Source task `codex/p21-a01-callbacks`. Tracked `git diff` SHA256
`e35db8a9b65eca5b794cb142cb1e06b4ceb62c9b78d7cafdcef70a4449b63946`.
The untracked new lesson is excluded from that diff hash and listed separately.
The initial freeze message reported 9f3037f5 for the preformat lesson.
The final formatted lesson is 607136a9180f667c01747bb628cf8fcae5ac0b81bd7f301772edd4d46b058b4a,
matching the attempt12 copy and CDC's independent committed-byte check. The
format change only wraps the with-prefix binding.

| Path | SHA256 |
| --- | --- |
| crates/lykn-lang/src/analysis/parametric_construction.rs | a1dad8e915c2381fbd015ee87a5266eadcb3649f1e9445458d1e9c720caad908 |
| packages/lang/expander-core.js | 4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63 |
| crates/lykn-lang/embedded/packages/lang/expander-core.js | 4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63 |
| test/forms/parametric-callables.test.js | f1bcfd75e92082028a254acde3077798d00714096cd3480b6bb81d60b6c448a5 |
| examples/surface/saved-composition.lykn | 607136a9180f667c01747bb628cf8fcae5ac0b81bd7f301772edd4d46b058b4a |
| examples/surface/threading.lykn | f3a92af5b16aba445d2e80b7ec33b02c9b1044d32356b7854c51f3652102df8a |
| docs/guides/00-lykn-surface-forms.md | 46a27aae70bb435c9d0e1b2ee14896444d535bbd531e09be9d2b475c1ac9e146 |
| docs/guides/06-functions-closures.md | 3356f13a8e8a18aab817f7124df442aa2d971f9daff04dabe06ca5b2486d1f01 |
| skills/lykn/SKILL.md | be47b6c6169df0de58bcfcc14ee1893a54653ccb086dd8a75e3f4b8d47265cbc |

Book task `codex/p21-a01-book`, tracked diff SHA256
`5b307bdf13d62978426abf2ff42c4894e50f2f31f2a1640a871cdf14788b557f`.

| Path | SHA256 |
| --- | --- |
| src/part2/chapter7/5-higher-order.md | b141e53a4aba54c00f37d18d9c50cadf04d51fe90a326e664efb5c5eeba8ce29 |
| src/part2/chapter7/10-no-this.md | 5a5c5a37f8a5242cdf7e3cfba92437d89c84683ce722edbda758296640455dda |
| src/part3/chapter13/4-threading.md | 57e15dbc80087ebf32ab9cb956b466a581ca53ac0b78814ffb35d3b6ca9d4ebb |
| src/part3/chapter13/5-nil-safe.md | 83724f116c2b4800296c6602c37367f5439e2148f9906da822214e20e0f72815 |

## Executions and retained failures

All CC evidence is under source `target/p21-cc/s04/`. The Surface observer
`observe.lykn` has SHA256 078bf715c2c1db7389aa640e93467e64d39d487849c30dc55b7bdc3513a874df.
It compiles and runs native checked/stripped and separately staged
Public/browser output. Each attempt uses a distinct output directory.

- attempt01 native red exited 101 and JS red exited 1 on the missing precise
  product result. The first native draft then passed its focused test.
- attempt02 built the first corrected CLI and passed native scalar 1/1.
  JS focused failed on a floating point expected-value typo
  (3 × 0.00000001 rounds to 3.0000000000000004e-8). attempt03 passed after
  calculating the expected product. This test-only correction did not change
  the proof contract.
- attempt03 native lesson exposed a duplicate function declaration in the
  initial multi-clause teaching. The proper multi-clause form fixed it.
  attempt04 native lesson ran with the original `label` name. The name
  collision and subsequent rename are recorded above.
- attempt05 `cargo test -p lykn-lang exact_text_callbacks_require_proved_scalar_parts --lib`
  passed 1/1. A purported filtered JS invocation passed 0 with 31 filtered
  because the filter was a literal substring, so it supplies no proof.
- attempt06 `deno test --config project.json -A test/forms/parametric-callables.test.js`
  passed 32/32, including the new text, scalar, lesson and threading tests.
  The native scalar test passed again in attempt12, 1/1.
- attempt07 observer compilation failed on a parenthesized method receiver.
  Binding the intermediate value fixed the observer. attempt08 executed all
  programs but printed a function property in its summary. attempt09's
  scoring failed on camel-cased object keys. attempt10 corrected the scorer
  and exposed four native skill-fence failures from a bare object expression.
  Binding the object fixed the skill example. All failures and outputs remain
  in their original attempt directories.
- attempt11 passed the observer before formatting. Initial lesson format check
  failed on saved-composition; `lykn fmt --write` followed by `fmt --check`
  passed. attempt12 passed all 48 exact stdout comparisons across 12 sources
  and four routes after formatting. observations.json SHA256
  `abd8a8de29692c498a126c9a9fb6a86a1da69c0324992109ac91555436f74ad0`.
- `cargo fmt --all -- --check`, `git diff --check` in both task homes and
  the lesson format check passed. `make refresh-embedded-compiler` preceded
  the final `cargo build -p lykn-cli`, then `lykn build`,
  `lykn build --browser` and `lykn dist`. All exited 0. Source, embedded and
  staged expander are byte-identical at the hash above. Fresh debug CLI
  SHA256 `78b40de40d4413ef47d9bea76a1d82a899562c3ed4af4335a60a597be79b31b9`.
  Browser ordinary SHA256 `d89713b003d8550fdf4102e8da24d700ab42c53e76901ce4693303512916257a`,
  dev `2c7da84280739b6ab635c1d32333fc152745e29dc8ca8700fdc133b75d869b74`.

Generated native and Public lesson JS show the local pipe returning
`value => second(first(value))`, with stage-producing expressions evaluated
at construction. Native checked guards and stripped behavior are distinct.
The helper is local and unexported, with no new public declaration or package.
Paired tests exercise real typed consumers; the lead owns publication and
declaration/package gates. Inspect the emitted JS and raw stdout in attempt12.
The existing stored-functions lesson passed its Public/browser test within
the 32-test run. The historical native comparison belongs to lead's broader
replay. CDC's correction02 comparison identified eight intentional native
coercion diagnostic changes and preserved the ordinary/rigid boundaries.

## Proposed row dispositions

| Row | CC proposal and evidence |
| --- | --- |
| SC-01 | Proposed done. Intake precedes edits, with three preserved corrections and distinct attempts. |
| SC-02 | Proposed done. Saved and explicit 10/20, reverse 8/18, changed intermediate true/false, nested and alias calls appear in attempt12. |
| SC-03 | Proposed done. Native and paired JS focused tests cover both literal orders, cap, signed/parsed zero, unknown and shadowed operations. Existing NaN checks remain. |
| SC-04 | Proposed done. Same scalar equality and nested/unknown controls pass focused tests. Correction02 intentionally tightens native precise text wrappers; CDC independently replayed 216 routes. |
| SC-05 | Proposed done. attempt12 logs A,B once and f,g,f,g on calls; original error identity and skipped later stage are visible. Lead's independent throw matrix covers argument, first, second and construction. |
| SC-06 | Proposed done. Exact join/input/arity/rigid/opaque and lifetime negatives remain in the focused suites and CDC's independent core/context and operand matrices. Direct generic bodies retain their prior policy. |
| SC-07 | Proposed done. Fixed first/middle/last, once versus per-call reads, live cell/snapshot/shadow, zero/false, discard, multi-clause and wrong arity appear in the runnable lesson. |
| SC-08 | Proposed done. Extracted host method fails, wrapper returns HELLO, array map yields [10,20] with unary stages. Host interop stays outside exact proof authority. |
| SC-09 | Proposed done. Threading lesson runs all four forms with local helpers and preserves if-let/when-let. Paired tests and Book nil-safe examples check null, undefined, 0 and false. |
| SC-10 | Proposed done. Guide00, Guide06, skill and four scoped Book chapters reviewed. attempt12 checks ten selected fences plus both lessons. Book fences retain lisp tags. |
| SC-11 | Focused portion proposed done. Fresh CLI/mirror/stage, format, generated JS and 32 JS tests pass. Lead's full make check, declarations/publication, DD-37 and Book gates remain pending. |
| SC-12 | Open for independent disposition. Lead owns committed pin, history, broad gates and composition; CDC owns verification/retrospective. No public API or release decision is implied. |

## Readability recommendation and limits

For one known sequence the explicit typed closure with `->` makes the steps
easy to see. The local binary helper earns its extra definition when callers
supply different stages or nest them. Its rigid types establish the join and
each stored result retains a single scalar instance. Keep the helper local
pending a separate API decision. Threading remains the clearest choice for an
immediate value.

FXCT's mutation during ordinary factory construction, exponent/large-integer
representation, the native stripped ternary-throw emitter and JS receiver
semantics retain their existing boundaries. No grammar, general arithmetic,
predicate refinement, package authority, holes, automatic currying or effect
system was added. The lead's historical and full-gate receipts and CDC's
independent review are required before closing this slice.

## Correction 4 — separate lesson lint re-freeze

The preceding attestation remains the historical three-correction freeze.
`cc-prompt-iteration04.md` authorized a two-file delta after lead gate01
reported a shadowing lint warning at saved-composition.lykn:83. The retained
failure is `target/p21-lead/s04/gate01/check.log`. Intake and readback were
recorded in the source task's `target/p21-cc/s04/intake.md` before edits.
Correction count is now **4/5**.

The lesson's inner binding is now `comparison`, with output
`live, snapshot, comparison: 8 5 100`. The paired expected call changed
accordingly. The live cell, captured snapshot and dedicated lexical shadow
controls remain unchanged. The tracked diff from source bc8d8538 has SHA256
`385af2d6e630c1db05d745fe55641889197d4bf5dfbcaf4a4dc86ef4be510a23`.
Lesson SHA256 is `c7ca7b9c6467369ec02677cede2499780fbb6a8411565dcdd26729011b947198`
and test SHA256 is `5630cee374668417b1a4aa885a0e8337cf687c2f9f09c474781f6785327a56f3`.
No compiler, Book or Rust rebuild occurred.

Under `target/p21-cc/s04/attempt13`, focused lint and format check exited 0.
The saved-lesson Public/browser test passed 1/1 with 31 filtered. The first
Surface observer failed compilation on an extra closing parenthesis.
The corrected scratch observer in attempt14 ran all four routes and matched
the complete prior stdout with only the authorized label replacement. The
native checked, native stripped, Public and browser observations all passed,
including the original 0/false partials, timings and error identity.
The retained optimized CLI was SHA256
`66cb5cf1fdf951e60843c5ccce263efb2f03e5f422abbd94646efd627fa6b05c`;
the staged expander remained `4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63`.
The product was re-frozen and the focused build/staging window returned
immediately. CDC verification and lead's new committed pin/full gates remain
pending.

## Correction 5 — final test-only re-freeze

`cc-prompt-iteration05.md` was dispatched after the lead's complete run.
The candidate at 154f9fca passed 2,478 Rust tests and 1,994 JS/Lykn tests plus
121 steps, with one stale arithmetic assertion failing. The CDC's retained
post05 red reports four passes and one failure. The old assertion expected
`(* n 1)` to reject. The approved proof admits that nonzero literal.
Intake was recorded before the edit. This is correction **5/5**.

The sole changed file is `test/forms/contextual-callback-throw.test.js`.
The title names bounded nonzero multiplication, the positive table executes
`(+ n 1)`, `(- n 1)`, and `(* n 1)` with results 7, 5 and 6 through the
protected Result consumer on both JS entries. Only the obsolete negative
changed to `(* n 0)`. All other negatives and assertions remain intact.
File SHA256 `f33e8c62482c991ba66775202bcfe72741e41614c96f81fc0afaa3e61ff1bf68`.
Tracked diff SHA256 `2fe100c418c442262f2cd546b3604661b9a713fa6d4319956209c13a11d6bb46`.

In attempt15, `deno test --config project.json -A
test/forms/contextual-callback-throw.test.js` passed 5/5, and the same command
for `test/forms/parametric-callables.test.js` passed 32/32. `git diff --check`
passed. Extra default Deno lint reported the two preexisting import-prefix
and unversioned-import findings on the unchanged JSR import. In attempt16,
lint with those two baseline rules excluded passed. Default Deno formatting
also rejected the unchanged HEAD file, as shown by attempt16/baseline-fmt.log.
The repository's format gate covers Rust and Lykn, and this change preserves
the existing JS style. No unrelated formatting or import changes were made.

The product was re-frozen immediately and the focused window returned to
lead. No compiler, Cargo, Book, or lesson changes occurred. The full gates,
committed pin and independent post05 verification remain with their owners.

## CDC receipt correction — 2026-12-26

CDC independently hashed all four files at Book bf316209. The chapter7/5 hash
in the original table omitted `d51fe90`; the table now contains the full actual
64-character value. Original truncated attestation was
`b141e53a4aba54c00f37d18d9c50cadf04a326e664efb5c5eeba8ce29`.
The other three file hashes and the complete Book diff hash matched. This is
a receipt correction, with no Book content change or additional product iteration.
