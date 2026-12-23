# Arc04 acceptance on the promoted compiler and Book

The initial review on December 22, 2026 **held** full local acceptance.
Compiler `release/0.6.x` at `64b8b2e859025187076cbbf4c512f459c1f7626c`
and Book main `9c769baf` matched their GitHub tips. No shared product
was rebuilt for this pass. Use the [release receipt](../../../../project03-language-evolution/arc14-applied-adt-matching/artifacts/promotion-receipt.md)
for exact build, dist, embedded, test, guide and hosted CI provenance.

## The discriminating control

[CC's release replay](cc/report.md) matched all 204 previous construction
observations. Replaying the old declaration corpus exposed a separate defect.
The [coordinator's control](both.lykn) adds an unrelated observable effect.
Compile with strict Public, then run the [actual ESM](both.mjs). The
[duplicate declaration](both.log) prevents even the unrelated log. Both
owners used together work. The ordinary native output also runs. An
explicitly selected frozen owner needs to survive even without a local call.
An owner whose constructors need no runtime representation must not
introduce flat bindings into the module.

The initial [flat call](call-flat.lykn) and [flat export](export-flat.lykn)
show why this matters. Public accidentally provides a free unqualified name
in [one](call-flat.mjs) and [the other](export-flat.mjs). Native emits
references to the bare name without a corresponding definition. Neither
is an approved generic constructor or module interface. See the
[qualified spelling](../../../arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/syntax-decision.md).
A separate genuine binding of that name must be left alone.
[Correction 01](../../cc-prompt-iteration01.md) owns the follow-up.

## Representation and consumer replay

Use system Deno 2.9.6, a clean scratch directory and the promoted CLI.
Follow the [ABI replay](../../../../project03-language-evolution/arc14-applied-adt-matching/slice03-producer-boundaries/artifacts/composition/abi/README.md).
All 11 compilation controls, [nine audit rows](audit-observations.json),
eight runtime assertions and the stripped consumer passed. Strict Deno
checking admitted the positive consumer. The [write](write.log) and
[foreign owner](owner.log) controls exited 1 with TS2540 and TS2322.
These are real **monomorphic** exported declarations. Arc05 owns
generic interfaces. Both ordinary modes printed `true false` then
`true 43 tea`. Both frozen modes printed `true false` then `false 42 tea`.

A first [instrumentation attempt](rejected.lykn) tried to pass a generic
namespace and constructor as values. The [diagnostic](rejected.log) correctly
rejects this. The [working control](identity.lykn) observes the legal
instances instead. With `cli` the absolute path to the release binary,
copy this source and [the verifier](identity-audit.lykn) to scratch.

```sh
"$cli" compile identity-audit.lykn -o run.mjs
deno run --no-config --allow-run="$cli" run.mjs "$cli"
```

The compiler warned about unused `cli` and `key` in the verifier. Both
are referenced in the loop. [Four passes](identity.log) compare factory
and namespace counts in the exact output and run each script twice.
The number and string applications share a token and an empty case
within the evaluation. The second owner differs. Independent evaluations
also differ. This is evidence of erasure and runtime identity, with no
claim of runtime type-argument reflection.

## Teaching and cost

The [teaching replay](teaching.log) passed all 24 cases. The [Book
run](fences.log.gz) passed 50 enabled blocks across eight sections with
four explicit skips. Use the [replay protocol](../../../../project03-language-evolution/arc14-applied-adt-matching/artifacts/typed-prefix/replay.md).
The promotion and [typed-prefix](../../../../project03-language-evolution/arc14-applied-adt-matching/artifacts/typed-prefix/README.md)
SHA-256 manifests verified. That candidate matched all 17 [cost
artifacts](../../../../project03-language-evolution/arc14-applied-adt-matching/artifacts/acceptance/cost/README.md).
The used one- and two-application scripts were identical within each
profile. An explicitly selected unused frozen owner cost 751 extra
minified consumer bytes. The promoted browser compiler separately used
104,375 gzip bytes under the 108 KiB limit.
