# CDC retrospective

2026-12-14. Author: Sol 6.1/high coordination context. Scope: the focused
Slice02 exhaustiveness audit on source
`904b13a5a8564793f2c248461407a534db5e0a64`, from the preserved initial
`cc-prompt.md` through the independently replayed evidence. This is process
analysis, not independent compiler evidence or Operator acceptance.

## Outcome and observations

The release-pinned paired inputs answered the practical question: the native
analyzer enforces totality on direct top-level matches but does not recursively
check the four tested expression positions; the public, staged and actual
browser compiler routes accept the tested incomplete matches and rely on the
runtime fallback. Guarded and structural rows also expose incorrect usefulness
warnings. Boolean completeness differs from the Book's claim. The scope remains
an audit, with fixes and broader ADT boundary work held for Operator review.

Early fixture freezing let the independent reviewer replay native and public
results while real staging and browser preparation continued. A separate root
browser context observed all 23 final inputs and verified served-byte hashes.
Those are independent observations, rather than a Deno run labelled a browser
test. The cold-cache macro controls showed why embedding and native semantic
analysis need separate roles in the report.

The reviewer initially inferred that `check` was syntax-only from a narrow
comment. Root and the full `check_strict` → `prepare_source` → `analyze` trace,
then direct replay, corrected that interpretation before any final finding.
This was a review error, not a discovered compiler regression. Native `check`
and `compile` do differ in successful-warning presentation.

Coordinator review also required a records-only iteration before closure. The
23-case manifest did not include the four separately hashed macro inputs, and
the positional fixtures shared a family/branch shape rather than identical
statement/value bodies. A reviewer addendum initially counted four native
throws, omitting the structural-only fifth throw; the corrected denominator is
17 native outputs, twelve successful and five throwing. The actual probes were
unchanged. Comparing claims with inputs and per-case outcomes caught these
errors; neither hashes nor a plausible aggregate count alone would do so.

Environment failures remained distinct from compiler behavior: a default-cache
permission error in root's focused test, Deno missing from the initial browser
build PATH, sandboxed loopback access, and reviewer PATH/output-directory setup
errors all have disclosed successful re-entry. The actual browser bundle's
legacy build location was relocated unchanged under ignored `target/`; source
remained clean. The final browser receipt used frozen bytes.

CC also violated the explicit no-Python-execution rule by invoking
`python3 - <<'PY'` followed immediately by `PY`. It exited 0 with no script
body, stdout/stderr, files or derived research evidence, according to the
preserved CC record. This is process noncompliance, not a waiver or a successful
interpretation of the policy. The independent reviewer used no Python and
reproduced the audit through real compiler/Deno/Lykn paths. Evidence validity
and compliance must therefore be reported separately; Operator review stays
pending.

## Interpretation and follow-through

The useful mechanisms here were input identity, real negative controls and
separate source/runtime/package/browser observations. Passing the existing
14 match-analysis tests and 5 native preparation tests did not answer whether
all surface positions reached that analysis. No claim about model effectiveness
or universal process improvement follows from one slice.

For a future authorized follow-up, the coordinator should carry forward exact
Deno PATH/cache settings, a working loopback preflight, frozen browser receipt
and the complete native call trace. Keep compiler warnings in the matrix rather
than treating a successful exit as the whole result. The no-Python prohibition
already was explicit; this retrospective proposes no relaxation or untested
framework change to explain away the invocation.

There is no earlier Project11 slice retrospective recommendation to evaluate.
The initial support audit's broad guarantees remain explicitly bounded; this
slice does not independently accept the full initial Book/library comparison
or discharge membership/import/declaration research. Proposed compiler and
teaching follow-ups return to the Operator and existing Project03 owners.

Records inspected: [canonical closing report](closing-report.md), preserved
[iteration01](cc-prompt-iteration01.md), [independent replay](artifacts/reviewer/independent-replay.md),
[root browser observation](artifacts/root/browser-receipt.md), and
[focused-check history](artifacts/root/focused-checks.md). All claim corrections
were records-only; the frozen inputs and pinned compiler were unchanged.
