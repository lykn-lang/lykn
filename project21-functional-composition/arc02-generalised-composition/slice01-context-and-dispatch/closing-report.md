# One join across three contexts

2026-12-26 · [Plan](slice-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

**Local comparison only.** After [both S05 promotions](../../arc01-reusable-typed-functions/artifacts/release-692c6bdd.md)
passed CI, we tested Lykn 692c6bdd using Deno 2.9.6. Explicit selection
works. The release does not supply an automatic two-argument operation
across owners. No compiler, package or Book changes in S01.

## What to read

1. [Result](artifacts/selected-result.lykn) uses exactly `(>=> r-start r-step)`
   and `(>>= wrapped next)`. One local implementation fixes the context.
   Save once and call on 0, −1 and 12 for `r=0`, `early` and `later`.
2. [All three joins](artifacts/checked-joins.lykn) use one checked
   `join-using`. The final argument names the implementation.
   Option, Result and Writer print `n=0`, `r=7` and `w=5fg`.
   A fully checked Option → Writer bridge also compiles. Whole input
   and output types alone cannot require the same type constructor.
3. [Saved functions](artifacts/saved-functions.lykn) exercise the three
   families together with separate precise helpers. The private helper
   reads a stable continuation before invoking the first stage. This
   avoids a Public evidence loss, with no change to public argument order.
4. [Execution control](artifacts/contexts.lykn) uses deliberately broad
   slots. Observe identity, skipped calls and order here. The precise
   Result helper preserves the error value by rebuilding Err. In the
   lead's `identity` pair, the rebuilt wrapper compares false via Object.is
   on every route. Returning the original Result with a changed success
   parameter fails everywhere. Wrapper reuse and preservation of the
   underlying error are separate requirements.

## Disposition

| Row | Result |
| --- | --- |
| CT-01 | Verified explicit implementation across three local owners in one program. |
| CT-02 | Runtime control verified. Zero survives. None and early Err skip the second step. The original Err survives in the broad control. Reverse-order and changed-note controls are observable. |
| CT-03 | Comparison verified, including divergence. Precise cases reject contradictory owner, payload and fixed error evidence. Some draft negatives fail earlier. Use `edge/error-at-join` and `edge/payload-at-join` for actual join conflicts. A closure over an unconstrained whole ADT hits the stable-scalar limit. |
| CT-04 | [Static proposal](artifacts/selection.md) and [Project03 intake](../../../project03-language-evolution/artifacts/composition-evidence.md) recorded. No acceptance of a new syntax, evidence protocol or package. |

Without lexical bindings, `(>>> f g)` printed 0 for two functions.
`(>>= box:value 1)` changed 8 to 4. With a function on the right the
emitted assignment still writes the property, here leaving 8. Unbound
`>=>` failed at runtime. Missing proof and duplicate definitions in the
release are controls for existing rules. They cannot verify a future
resolver's absent or ambiguous implementation diagnostics.

A fixed numeric export imported as `>>>` composed two inline lambdas
on all routes. Named steps succeeded only on native. A plain alias
reproduced that split. A checked saved result failed everywhere at this
raw JS boundary. Separately, the attempted generic export in `library`
failed before a provider was created. Disregard its downstream missing
module errors. These probes do not test a typed module interface.

Next, separate the scalar callback discrepancy from ADT resolution. Seek
Duncan's decision on lexical opt-in before changing operator meaning.
[Arc02](../ledger.md) keeps automatic selection, imported proof, consumer
delivery and the Project11 handback open. Preserve human review separately.

## Reproduction

[Packet](artifacts/control.tar.gz) · SHA-256
`bfdeca01560c00d340cdf6df6619ce9d93ec41398ecb6a93a98c246fa5005e36`.
The packet contains the Lykn sources, generated observers, inputs, outputs,
logs, CC report, CDC controls and scorers. No caches or compiler binary.
The four linked source copies matched extraction. Each source is checked
once with native check, then independently compiled and run where possible
on native checked, native stripped, Public and browser. A repeated native
check field is one result. No stripped JS route is claimed.

The lead scorer checks a snapshot of six families, including known
discrepancies. 58 fixture slots × 4 routes yielded 122 exact executions,
106 compile refusals and four expected ReferenceErrors. Counts include
repeated sources. Earlier exploratory sets are retained separately. The
first scorer expected a second call in two one-call fixtures. The corrected
oracle and later additions are preserved with the initial mismatch in
`score-attempts.log`. Three unused-binding warnings for values referenced
in loops did not prevent execution. CDC independently sampled 27 fixtures
on 108 routes plus the execution control and mutant. The `fixed` and
`identity` supplements belong to the lead.

In a fresh extraction run the following from the packet root.

```sh
(cd p21-lead && deno run --no-config --allow-read=export/target/p21-lead score.js >actual && cmp actual score.log)
(cd p21-cc/contexts && deno run --no-config --allow-read=. score.js)
cd p21-cdc/contexts
for group in control typed collisions imports
do
  cp "score-$group.json" expected
  deno run --no-config --allow-read=. --allow-write="score-$group.json" "score-$group.js" || exit 1
  cmp expected "score-$group.json" || exit 1
done
```

The CC negative scorer exits 1 by design. All seven captured comparisons
reproduced after extraction. A fresh run of all six scored lead families
from the extracted inputs reproduced the 232 outcomes, both providers
and all emitted JS files. For fresh lead observations use a separate
692c6bdd checkout with its release CLI at `target/release/lykn`, built
packages under `target/lykn/build`, the project's Deno configuration and
an existing dependency cache. Check `p21-lead/versions.log`. Copy the
extracted `p21-lead/export/target/p21-lead` into the fresh checkout's
`target/`. From that checkout rerun for each of `contract selection edge
imports fixed identity`, keeping the original extraction untouched.

```sh
root=target/p21-lead
for family in imports fixed
do
  target/release/lykn compile "$root/$family/provider.lykn" -o "$root/$family/provider.js" || exit 1
done
for family in contract selection edge imports fixed identity
do
  deno run --config project.json --cached-only --allow-read --allow-write="$root/$family" \
    --allow-run=deno,bin/lykn,target/release/lykn "$root/native-observe.js" "$family" || exit 1
done
```

Run the lead scorer from the parent of that checkout with the checkout
named `export`. Use the independent review for CDC details.
