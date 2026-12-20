# S05 failed native runtime gate: reset! conditional value

2026-12-20. **Unresolved serious issue; S05 acceptance held.** No implementation
performed. Paused after this receipt at the arbiter's instruction.

The exact independent static-matrix ID is `runtime-mixed-reset-direct` in
replay-effects.lykn and target/draft1-effects.json. Its source is retained as
fixtures/effect-runtime-mixed-reset-direct.lykn. The target is the ordinary
symbol `holder`; this is separate from the excluded non-symbol-target finding.

| Actual observation | a38dcf43 predecessor | S05 prospective |
| --- | --- | --- |
| Original check | Exit1, missing Missing | Exit0 |
| Original checked/stripped compile | Exit1, missing Missing | Both exit0 |
| Original native runtime | Not run; compile rejected | Both exit1, invalid JS SyntaxError |
| Same original strict Public | Exit0, outputs17 then41 | Maintained Public unchanged |

The candidate correctly expires x/alias after the reset value escapes. Losing
the previous partial-match diagnostic exposes invalid native output:
`holder.value = if (true) { ... }`. Actual Deno reports Expression expected
at40:16 in target/draft1-effect-runtime-mixed-reset-direct-checked.js; stripped
output fails too. Thus the gate failure is runtime emission, not an analysis
oracle mismatch. All91 candidate static cases, retained256+6 and the isolated
frozen27 observations otherwise pass. Draft1 has exactly these two unexpected
runtime observations in target/draft1-summary.log.

## Minimal predecessor reproduction

fixtures/limitation-reset-if-value-minimal.lykn contains:

```lisp
(bind holder (cell null))
(reset! holder (if true 1 null))
(console:log (express holder))
```

Both predecessor and candidate check and compile this source successfully.
Both checked and stripped outputs instead fail native Deno parsing. Emitted
line2 is `holder.value = if (true) {`, with Expression expected at2:16.
The predecessor/candidate minimal generated JS is byte-identical in each mode.
Strict Public compiles and runs the same minimal source, printing1, exit0.
This establishes a pre-existing native value-position emission defect exposed
by the S05 acceptance change; it does not make the newly accepted failure safe.

Predecessor CLI: target/lykn-before, built independently from exact
a38dcf43f3c2ada1e8a9efdac53d792500ccfb59, SHA256
f2fd690bc6a0194b263a818c8876389050ad6a84cd795cfc12e80ee36b4b4a9b.
Candidate: own immutable copy target/lykn-draft1, SHA256
02f2e82aad89ba96a0548cad735711aeebf5999c8a0a76bf6a87d776da2199ac,
from the uncommitted S05 working tree atop a38dcf43. No final commit is claimed.
Runtime is actual cached Deno2.9.6. Public uses the actual configured maintained
package at /private/tmp/lykn-p03-a10.ibqxv6jL/repair/cdc/source.

The real reproduction driver is verify-reset-if-limitation.lykn, compiled with
the predecessor CLI. It takes R BEFORE CANDIDATE DENO WORKSPACE; execute its
generated JS with that workspace's project.json, cached-only, read access to R,
write access to R/target and permission to run those exact three binaries.
It invokes actual check/compile/stripped/Deno/Public, asserting the failures
and successful Public contrasts described above. Complete source, emitted JS,
commands, exits, stdout and stderr are retained in
target/reset-if-failed-gate.json. Its log reports zero unexpected observations.
Direct reproduction is real CLI compile SOURCE -o OUTPUT, then real Deno run
--no-config OUTPUT. No generated JS edits, mocks or substitute implementation.

The compiler contributor's read-only trace identifies emit_reset in
crates/lykn-lang/src/emitter/forms.rs:3752 using the ambient emission
context for its value. This is contributor source analysis, distinct from the
independently reproduced observations. Neither contributor has implemented a
repair under the current hold. The arbiter owns routing and further approval.

The supported91-case baseline is frozen as target/before-effects.json,
SHA256928eb467d036c771557335fbcb0be72317ca3779ebe454f95436830a3407c589.
The earlier invalid non-symbol target is retained separately in
fixtures/limitation-reset-nonsymbol-minimal.lykn and its own logs. It is not an
acceptance oracle and is not the issue reported here.

Frozen control sources now live under frozen/, isolated from the retained
repair suite's fixtures/payload.lykn. An initial draft1-frozen receipt read that
overwritten basename and is superseded by draft1-frozen-isolated/effects.tsv,
which reproduces all27 expected observations. Baseline isolated27 also pass.
The invalid setup receipt is preserved and is not evidence of a compiler bug.
