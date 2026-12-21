# Independent F1.1 verification

**2dc2e057 is not accepted.** Final source-directed scope probes reproduced
one native scope-isolation defect in two directions, with six failed semantic
route checks. Earlier prepared acceptance passed; that narrower result does
not override the additional counterexamples.

## Pins and input stability

Compiler: 2dc2e0578ee632dd46e5a0d3f13b6216729ab54f.
Book: 68939ec3055381eb5b3459dbe4bca78df8f87fe3.
Baseline compiler: c11e41bf88dc3ad737304cb107819621aca9a437.

Actual candidate executable: ../verified/lykn, SHA-256
b18cc76c72b8bdad9efd71c626db3de3222cf426572e67370e39435d9e0d724a.
Actual Public/browser imports: ../verified/staged/project.json and staged
packages. All 164 candidate/baseline built-input fingerprints matched before
and after execution. Manifests: target/2dc2e057-{before,after}.json.
No product builds, source edits, Python, mocks or handwritten JS helpers were
used by CDC. Every authored driver and fixture generator is Lykn; compiled
helper output stays in target/. Strict/sloppy probes execute real emitted
writer bytes in ESM and the genuine Function constructor.

## Actual results

| Check | Result on exact immutable candidate |
| --- | --- |
| Prepared 25-source matrix, default | 125/125 route checks pass |
| Same 25 sources, selected frozen profile | 125/125 route checks pass |
| Matrix executions | 168 actual emitted programs pass |
| Strict/sloppy writes, both profiles, four routes | 16/16 executions pass |
| Independent module owner/singleton identity, both profiles | 8/8 executions pass |
| Native malformed selections | 12/12 reject |
| Public/browser malformed selections | 12/12 reject |
| Same-process profile sequence and post-error defaults | 20/20 emitted programs pass |
| Fresh default bytes versus c11 and repeated fresh candidate | 100/100 source/route comparisons equal; 300 real compiler invocations |
| Two added source-directed scope probes | 10 route checks; six native failures, four Public/browser passes |

The prepared matrix proves actual descriptor flags, ordinary prototypes,
protected local brands, shallow reference sharing, reconstruction, singleton
and fielded instance identity, genuine changed descriptor/prototype attempts,
argument evaluation order, checked failure before escape and strip policy,
selected versus unselected/flat owners, direct/alias/symbol write rejection,
reflection-before-write, host/owner/parameter/catch shadows, held exports and
applied owners, held user macro invocation and allowed unused definitions.
All 40 expected matrix rejection diagnostics had the intended semantic
category (forbidden write, held macro, public export, or monomorphic owner).
Warnings were retained and were not accepted as rejections.

## Blocking finding: native lexical facts leak across functions

The exact source in
target/2dc2e057-scope/nested-local-does-not-taint-outer.lykn declares an
ordinary outer `recorded` object. An uncalled function separately binds a
selected Reading case to its own local `recorded`. A later same-type write
to the ordinary outer object must succeed. Native check, checked compile and
stripped compile instead reject it as a Reading constructor write. Public
and browser both compile and execute it correctly; accepted c11 also passes
all five routes. Raw route evidence is adjacent in observations.json.

The converse in
target/2dc2e057-scope-loss/inner-shadow-does-not-erase-frozen-outer.lykn binds
the outer `recorded` to a selected Reading case. An uncalled function has an
ordinary object parameter of the same spelling. After Object.keys reads the
outer value, a direct same-type outer write must be statically rejected.
Native check and both compile routes accept it; both emitted products then
throw the genuine read-only TypeError. Public/browser reject correctly.
The shadow and unused-function lints do not satisfy the required rejection.

This matches the committed source design: ProducerScope derives Clone while
the new frozen_instance_bindings and namespace_aliases maps are Rc<RefCell>
maps indexed by raw spelling; nested function scopes can mutate the enclosing
map. Permanent producer capability must survive observation/escape while
remaining attached to the correct lexical binding. This is one defect with
two observed consequences, not two unrelated language decisions.

## Source and Book assessment

The selected profile boundary otherwise follows F1.1: native authored and
resolved declaration identity; closed CLI choice restricted to check/stdout
compile; strict private monomorphic owners; public owner/case export held;
freeze before factory escape via captured hosts; no changed default emission.
Public passes the declaration occurrence into its existing nominal owner
context. The prior raw-macro gap is explicitly held. The final browser run API
explicitly rejects profile options as compile-only, closing silent discard.

The two changed Book chapters correctly label a private trial, retain the
ordinary writable producer, use separate scratch output, and explain the
unchanged mutable referent and reconstruction. This CDC reviewed source;
parent owns paired runnable Book, actual classic browser, render, size and
full-gate evidence. Their results are not counted as independent reproduction.

No promotion recommendation is made. Re-pin corrected native artifacts and
rerun the complete suite including both scope probes before acceptance.
