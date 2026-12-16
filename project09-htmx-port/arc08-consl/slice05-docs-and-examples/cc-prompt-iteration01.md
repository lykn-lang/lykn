# Slice05 iteration01: runnable contracts lesson and exact baseline

This is the current preserved follow-up to cc-prompt.md at 74ae12ca. Continue
the original authorized Slice05 implementation; no source has changed at this
handoff. The original scope, required reading, four-file layout hold, golden
review, real substrate, commit and independent acceptance rules remain binding.
Sol6.1/high CDC authorizes the following concrete sample repair after root's
actual native baseline proof; no compiler/runtime expansion is involved.

## Two exact contracts example corrections

In assigned language examples/surface/contracts.lykn safe-divide, replace ONLY
the unsupported guard spellings:

```lykn
:pre (!= denominator 0)
:post (= (js:typeof ~) "number")
```

The original `(not= denominator 0)` and `(number? ~)` compile to undeclared
notEQ/numberQ globals. Root ran the exact original baseline and observed exit1
after the three clamp rows, before the real format-value demonstration. Root
changed only those two guard forms in an external scratch copy and the full
actual native program then exited0 with twelve physical rows. These supported
surface forms preserve the intended nonzero-denominator/numeric-result lesson.
CDC inspected the exact guards and root output. No general legacy cleanup or
other unrelated sample repairs are authorized by this disposition.

Use the root reference at
`/private/tmp/lykn-arc08-doc-baseline.ZiaDZ0pw/target/root-native-before/contracts-supported-forms.lykn`
and its .out as actual native corrected-before evidence. Preserve them or an
exact cited copy in this slice artifacts/. Compare migrated full contracts run
to its eleven deterministic rows exactly; separately validate the timestamp
row's `timestamp: ` prefix and positive safe-integer millisecond value rather
than requiring two clock reads to equal. Continue to copy the EXACT existing
multi-clause format-value function unchanged; its three adjacent calls become
the formatter-first helper over string/number/bool. Preserve variadic entries,
native array inspection, prior output/order and intended invalid-input behavior.
Record original failure and the supported-reference repair distinctly from the
console migration and from independent review. CD-01/02/04 are affected.

## Actual baseline and census scope clarification

Root's isolated exact dcfed09d archive passes real make build-release, lykn
build/dist and produces cabc519a…468f. Untouched Book c76ab71 whole lisp fence
gate actually passes **439/0** on this host. The earlier generic historical
stale-book warning is superseded by this exact observation. Do not excuse a new
Book failure as baseline staleness; preserve and explain actual before/after.

For census economy, all maintained roots still require complete site/fence/body
review. The initial whole-tracked query's excluded compiler/test/historical
prefixes may be classified as complete path/count groups with reasons; they do
not require loading tens of thousands of excluded implementation lines into
context. Partition the maintained population losslessly and inspect each changed
example's enclosing flow/prose. Counts/hashes alone never replace that semantic
review. This clarifies the original Required-data query projection, not a scope
reduction or permission to miss a maintained file.

No mocks/fake logger/CLI/service/harness or alternate implementation. All authored
helper/orchestration/validator/evidence/JSON/command logic stays Lykn; no Python
execution or authored JS/Node/Ruby/etc. Direct native shell/CLI invocation and
simple lifecycle only. No extra Git integration, identity changes, remote action,
publication or later arc. Same source/Book workdirs, selected contributors and
canonical planning artifacts home. Read this full iteration, record concise
readback in existing reproduction.md, then continue without another permission
gate. Return exact source/Book SHAs and real commands/results for independent
review; preserve initial and this iteration prompt intact.
