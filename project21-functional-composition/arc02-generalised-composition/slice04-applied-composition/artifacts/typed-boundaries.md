# What happens to the original error?

[Lead trial](lead-trial.tar.gz) · [Project11 walkthrough](../../../../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/artifacts/option-walkthrough.md)

Use `deno run --no-config --allow-read=data score-final.js` in the
extracted trial. SHA-256 of the archive is
`c8412b09bf8f507e8fe2ee8107d883803b30556dd270a2b530251060f3f1726f`.
An extracted replay confirmed 160 observations from 40 programs on
native checked, stripped, Public and browser routes at 87359a59.
70 executions matched their output, 90 compilations were refused.
These are recorded behaviours, including defects. The scorer checks
native check status, compilation outcome, exact output on success,
nonempty diagnostics on refusal, the fixed-slot and operand controls,
unique rows and total count. It does not certify every diagnostic.

## Separate the three questions

1. Can the library carry a small, ordinary error ADT as a generic
   argument? In `data/history`, all three S01 programs still fail on
   all four routes after only updating constructor groups. Compare
   `old` against `syntax.patch`. Even `isolate/wrap` without map-error
   use fails. Its parameterised counterpart `wrapped` works. This is
   D-2612-LBDG. Do not confuse it with imported-owner D-2612-IBDG.
2. Can a bare constructor be the callback? `isolate/control` passes
   it to an ordinary callback. Checked `ctor` and `poly` fail even
   with a scalar input error, as do the exact typed references in
   `annotate`. The existing D-2612-TCRF matters directly to this API.
   A lambda constructing the applied error succeeds. The ordinary
   nominal lambda in `annotate/nominal-closure` works only on the two
   JS paths. A checked callback cannot be advertised on that basis.
3. Can the *operation* still compose? Yes. Inspect
   `data/domain2/inputs/numeric.lykn` and `derive.lykn`. Both carry
   RetryError of number inside ConfigError, one via a named wrapper
   and one inline. Zero succeeds. NegativeRetries keeps −1.
   ExcessiveRetries retains 12 and 10. MissingField stays separate.
   The number 404 is solely a synthetic missing-input switch in this
   diagnostic test. The public lesson must not reserve that value.
   The unadapted join in `wrong` fails on all routes. `domain/whole`
   also demonstrates that a raw host Number call is not sufficient
   proof of a checked numeric payload. Compare the typed input.

## Two independent compiler follow-ups

- D-2612-APNG. In `data/function/inputs/stamp.lykn`, native accepts a
  concrete function returning a generic constructor applied to its own
  numeric parameter. Public and browser lose the field fact. Adding only
  a generic identity function makes native refuse too, as shown in
  `neighbour/identity`. Adding another type alone does not. Literal,
  typed lambda and generic function controls pass. Retain wrong argument,
  wrong return and shadow controls before accepting a repair.
- D-2612-BLOS. Compare `intervening/nothing`, `call`, `match` and
  `construct`. Binding a saved composition alone or matching the value
  alone before the final bind loses proof on Public and browser. The
  extra lookup call alone succeeds. Native accepts all six. Isolate
  actual effects and escape before changing invalidation. No claim that
  all intervening calls preserve an earlier proof.

Files named above are under the respective group's inputs directory.
For a live replay, use the same release executable as `candidate-lykn`,
its built packages in `build`, and the release packet's probe project
config and lock. Compile observe.lykn with that binary. In a fresh copy
of each group retain inputs and an empty outputs directory. Run
`deno run --config project.json --cached-only --allow-read=. --allow-write=data --allow-run=./candidate-lykn,deno observe.js history`,
substituting each group name. The initial adaptation helper emitted
invalid leading-dot calls and was discarded before execution. Use
adapt2.lykn to recreate the syntax patch. The initial score helper
referenced an undefined inc. The corrected helper uses explicit addition.
Its unused-binding warning is retained. These are research-tool drafts.
