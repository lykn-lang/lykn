# Independent C1 checkpoint record

Reviewer: fresh Sol 6.1 High CDC context `/root/c1_cdc`, independent of the two
CC contributors. Status: checkpoint findings; **not final acceptance**.

The source home is `lang/.worktrees/p03-a16-c1` on `codex/p03-a16-c1`, initially
at `7afe1df8`. The paired Book home is `.worktrees/p03-a16-c1-book` on
`codex/p03-a16-c1-book`. All authored executable tooling is surface Lykn;
the clean base CLI at `lang/.worktrees/p11-a04-unused/target/release/lykn`
compiles the independent tooling. No shared build, product changes, staging,
or Git writes were performed by this reviewer.

## Independent matrix and retained runs

Scratch root: `lang/.worktrees/p03-a16-c1/target/c1-cdc`.

- `generate.lykn`: fixture and manifest authoring, initially 47 rows
  (13 admissions including ordinary compatibility, 34 rejections).
- `replay.lykn`: native check/checked/stripped, strict Public and browser
  source compilation, actual Deno execution, exact expected stdout for
  admissions, and compile rejection with no panic for negative controls.
- `compile-public.lykn`: generated into a source-compiler consumer.
- `inspect.lykn`: evidence inspection.
- `new-probes.lykn`: two follow-up probes in `extra-manifest.json`, kept
  separate from the main denominator.

The baseline run used the initial 47 rows across native check/checked/stripped:
`baseline-observations.json` has 141 observations. The ordinary control passed;
the twelve generic admissions rejected before feature implementation; every
negative rejected without a panic. This is migration evidence, not a passing
C1 matrix.

`preview-01-observations.json` retains 235 observations (47 × 5), 18 misses.
The CLI was copied from `target/c1-lead/rust/debug/lykn` to
`target/c1-cdc/lykn-preview-01` before execution. Public source used
`target/c1-public/deno.json`. These were live preview inputs, not a frozen final
product pin.

Three admitted fixtures were corrected with the coordinator's agreement:

1. Original same-instance recursion used numeric subtraction:
   `(func (repeat-value A) :args (:A x :number n) :returns :A :body
   (if (> n 0) (repeat-value x (- n 1)) x))`.
   Both paths fail closed because `(- n 1)` has no proved type in this bounded
   feature. The revised witness recurses with a boolean and literal `false`.
   Arithmetic remains a named unsupported inference case.
2. Original contextual-empty consumer compared a typed value with raw
   `Option:None`. The raw singleton use has no contextual type and crosses the
   previous generic-owner boundary. The revised consumer compares two fully
   typed bindings, one `Option<number>` and one `Option<string>`.
3. Original single-evaluation argument called an ordinary `next` function with
   a `:number` return annotation. That annotation does not prove its body in
   the C1 inference mechanism. The revised consumer evaluates an effect in an
   `if` condition and chooses a numeric literal in either branch.

`preview-02-observations.json` retains 295 observations (59 × 5), 11 reported
misses. This run extends the main matrix with 12 explicit controls; it does
not replace or relabel the initial 47-row denominator. The native CLI remains
the copied preview-01 binary; Public source may have advanced during preview.

`preview-02-extra-observations.json` retains 10 observations (2 × 5), 2 misses.
No further matrix expansion is authorized after this consolidation checkpoint.

## Consolidated findings

1. **Native stale argument evidence — blocking.**
   `later-argument-mutates-earlier.lykn` admits in check, checked and stripped:

   ```lykn
   (type (Option T) (Some :T value) None)
   (func (first A B) :args (:A x :B y) :returns :A :body x)
   (bind (:Option :number) box (Option:Some 17))
   (bind (:Option :number) wrong
     (first box (do (set! box:value "bad") 1)))
   ```

   The earlier argument names the same object that the later argument changes.
   The result must not retain its prior `Option<number>` evidence. Public and
   browser reject. Reported to coordinator and native CC.

