# M2 S01 · Proof for an imported call

The private compiler combines Public `31950a46` and native `6f2774dd`.
The implementation starts from the named import and traces it through
the actual defining export and the rebuilt closure. An alias carries the
same callable identity. Rebuilding the module gives the checker its
source body and the products against which to check the current inputs.
Serialized callable metadata alone cannot establish the proof.

For this first profile, use a separate synchronous fixed-argument helper
with explicit types. Its expression returns qualified constructors or
singletons through total conditionals. Check every branch under the
declared type variables, even if the caller supplies a literal condition.
A real call fixes a fresh application. The runtime owner token still
identifies only the family. The selected field remains usable while its
evidence survives effects and scope changes. A declaration cannot
recreate a lost field fact.

| Row | Result in the assigned profile |
| --- | --- |
| HP-01 | Both exits and rigid payload obligations checked. Unsupported and malformed producers rejected before use. |
| HP-02 | Original binding preserved across direct, renamed and forwarded calls. Mode, stale products and distinct installations checked. |
| HP-03 | Correct applied matches, missing variants, wrong fields, alias invalidation and lexical controls independently exercised. Ordinary foreign fallback demonstrated. General open-match limitations recorded separately. |
| HP-04 | Real ESM in both native modes and checked JS routes. Staged declaration clients distinguish applications. |

See [independent review](cdc-verification.md), [corrections](cdc-retrospective.md)
and [composition](../slice02-composition-and-teaching/closing-report.md).
The [CC packet](artifacts/implementation.tar.gz) holds the native and JS
reports. The [CDC packet](artifacts/independent.tar.gz) contains the
independent Lykn drivers, generated fixtures, mismatches and final
observations. The [composition packet](../slice02-composition-and-teaching/artifacts/composition.tar.gz)
holds the coordinator's pins, failed attempts and additional controls.
Use [replay](../slice02-composition-and-teaching/replay.md) for the checks.
