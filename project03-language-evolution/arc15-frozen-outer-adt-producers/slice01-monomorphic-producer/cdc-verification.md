# Independent F1.1 verification

**PASS for the isolated local monomorphic producer checkpoint.** No remaining
blocking finding in this independent pass. Compiler
e286159c1467e76f706764788be8a72add3c7a8c fixes both reproduced lexical-scope
regressions from rejected 2dc2e057. This is not completion of F1 exports,
declarations, applied producers, migration or the L3 prerequisite.

## Pins and stability

| Input | Exact value |
| --- | --- |
| Compiler | e286159c1467e76f706764788be8a72add3c7a8c |
| Book | 68939ec3055381eb5b3459dbe4bca78df8f87fe3 |
| Baseline compiler | c11e41bf88dc3ad737304cb107819621aca9a437 |
| Actual candidate binary | ../verified-final/lykn |
| Binary SHA-256 | a449a352a8ae55ab89e2fc0cd34c0b1b0ced9469691e8c39ea0865e7020be4a1 |
| Public/browser config | ../verified-final/staged/project.json |

All 164 actual candidate/baseline built-input fingerprints match
[before](artifacts/replay/independent/target/e286159c-before.json) and
[after](artifacts/replay/independent/target/e286159c-after.json). Execution used the
isolated verified-final copies, while parent-owned gates could use workspace
targets independently. CDC made no repository edits or builds. All authored
fixture, orchestration, JSON and analysis logic is Lykn; generated output is
confined to target/. No Python, mocks, fake CLIs, or handwritten JS helpers.

## Independently reproduced results

| Check | Actual result |
| --- | --- |
| 27 sources × five routes, current profile | 135/135 semantic route checks pass |
| Same 27 sources, selected frozen profile | 135/135 semantic route checks pass |
| Emitted matrix programs | 180/180 executions pass |
| Required primary rejection categories | 45/45 correct |
| Strict/sloppy writes, both profiles, four executable routes | 16/16 executions pass |
| Independent-module owner/singleton identity, both profiles | 8/8 executions pass |
| Native malformed profile selections | 12/12 reject |
| Public/browser malformed selections | 12/12 reject |
| Same-process profile sequence and every post-error default | 20/20 emitted programs pass |
| Fresh default bytes against c11 and repeated fresh candidate | 108/108 source/route comparisons equal; 324 real compiler invocations |

The five matrix routes are actual native check, checked native compile,
stripped native compile, strict Public compile and browser compile. Successful
products execute in Deno. The matrix covers actual descriptor flags and owner
brands, ordinary prototypes, fresh fielded instances and singleton identity,
genuine changed descriptor/prototype operations, argument evaluation once and
in order, checked rejection before escape and existing stripped behavior,
shallow payload-reference sharing and reconstruction, same-type direct/alias/
symbol writes, reflection before a write, host/owner/parameter/catch shadows,
unselected qualified and legacy flat owners, held applied owners and exports,
held user macro calls and allowed unused macro definitions. Semantic diagnostic
categories distinguish forbidden writes and held macro/export/applied lanes;
warnings are retained and are never counted as rejection evidence.

The writer probe compiles a real producer and a real Lykn assignment writer.
The same emitted writer bytes execute as ESM strict code and through the real
Function constructor as sloppy code. Frozen strict assignment throws TypeError;
sloppy assignment retains the old value without throwing; current-profile
assignments replace it. Independent Reflect operations report failed frozen
writes. Identical descriptor/prototype operations are positive controls;
genuine changes provide the negative witnesses.

Same-process isolation is judged by the actual default/selected/default output
sequence and defaults following every malformed choice. Generated-name byte
differences within a process are informational. Separate fresh processes prove
default byte stability and equality to c11. All four executable routes are
included in the byte control.

## Corrected finding and final source review

Rejected 2dc2e057 shared raw-name frozen-instance and namespace-alias maps
across ProducerScope clones. A local constructor binding could falsely taint
an ordinary outer object, and an inner parameter shadow could erase an outer
frozen fact before reflection. The
[rejected review](artifacts/replay/independent/rejected-2dc2e057.md)
and exact observations for
[outer taint](artifacts/replay/independent/target/2dc2e057-scope/observations.json)
and [outer fact loss](artifacts/replay/independent/target/2dc2e057-scope-loss/observations.json)
preserve the failed evidence.

The bounded correction changes those maps to owned HashMaps, so ordinary
ProducerScope cloning isolates lexical entries. Shared diagnostic collection
remains shared intentionally. The only other changed source file adds the two
exact native regression tests; no runtime representation or Public change is
part of this correction. Both fixtures now pass all five routes in both
profiles as part of the full 27-source matrix.

The final selection/emission boundary fits F1.1: native original and resolved
declaration identity; closed CLI profile on check/stdout compile; strict private
monomorphic owners; public owner/case exports held; completed case frozen
before factory return through existing compiler-owned host capture. Public
passes the selected declaration occurrence into the existing nominal owner
context. User macro invocation is explicitly held. Browser run explicitly
rejects producer options as compile-only. Default products remain byte-equal
to the accepted release control.

Book source at 68939ec correctly identifies the private trial, retains ordinary
writable behavior, uses separate scratch output and explains mutable referents
and reconstruction. Parent owns runnable Book fences, actual classic browser,
render, browser size and full-gate evidence; these are not counted as CDC
reproduction. This assessment establishes the independent F1.1 gate only and
does not authorize promotion or claim the later F1/L3 composition gates.

## Raw evidence and drivers

The [default](artifacts/replay/independent/target/e286159c-default/observations.json)
and [frozen](artifacts/replay/independent/target/e286159c-frozen/observations.json)
matrix reports are retained with the writer, module identity, malformed
inputs, API isolation and fresh-byte reports in the [evidence directory](artifacts/replay/independent/target/).
See the [machine assessment](artifacts/replay/independent/target/e286159c-assessment.json).

Authored drivers are cases.lykn, verify.lykn, compile-public.lykn,
writer-probe.lykn, extra-probes.lykn, api-isolation.lykn, compare-fresh.lykn,
run-suite.lykn, fingerprint.lykn and assess-evidence.lykn. The
[driver directory](artifacts/replay/independent/) holds those sources.
The immutable pin and artifact paths above are the inputs needed to
reconstruct this run.