2. **Public returned alias retains stale payload — blocking.**
   `escaped-identity-alias-after-mutation.lykn` compiles Public/browser, then
   throws `TypeError: bind 'wrong': expected number, got string`:

   ```lykn
   (type (Option T) (Some :T value) None)
   (func (identity A) :args (:A value) :returns :A :body value)
   (bind (:Option :number) box (Option:Some 17))
   (bind (:Option :number) escaped (identity box))
   (set! box:value "bad")
   (bind :number wrong
     (match escaped ((Option:Some value) value) (Option:None 0)))
   (console:log wrong)
   ```

   Native rejects. The runtime check is not the required static rejection.
   Reported to coordinator and Public CC.

3. **Native lexical parameter shadow over-rejection.**
   `shadowed-generic-value.lykn` uses a parameter named `identity` in a separate
   ordinary function. Native preview rejects the top-level generic definition
   as non-unique; Public/browser pass. Native CC reports a fix, not yet replayed
   by CDC on a new copied binary.

4. **Native effect-condition admission gap.**
   `single-evaluation.lykn` applies identity to
   `(if (do (console:log "once") true) 17 18)`. Native preview fails inference;
   Public/browser print exactly `once` then `17`. Reported for bounded scope
   disposition or repair.

5. **Explicit dynamic literal parity.**
   `(bind :any dynamic 17)` followed by an expected-number identity call is
   accepted by Public/browser and rejected by native preview. The literal
   really is numeric; this is not demonstrated unsound acceptance. The stronger
   follow-up uses an explicitly dynamic foreign string producer and is rejected
   by all five routes. Retain this difference for final contract disposition.

## Editorial review

Identity, failed constant, repair and contextual empty Option form a coherent
paired lesson. The reviewer requested explicit local/top-level/synchronous/
fixed-positional boundaries and clarification that abstract A is erased rather
than itself runtime checked. The coordinator accepted the request.

The old `(func (double n) :args (:number n) :returns :number ...)` lesson
requires a genuine diagnostic under the new grammar. The coordinator recorded
the compatibility rule: a binder absent from the entire signature is rejected.
The exact witness is retained as `unused-binder-double.lykn` for final replay.

Final static/source review, staged products, classic consumer, complete gate
reconciliation, executable/rendered Book review and final verdict remain open.

## Final preparation oracle correction

The coordinator identified an invalid scoped binding in `shadowed-parameter`:
`(let ((x 17)) x)` used an extra pair of parentheses. The original fixture is
retained as `fixtures/shadowed-parameter-invalid-let-attempt.lykn`; it does not
prove rigid checking through a real shadow. The actual final probe uses flat
`(let (x 17) x)`. Earlier negative denominators remain historical observations,
with this limitation explicit.

The reviewer reread all 59 main and 2 extra fixture sources. One additional
oracle confound was removed without increasing the denominator: the changed
recursion case also used an unproved numeric subtraction. Its original is
retained as `fixtures/changed-recursion-arithmetic-attempt.lykn`, and its final
form changes rigid A to a numeric literal while recursing with a boolean
`false`. This isolates the changed-instance rejection from arithmetic inference.

The remaining malformed-head controls are intentionally malformed. Unsupported
body-shape negatives demonstrate fail-closed behavior, not support for those
shapes. The earlier dynamic literal parity remains a contract-disposition item;
the foreign dynamic string control supplies the concrete unsafe falsifier.

## Frozen gate1 product verification

Pinned inputs were reproduced before consumption:

- Copied CLI `lykn-gate1`: SHA256
  `766ec12d2320beb3f2a68fdda0e2b409b5159e9f9a6317e73dddf8ad48c69216`.
- Captured staged diff: SHA256
  `1efdba000648993320355d611f8fbb5c90b6160ccfba98fc0f0182ec6e5bcd1e`.
- Captured Book diff: SHA256
  `f3124aa9435a745377b764923955274030992f899d3c07c44497a36c2b46588a`.
- Copied `dist/lykn-browser.js`: SHA256
  `e396a1167cf73460c15eff161ad5991d2850e2f39a0dbef8f31f3b47ccc44f0d`.

The 59 main and 2 extra rows passed on build and dist five-route replays,
and on the standalone classic bundle composed with `classic-driver.lykn`:

| Receipt | Observations | Misses |
| --- | ---: | ---: |
| `gate1-observations.json` | 295 | 0 |
| `gate1-extra-observations.json` | 10 | 0 |
| `gate1-dist-observations.json` | 295 | 0 |
| `gate1-dist-extra-observations.json` | 10 | 0 |
| `gate1-classic-observations.json` | 59 | 0 |
| `gate1-extra-classic-observations.json` | 2 | 0 |

