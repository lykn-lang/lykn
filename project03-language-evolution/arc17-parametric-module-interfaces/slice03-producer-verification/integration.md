# S03 private compiler verification

Reviewed source `86eccc3633abb76abc2061177de87835f9fb7fba` on
`codex/p03-a17-m1`. All three commits descend linearly from
[the promoted reader](../artifacts/reader-promotion.md).
Rechecked the compiler, planning and Book heads before each Git
checkpoint. This work has no release, package or Book promotion.

| Checkpoint | Implementation | Evidence |
| --- | --- | --- |
| `7584198f` | Source and product verification on one strict unit | [Direct builders](direct-builds.md) |
| `09e42406` | Applied owner graph, known runtime checks and branded declarations | [Generics](generic-builds.md) |
| `86eccc36` | Complete reachable products, typed forwarding and revalidation | [Closure contract](closure-contract.md) and [replay](replay.md) |

## Final gate

The [coordinator packet](artifacts/final.tar.gz) has SHA-256
`593bcd7b2b1d1c2a2de701ff9299473a296c69b841b13380f60cf48434cfda29`.
Its 21-file source manifest has SHA-256
`8517d49f30b62670377e7a1bed181bc37f3fe7afd82af3ca58bda83f30650d80`.
The file set equals the entire release-to-candidate Git diff.
The manifest was checked before and after the gates. The 18 product
pins also matched after rebuilding. Fresh extraction reproduced the
stage comparisons, both real ESM consumers on native and Public files
and strict TS on the native declarations.

| Local check | Observation |
| --- | --- |
| make check | Build, formatting, lint and integration tests passed. Rust reported 122 top-level, 297 CLI and 1,476 library unit tests |
| JS and Lykn | 1,942 passes with 121 steps |
| Documentation | 499 passes plus six Chapter 16 Book examples |
| make test-publishing | Passed locally |
| Browser | [In-app coexistence, diagnostic, size and replay](browser-check.md) |
| Prior interface readers | All 53 cases and four supplemental cases matched the S02 logs byte-for-byte in both stages |
| Native and Public | Same direct interfaces on 14 products, including the binder collision. All 18 reachable graphs across five closure scenarios agreed after pairing modules by ID |
| Physical exports | Direct and two-hop imports share one identity. Another installation, query and fragment each have distinct tokens, constructors and singletons |

## Failures and corrections

Keep native compiler development failures and the focused tests in
native/pv03*. The invalid cycle needed the detached leaf removed for
the intended ungrounded binding check. The staged external fixture
ran separately and its test source is archived. Only self-contained
regressions belong in the permanent suite. Early Public fixtures also
hit detached modules and a missing export before the intended checks.
See the archived public/pv03* runs.

[Correction 02](correction02.md) aligned normalized external lookup
across both hops. It preserves exact local bindings. The first Public
candidate is recoverable from lead/public-prelookup.tar.gz and its
source manifest. The ordinary barrel preserves the value but fails
the companion-binding probe, which succeeds on both final producers.
The [earlier correction](correction01.md) and its failed namespace
checks are in the direct-build record. No correction changed the
budget, added dependencies or opened ordinary generic imports.
