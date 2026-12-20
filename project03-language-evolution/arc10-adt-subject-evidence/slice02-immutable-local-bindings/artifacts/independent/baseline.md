# S02 independent preflight and repaired census

2026-12-20. CDC `/root/evidence_cdc`; governing opening planning `ea7f1cd3`.
This records investigation and test oracles, not slice acceptance. No S02
candidate has yet been reviewed. All authored files are under this scratch
root; the repaired source/Book inputs were read without modification.

The input pair is clean compiler `4c39dd12b4c6644abed9cb35ad0199713c5024ce`
and Book `948f24361ce2e51fd5b2c6a7f75d28f80966dd73`, using the prior independent
`repair/cdc/source` and `repair/cdc/book` copies. A new isolated source copy
under `s02/cdc/source` carries only the retained test-only observer patch,
successfully applied and rebuilt with locked/offline Cargo. Its native and
real extractor tests consume actual inputs and write reports under this root.
The copied baseline CLI has SHA-256
`bffed6d21548c0856fb4dae33e10a9d023448ed338a2e072969aac72260cbf9e`.
Deno 2.9.6, its independent cache and the embedded compiler's XDG cache are
local to this root. No mock, fake CLI, substitute script or generated-JS edit.

Fresh Git enumeration and the real CLI extractor produced 430 tracked source
inputs and 409 documents yielding 976 compiler inputs. Both native observer
requests were executed independently on the repaired analysis.

| Population | Complete | Stage exclusions | Root | Nested | Fallback | No fallback |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 430 sources | 412 | 1 classify, 17 expand | 9 | 76 | 74 | 11 |
| 976 examples | 969 | 1 read, 5 classify, 1 expand | 26 | 34 | 37 | 23 |

All 145 unit/root/path identities are unique. Eight constructor-binding
observations comprise five qualified fielded sites and three excluded legacy
Book §10.4 sites. The five qualified IDs are source ADT semantic fixture roots
39, 40 and 48 at path [2], Guide 00 block 46 root 3 path [1,1], and new Book
§10.6 block 2 root 2 path [2,0,1]. The getter-sensitive source sites have
wildcards; Guide and Book sites list their complete families. This is a
provenance inventory, not an exact future diagnostic count. The observer's
span correlation is a heuristic and is not the production S02 identity rule.

The arbiter separately owns cold actual-CLI acceptance and prospective corpus
comparison. No CLI acceptance record was synthesized to construct these
requests. `make-observation-requests.lykn` explicitly enumerates real tracked
inputs and uses the real extraction output; `summarize-observations.lykn`
checks unique identities and records every stage exclusion.

`replay-immutable.lykn` is a 65-case independent semantic oracle. The repaired
baseline phase (`before`) passes all its existing-behavior assertions on
native check, both emissions and strict Public/runtime. The `after` contract
requires complete-family diagnostics through immutable names in all three
retained positions, while unsupported flows and prior policies stay distinct.
The same baseline is also run as `release-red` against those prospective
oracles. The final 65-case red replay has exactly 81 expected failures across
27 intended diagnostic changes; the eight added defensive controls preserve
their existing outcomes. Rejections must contain the exact intended missing-case,
wrong-owner or explicit-any diagnostic, rather than merely returning nonzero.
Public remains a measured unchanged control until S06.
The final extra control separately checks that a simple payload member read
does not expire its protected local origin.

`replay-repair-preservation.lykn` retains all 23 S01a controls as a separate
backstop. Its repaired baseline also passes with zero failures. The prospective
native oracle explicitly changes only the named partial and two proved
wrong-owner cases; Public keeps its previous runtime outcomes. Direct subjects,
expression lets, scoped annotations, destructuring, getter/guard effects and
scope re-entry retain their measured behavior. Both old input clones remain
Git-clean after these runs.

For the requested representation review, actual `dsymutil` plus `dwarfdump`
on the independently built repaired CLI reports SExpr size 80 bytes, alignment
8. The baseline debug receipt is `target/baseline-sexpr-dwarf.txt`; exact
candidate layout and normal-stack tests are still pending. No authored Rust
layout helper or alternate implementation was introduced.

Effect expectations were clarified directly with the arbiter: a call cannot
affect an unescaped lexical origin it cannot access. An unknown call involving
x expires x and its aliases, but does not expire independently constructed y.
Executable captures, including forward captures exposed through a getter,
are conservative negatives. An unrelated getter remains a positive. Argument
matches precede call-body effects; an earlier argument can escape an origin
before a later argument matches it. Constructor argument effects precede the
fresh result, so the newly constructed value can establish a fact afterward.
The direct-eval/producer invalidation boundary remains independently preserved.

The original macro-shadow specimen used a quasiquoted keyword object. Check
accepted it, while both native emission and Public rejected `obj: expected
keyword at position 0`. That pre-existing phase gap is retained in
`target/before-quasiquote-obj.json` and the minimal source at
`target/quasiquote-obj-phase-gap.lykn`, and was reported to the arbiter for
separate routing. The runnable binder/span control constructs a real Object
and assigns its Alpha field; it does not rely on the failed keyword form.

Raw requests/reports and current transcripts are in `target/`. Retain these
Lykn helper sources and the final independent receipt when transferring durable
evidence. Full compiler gates and canonical planning edits remain arbiter-owned.