Total: 671 observations with no product-behavior misses, subject to the cond
oracle correction below. All concrete earlier mutation, scope and
single-evaluation failures are repaired in these inputs. The literal-backed
explicit `:any` narrowing now rejects on both implementations, so the earlier
dynamic parity item is resolved.

### Cond oracle correction

A second syntax issue was found in `hidden-wrong-cond`: it used `(else 17)`
instead of `(:else 17)`. Its original is retained as
`fixtures/hidden-wrong-cond-invalid-else-attempt.lykn`. Gate1 native therefore
rejected that row at syntax, while Public rejected its rigid body. After
correction the exact valid-cond fixture was compiled directly with the pinned
gate1 native and build Public inputs: both reject a wrong rigid normal result.
Native says `value type :number does not match expected type parameter A of lie`
at 1:82; Public says the body does not prove its rigid result. The next frozen
full replay will use the corrected fixture; no row was added.

### Paired source, output and teaching review

The reviewer inspected every changed source/test/doc file and the applicable
surrounding classifier, binding, lexical owner, inference and erasure paths.
The tracked embedded Public mirror is byte-identical to its source. Binder
slots are structural, per-function identities remain separate, and no example
special case or runtime type-argument representation was found. Direct identity
output in checked, stripped, Public, browser and classic is exactly one erased
JavaScript identity function used twice.

Seven exact guide/Book fences were extracted from the authored documents using
`lesson-extract.lykn`: five admitted lessons and the two deliberately rejected
Book definitions. `gate1-lessons-observations.json` has 35/35 passing observations
across the five build routes. This is separate teaching evidence, not an
expansion of the 59+2 adversarial matrix. The extractor's initial parenthesized
receiver and unkeyed cond-default authoring failures were corrected before any
lesson result was counted.

The reviewer read the generated HTML and both EPUB chapter entries directly.
The identity/failed constant/repair/stored instance/contextual empty lesson,
code fences, local links and headings survive both outputs. The four relevant
EPUB entries (two chapters, navigation and manifest) pass `unzip -t`. A live
visual/screenshot review was not performed: in-app browser was unavailable,
and a native viewer selection was automatically rejected. The coordinator
subsequently confirmed direct HTML/EPUB review is the authorized method and no
live browser review is needed.

### Precise diagnostics remain a contract gap

The 20-case diagnostic audit distinguishes genuine rigid or escape failures
from conservative unsupported-shape rejection. In particular Public rejects
multi-expression early-return bodies at the bounded head shape, and `try` and
scoped `let` inside generic bodies as unsupported operations. These are honest
fail-closed controls; they do not prove those bodies are admitted. There are no
remaining unexpected rejections among the intended admissions in the matrix.

However, native argument/result conflicts omit the callable binder and the
first constraint origin; unresolved empty calls omit the unsolved slot name and
complete typed-bind correction. Native mutual recursion reports insufficient
return evidence instead of the unsupported generic group. Public names binder
and origin pairs but omits the conflicting concrete types. These do not satisfy
the accepted precise-diagnostic requirements. The coordinator agreed and issued
consolidated correction03. Pre-correction passing behavior and raw diagnostics
remain retained. No new probes are being added.

The gate2 CLI test-only updates were reviewed as diagnostic expectation repairs
and an all-native-modes unused-binder regression. The gate3 diagnostic-label
restoration patch was reviewed as preserving old constructor wording outside
callable contexts; it changes message selection and adds regression tests,
without changing admission logic. Final verification awaits the next frozen
candidate after correction03 and the full-gate result.

## Final disposition

Correction03 is independently verified on committed source
`4c124abfc76759fdeacb4bb2e174676fe4f6971c` and Book
`94724827f3424b7f4a59a4379353147858e67f95`. All 706 final observations pass,
including the corrected cond probe, 671 adversarial product observations and
35 exact lesson observations. The final precise-diagnostic gap is resolved.
See [the final independent acceptance receipt](cdc-verification.md) and
[the 18-stage evidence archive](cdc-evidence.json). The earlier checkpoint
findings and limitations above remain historical evidence.
