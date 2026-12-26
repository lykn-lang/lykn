# Lexical composition imports

On 2026-12-26 Duncan chose lexical imports. This is the consumer contract
for [Arc02](../arc-plan.md). The local trial uses a single numeric Result
provider to separate binding behaviour from generic resolution.

```lykn
(import "@lykn/fp" (>>> >>= >=>))
(import "../mod.js" (start finish show))

(bind pair (>>> (fn (:number n) (+ n 2)) (fn (:number n) (* n 2))))
(bind validate (>=> start finish))
(console:log (pair 3) (pair 8))
(console:log (show (>>= (start 0) finish)))
(console:log (show (validate -1)) (show (validate 4)) (show (validate 12)))
```

```text
10 20
ok=0
early ok=8 late
```

Both imports resolve to the same file in this private fixture. The
second line imports test helpers. These helpers do not belong to the
proposed FP package. The package name is mapped locally with Deno.
There is no requirement to fetch a JSR package.

## What the trial demonstrates

[Lexical trial](lexical-trial.tar.gz) at release 692c6bdd. SHA-256
`c88aecc40ebf1c77300726b3fb0b5ab5e82c1e65c93fd323e988c09a7346ac74`.
The lead checked 11 inputs on native checked and stripped, Public and
browser, using Deno 2.9.6 for runtime. Re-extraction and fresh consumer
replay reproduced 34 exact executions, six compiler refusals and four
runtime exceptions. No acceptance of GC-02 or GC-03 follows from this
experiment. Keep the prior [independent comparison](../slice01-context-and-dispatch/cdc-verification.md)
separate.

| Input | Observed result |
| --- | --- |
| three | The exact import above produced the three lines on all routes. |
| subset, ordinary | With only `>=>` imported or with no imports, both JavaScript shifts yield 4. Assignment changes the property. |
| aliases | `(alias >>> compose)`, `(alias >>= flat-map)` and `(alias >=> kleisli-compose)` bind ordinary local names. The unsigned shift remains available. |
| shadow | A nearer subtraction function named `>>>` wins inside a let. A previously saved composition gives 10 and 12 before and after it. |
| pure | Stage expressions record AB once. The two invocations yield 10 and 20 with the final trace ABfgfg. |
| unused | The emitted ordinary JS import remains. A successful run alone makes no tree-shaking claim. |
| bad | Imported `(>>> 8 1)` throws in the checked producer on all four routes. Stripping the consumer does not strip this producer. A checked call should reject at compilation. |
| typed, named | The typed result lacks verified signature evidence everywhere. Named steps run on native, but Public and browser reject their escape. |
| alternate | A second import map sends the same package name to subtraction. The same two numbers yield 7 everywhere. A specifier alone cannot attest the provider. |

## Replay

From a fresh extraction use the short example in `data/lexical/README.md`.
Rescore with `deno run --no-config --allow-read=data,alternate/data score-imports.js`.
For a fresh matrix copy the release CLI to `candidate-lykn` in both the
root and `alternate`, and the release's `target/lykn/build` to `build`
at the root. Use the same Deno cache as the release. Compile the two
providers from `data/lexical/mod.lykn` and `alternate/data/mapped/substitute.lykn`
to JS beside each source. Run the following in the extraction.

```sh
deno run --config project.json --cached-only --allow-read --allow-write=data --allow-run=./candidate-lykn,deno observe.js lexical
deno run --config project.json --cached-only --allow-read --allow-write=data --allow-run=./candidate-lykn,deno observe.js more
(cd alternate && deno run --config project.json --cached-only --allow-read --allow-write=data --allow-run=./candidate-lykn,deno ../observe.js mapped)
deno run --no-config --allow-read=data,alternate/data score-imports.js
```

## Library author review

The [tested Option function](option-and-then.lykn) takes a value and
continuation. On all four routes it produced `retries=0` and `missing`.
Renaming the function and both call sites to `>>=` gives identical
results in this one-owner example. That does not solve dispatch.

On 2026-12-26 Duncan requested examples before selecting the declaration
syntax. Both sketches are open. The first is an association in the
type owner's module after the ordinary function definition.

```clojure
(implements Option (>>= and-then))
```

The second adds a clause to the ordinary function definition.

```clojure
(func (and-then A B)
  :implements >>=
  :args ((:Option :A) option (:function (:A) (:Option :B)) next)
  :returns (:Option :B)
  :body
  (match option
    ((Option:Some value) (next value))
    (Option:None Option:None)))
```

Neither compiles today. The separate declaration names the owner
explicitly, groups the correspondence and keeps the function ordinary.
The clause puts the relationship where readers find the code but
requires deriving the owner from the signature. Both require proving
the same type relation and rejecting conflicting implementations.
Only one declaration should be needed. Derive `>=>` from `>>=`.

The [author and interface probes](author-trial.tar.gz) have SHA-256
`c94f81ace4da7f3361a8880d9ae79ba6cc8265824938a3accf609b5e1527c690`.
Extract beside the lexical packet. The same observer accepts groups
`author` and `spellings`. With the same release build run
`deno run --config project.json --cached-only graph/probe.js`.
The existing JS module compiler accepts the relative checked Receipt
helper. It rejects the equivalent mapped edge, a stand-alone generic
composition producer, a symbolic helper and the plain higher-order
signature separately. The latter two use a dependency to exercise the
helper route. See `graph/output3.log`. These are JS module observations,
distinct from the four regular source routes. Native's resolved
specifier predicate also requires a relative JS path in 692c6bdd.

## Consequences for implementation

The consumer's lexical name selects an operation. The producer's verified
definition establishes its signature. When binding a context, the proven
nominal owner supplies its implementation. These three decisions must
stay distinct. An alias must not erase evidence. A later Deno import-map
change must never redirect a checked call to an unrelated implementation.

Use the [Project03 compiler work](../../../project03-language-evolution/arc21-lexical-composition/arc-plan.md)
to verify ordinary composition first, including a wrong-input diagnostic
and a substituted provider. Compare the already verified helper boundary
with the proposed higher-order export. Require an append-only evolution
of the existing proof. Preserve all
three local contexts as the next selection test. Only their owners may
supply continuation rules. Option and Result remain Project11 APIs.
