# Integrated replay

2026-12-20. Compiler `c2fdff160fb5e300373de03630dc3b5181bb5b9a`, Book `262e1d3e703366db39dd9feee9a5483d8db22d72`. The Public implementation is `ef62924e`. Its first full run failed the M6 canonical-to-embedded comparison on classifier.js. All four changed JS modules in the embedded tree still carried the S05 implementation. Commit `f26707a5` copies their canonical bytes. The independent build directory dropped the debug and release lykn-lang artifacts and rebuilt both profiles. The real cold-cache test passed on the rerun, including canonical, checked-in and materialized bytes. A subsequent [independent review](abrupt/README.md) found one more missed diagnostic. Commit `c2fdff16` unifies the test for abrupt completion in the canonical and embedded implementations. The checks below cover that correction.

## What ran

| Check | Result |
| --- | --- |
| Repository `make check` | Build, lint, Rust tests, 1,826 tests with 121 steps, 491 documentation tests passed |
| Native input replay | 430 sources, 387 accepted and 43 rejected. All 985 prior documentation inputs retained, 954 emitted modules. Only 84 stderr order changes. |
| [Paired input comparison](delta.json) | Seven new compile-fail blocks. Optimized replay of 430 sources and 992 documentation inputs had 69 stderr order changes, no other differences. |
| Strict JS input replay | The same 430 sources and 985 prior documentation inputs yielded 1,236 accepts and 179 rejections. No changed decisions. |
| [Initial 471-program suite](wide-final.tsv) | 212 common accepts, 253 common missing-case decisions, five common owner errors, one intentional native-only explicit `:any` diagnostic |
| [Final 620 decisions](extended-built.json) | Built and staged `lykn(source)` and browser `compile` agreed on 280 accepts, 332 missing-case errors and eight owner errors. The [in-app run](../browser-verification.md) agreed. |
| [Independent replay](independent/corrected-summary.json) | All 620 decisions through native and both JS routes. All 280 accepted Public programs ran twice, with 560 matching runtime results. |
| Emission | 584 non-strict outputs and 260 accepted outputs each from strict JS and the browser entry were byte-identical to their S05 baselines. |
| Package delivery | Real build and dist, staged htmx module check, five [singleton](singleton-package.tsv) and five [choice](join-package.tsv) package checks including consumers |
| Earlier controls | [70 binding](binding-routes.tsv) and [125 singleton and choice](flow-routes.tsv) observations on both built and staged surfaces. Rejections stop before execution. [21 expansion](expansion.tsv), [12 branch](branches.tsv) and [27 effect](effects.tsv) observations passed. |
| Mutation | [42 executions](observations.tsv) passed. The [S04a/S05 mixed reset](composed-reset.json) passed again. |
| Reader | 30 Book blocks across seven pages using `--fence lisp`. Guide 05 passed 30 blocks using `--fence lykn`. Seven exact negatives, a separate open-parameter probe and both [rendered editions](reader/receipt.md) checked. |
| Pinned size | Deno 2.9.6 and esbuild 0.27.4. The final production build measured 315,530 minified bytes, 90,911 gzip bytes. The cap remains 92,160, leaving 1,249 bytes. S05 measured 86,799 gzip bytes. |

## Comparison details

Use [the construction notes](../expanded-checks.md) to regenerate the inputs. The committed data includes the observed output of [the replay driver](../replay-public.lykn). Built and staged copies compared equal. The larger emission and corpus outputs are reproducible from the pinned sources. Their matched SHA-256 digests were:

| Output | SHA-256 |
| --- | --- |
| 620 decisions | `ada7743e0b869468730252afe60f83e4f8d1df8beeaca60b137d8fa0c4dc1db9` |
| [Emission comparison](../emission.lykn) | `8c18f14fcff13346cf6c6ea4fc45d3d616006d5281f96fcebdc241b9966edf08` |
| [Public population](../public-census.lykn) | `604b66a63b58e269b56b61bec43fb548c2574343033484ba831633d0132ea97c` |

At depth 16 the final [module alias](last-joins.json), [lexical match](last-let.json), [returned lexical result](last-ret.json) and [unproved module binding](last-open.json) probes took 7, 10, 8 and 7 ms respectively. Use these as local observations. The structural check is that completed bindings cache a negative result as well as a positive one and that a choice shares its incoming values.
