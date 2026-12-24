# FP inventory · 2026-12-23

[Plan](../project-plan.md) · [Design](design.md) · [Recorded matrix](matrix.txt)
· [Probe archive](probes.tar.gz) · [SHA-256](SHA256SUMS)

## Scope and decision

Duncan requested a survey of four questions before committing to another
Result helper. Scope was a planning pass over tracked source, guides,
Book and project records, plus small local capability checks. It ends
with a replayable baseline and proposed increments. No shipping code,
package or live API changed. These are coordinator observations, not
independent acceptance or a representative compiler pass rate.

- Source worktree `lang/.worktrees/0.6.x`, [release/0.6.x at c69dbae3](https://github.com/lykn-lang/lykn/tree/c69dbae38678bd0ebf096cb9f0315c5c1e65827d).
  CLI SHA-256 `4844f9c6ea9ffc0eae6a8dfed6263f999b2522017eda35e4c2a2fe9169e5a061`,
  matching the [Arc05 promotion](../../project11-adt-research/arc05-parametric-callables-and-modules/promotion.md).
  Deno 2.9.6, aarch64 Apple Darwin. Public and browser compiler API
  outputs ran in Deno. No DOM, actual browser, new registry or benchmark.
- Book `book` [main at 34fc767](https://github.com/cnbbooks/lykn/tree/34fc767034f0a59c1bb36cd5b9d4f414e4444c8a).
  Both source and Book tips matched GitHub. Planning worktree
  `lang/.worktrees/planning`, local planning at 04eb196b before this
  project, 43 commits ahead of github/planning at 6a8b7b55.
- Reviewed release library and example trees, compiler dispatch and
  guide matches, Book lessons, project and arc plans, backlog, callable
  decisions, local histories and fetched branch names. Also searched
  Lykn sources on github/release/0.7.x (0a1d4170) and 0.8.x (9536533d)
  for transducer and ordinary composition definitions. Neither tree
  had a top-level lib directory. No dedicated public composition,
  partial application or transducer package or active delivery plan
  surfaced. This search cannot rule out differently named private
  helpers, unpushed work or external packages.

## What exists and where it stops

| Question | Delivered and observed | Existing plan or missing piece |
| --- | --- | --- |
| Composition | Four threading forms in [native](https://github.com/lykn-lang/lykn/blob/c69dbae38678bd0ebf096cb9f0315c5c1e65827d/crates/lykn-lang/src/classifier/forms.rs#L1925-L1928) and [Public](https://github.com/lykn-lang/lykn/blob/c69dbae38678bd0ebf096cb9f0315c5c1e65827d/packages/lang/classifier.js#L245-L257). A saved closure runs twice. | [Guide 06 IDs 25–27](https://github.com/lykn-lang/lykn/blob/c69dbae38678bd0ebf096cb9f0315c5c1e65827d/docs/guides/06-functions-closures.md#L1054-L1126) favours threading. Distinguish evaluating a value from creating a reusable callable. No implicit pipe, comp or compose observed. [A7](../../project03-language-evolution/BACKLOG.md) proposes named-position threading. |
| Partial application and generics | Closures bind fixed arguments. Curried [Church numerals](https://github.com/lykn-lang/lykn/blob/c69dbae38678bd0ebf096cb9f0315c5c1e65827d/examples/surface/church-numerals.lykn) run. [C1 and C2](../../project03-language-evolution/arc16-local-parametric-callables/closing-report.md) deliver direct rank-one calls, exact specialization and checked callbacks. | [Callable decision](../../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md) excludes implicit generalization. A broad function return works. Precise closure returns and ordinary typed function bindings require work. [M2](../../project03-language-evolution/arc18-imported-helper-evidence/closing-report.md) covers verified imported producers within its profile. No general exported composer follows from it. |
| Option and Result | [Result pipeline](https://github.com/lykn-lang/lykn/blob/c69dbae38678bd0ebf096cb9f0315c5c1e65827d/examples/surface/result-pipeline.lykn) runs local generic map-error, and-then, map and fold. [S01 controls](../../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/cdc-verification.md) cover explicit local families, effects and skips. | [Arc06](../../project11-adt-research/arc06-option-result-and-propagation/arc-plan.md) retains canonical imports and propagation. Tested concrete constructor adaptation works. Generic retry cases remain blocked. Test fixed-error composition before proposing more arities. |
| Transducers | [Array methods](https://github.com/cnbbooks/lykn/blob/34fc767034f0a59c1bb36cd5b9d4f414e4444c8a/src/part2/chapter7/5-higher-order.md), [generators and iterator helpers](https://github.com/cnbbooks/lykn/blob/34fc767034f0a59c1bb36cd5b9d4f414e4444c8a/src/part4/chapter21/6-when-generators.md) cover eager and lazy pipelines. The bounded generator stopped and closed. | Project03's [threading survey](../../project03-language-evolution/slice03-threading-macros/inventory.md) notes this distinction. D-2607-W7KD leaves a fold primitive open. No demonstrated source-independent reducing protocol. Test use across sinks before standardising one. |

Use Book Chapters 7, 10, 13, 14, 16, 19 and 21 as the teaching audit
surface. Project10 already has [curried example history](../../project10-surface-examples/source-inventory.md).
Project15's [macro instance work](../../project15-named-options-and-filesystem/arc01-macro-import-parity/slice02-surface-macro-instance-identity/slice-plan.md)
is compile-time context. Preserve that boundary. Consult the
[discovery register](../../backlog/discoveries.md) for threading,
D-2612-AROB, and separate early-return defects. No automatic prelude.

## Execution and interpretation

Each of 36 sources got one native check plus four compilation routes.
Every successful emission was executed. The 144 final route outcomes
comprise 42 compilation rejections, 33 emitted programs that failed
at parse or execution, and 69 zero exits. Some were deliberate negatives.
The 69 include undefined values. The checker verifies **observed**
behavior for this pin. Future corrections should change expectations.

| Inputs in the archive | What to retain |
| --- | --- |
| thread-controls, closure, named-partial, church-numerals | First vs last gives 3 vs −3. Nil-safe variants retain zero and stop at null. Saved transformation gives 10, 20 and a separate add-two gives 2. Fixed add-one maps to [2,3,4]. Curried numerals decode to [0,3,5,25]. |
| comp, pipeline, partial, hole, as-thread, free-names, transduce, arity | Bare calls fail at runtime including `asTo` and unbound `_`. Host typeof probes observed undefined. Missing an argument gave checked errors or a stripped number, never a partial function. Do not infer absence of all user implementations. |
| threading, guide06, methods, lazy | Shipped threading example fails first at unbound str. The isolated Guide 06 shape with callbacks and data supplied fails at free reduce. Receiver methods give 18 and 10. Lazy even ×10 then take two gives [20,40] and trace [1,2,3,4,"closed"] including cleanup. D-2607-K9RT and D-2607-3KTP stay open. |
| collection-folds, object-one, object-two | Native stripped collection-folds and the two-field arrow emit invalid JS. The one-field arrow silently returns undefined. Native checked and both checked JS routes returned expected objects. See D-2612-AROB. |
| specialize, bad-use, named-callable, typed-direct, typed-value, typed-mismatch | One exact stored identity and a separate text call work. An incompatible use and unspecialized escape fail. A callback changing a number to text and applying an endofunction twice work. Contradictory result evidence fails. |
| annotated-closure, typed-lambda-context, factory-use, wrong-output | Both native modes accept three compatible typed bindings. Public/browser reject the binding form even beside a generic declaration. The wrong-output case fails for a type conflict on native and for the form on JS. Negative exits alone can conceal disagreement. |
| typed-return, generic-return | Neither precise returned adder nor generic capture factory works on any route. Native reports missing checked construction evidence. Public reports a list return annotation or unsupported fn respectively. These observations do not identify a single common root cause. |
| result-pipeline, retries, original, typed, lambda | Local scale prints 42 g. The concrete retry adapter preserves 0, −1 and the 12/10 detail. The three generic [walkthrough cases](../../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/artifacts/option-walkthrough.md) fail before execution. Isolate payload evidence, direct calls and constructor callbacks individually before assigning a fix. |

## Replay

Verify with `shasum -a 256 -c SHA256SUMS` beside the archive. Extract
into an empty `target/fp-inventory` in a disposable checkout of the pin
with the matching CLI, built local packages and cached dependencies.
Run from the source root. For a captured replay start with the first
three commands, then rerun the observations to compare fresh behavior.

```text
cp target/fp-inventory/final/observations.json target/fp-inventory/observations.json
deno run --no-config --cached-only --allow-read=target/fp-inventory --allow-write=target/fp-inventory/matrix.txt target/fp-inventory/check.js
cmp target/fp-inventory/final/matrix.txt target/fp-inventory/matrix.txt
mkdir -p target/fp-inventory/outputs
bin/lykn compile target/fp-inventory/observe.lykn -o target/fp-inventory/observe.js
bin/lykn compile target/fp-inventory/check.lykn -o target/fp-inventory/check.js
deno run --config project.json --cached-only --allow-read --allow-write=target/fp-inventory --allow-run=deno,bin/lykn target/fp-inventory/observe.js
deno run --no-config --cached-only --allow-read=target/fp-inventory --allow-write=target/fp-inventory/matrix.txt target/fp-inventory/check.js
cmp target/fp-inventory/final/matrix.txt target/fp-inventory/matrix.txt
```

The archive retains the 21, 27, 32 and 36 case passes separately.
Only the final population counts. Initial checker drafts used a bare
else in cond and string keys in obj. The final driver uses :else and
explicit string keys via Reflect. Several loop references generated
unused-binding warnings. The 406-file extraction matched the staged
packet. The checker rejected a truncated population (first pass) and
reproduced the captured and fresh matrices byte for byte. It checks
exit class, presence of diagnostics for rejection, named exceptions and
successful stdout. Read the full JSON and emitted JS before changing a
diagnostic. This is a baseline, not a fix or an independent release gate.
