# L3 migration census · initial pass

The [promotion receipt](../../arc15-frozen-outer-adt-producers/artifacts/promotion-receipt.md)
pins compiler `51bc61c1399a39a6bac515b865c99489242cccda` and Book
`cbe9970732d2a6f570c2abfdf5af66794b8f5370`. The census started after
planning `ebbc69cd` reached GitHub. See the [census scope](migration-census-plan.md).

## Tracked inputs

The real Public reader parsed **1,499 chunks from 873 tracked files**
using the same fence extraction rule as the L2 census. It reported zero
reader errors in that population.

| Population | Parsed chunks | Chunks with a direct generic declaration | Raw unquoted `match` heads | Raw conditional heads |
| --- | ---: | ---: | ---: | ---: |
| Promoted compiler and library source | 430 | 0 | 96 | 20 |
| Promoted compiler documentation fences | 519 | 4 | 23 | 5 |
| Promoted Book fences and tooling source | 549 fences + 1 tool | 16 | 57 | 7 |

The file denominator is 430 compiler source files, 66 compiler
Markdown files, 376 Book Markdown files and one tracked Book helper.
This is a source census. A raw head spelling can be a locally bound
function or an intentional negative. The census found no chunk
containing both a direct generic declaration and an unquoted match
or conditional head in that population. The counts cover only these
tracked inputs and extracted fences. Full generated, imported and
embedded-source coverage remains a separate census step.

The HTMX port's seven tracked `lib/htmx` sources at
`8962135d71f1649ce8ccf03eec04c46b12ed92ff` all parsed. Their narrow
reader pass found zero direct generic declarations and zero raw match
heads. The parallel all-Markdown compiler pass included 524 fences,
while the documented docs/skills scope above included 519.
Both readers found 549 Book fences.

The embedded-source manifest has 378 candidate Rust and JavaScript
paths. The first pass did not extract and parse that whole population.
The reader receipts locate source files and fence openings. They do
not establish exact spans for every parsed head within a chunk.

Four tracked fixtures also completed real expansion. They cover
macro hygiene, the structural macro path, shadowed match heads and
data types. Counts after lowering are useful for discrimination,
while transformed match forms can disappear from the expanded tree.
This sample leaves full macro provenance inventory open.

The three Canopy browser scripts at committed `sse+htmx/main`
`0eae82015a8965c1ea714356e0656af950d8ea06` contained no direct type
declarations, match or conditional patterns, or macro forms in the
independently reviewed tracked inputs. The promoted CLI checked and
emitted all three. The scope is the committed campaigns, login and
stream scripts. It excludes app operation and untracked assets.

## Executed observations

The five routes were native check, checked and stripped native emission,
strict staged Public and the staged browser compiler API. The promoted
compiler ran 205 route observations across 25 witnesses, selecting v2
only for fixtures with an eligible local owner. The exact published L2
compiler `c11e41bf` ran the same 25 sources through 125 ordinary-profile
observations. Its native binary and staged expander matched the earlier
[release preflight](preflight.md) digests. All 125 summaries matched the
promoted compiler's ordinary-profile compile disposition, primary
diagnostic and runtime result.

| Witness | Existing promoted behavior | L3 migration priority |
| --- | --- | --- |
| Complete applied match in a typed-formal explicit return, as `(do (return (match ...)))` | All routes accept it in both profiles. Each emitting route prints 14. | Preserve this accepted source while authenticating applied arguments and substituting the field type. |
| Missing sibling in the same explicit-return position | All routes compile it. The emitted program raises `match: no matching pattern` on the absent case. | Move the missing sibling into a static diagnostic and record a new rejection for any affected source. |
| Complete applied match in implicit tail position with a typed formal | Public and browser emit 14 in both profiles. Native stops at a generic owner/constructor alias diagnostic. With a missing sibling, the Public and browser output fails at runtime. | Keep this route asymmetry as a receiving regression witness. |
| Applied statement, binding and call-argument matches | For the sampled direct local subject, both profile variants stop at generic owner or argument inference diagnostics. | These are newly usable positions in L3 rather than migrations of accepted code. |
| Applied explicit return promises a string and projects a numeric field | Check accepts. Checked output, Public and browser raise a return `TypeError`. Stripped native prints 7. | Verify static field evidence and its rejection in both assertion modes before claiming typed projection. |
| Reflective payload replacement before the accepted explicit-return match | Ordinary checked/Public/browser output raises the return type error and stripped prints `changed`. Frozen output retains 7. | Keep real writes and opaque effects in the proof. Apply the separate nested-reference invalidation rule. |
| Qualified open host fallback and structural control | A monomorphic qualified match sends a forged tag to fallback while the structural pattern reads it. Native accepts the generic-owner fallback and enforces it for the `:any` formal. Public and browser stop earlier on that generic fixture. | Preserve host fallback without deriving a concrete field type from the tag or static owner candidates. |
| Macro, quote and shadowing controls | A real monomorphic macro emits and runs its match. An uninvoked quasiquote and a shadowed function named `match` execute the surrounding ordinary code. The generic macro case hits existing earlier gates. | Carry macro provenance and lexical role through classification. Treat template data and shadowed calls as separate populations. |
| Conditional and raw kernel controls | Monomorphic `if-let` and `when-let` pass. Their applied examples reject. The tracked raw kernel `main.lyk` checks, compiles and runs. The separate `patterns.lyk` default-parameter form hits the same existing native binding-plan diagnostic on both pins. | Keep conditional admission and raw kernel limitations in their own lanes. |

The verified Book sample shows a mutable nested reading carried by the
selected frozen outer case. It runs on the same compiler as the
explicit-return mutation control, so those two observations distinguish
stable field slots from current inner payload evidence.

The calibrated explicit-return probe uses a statement-bearing `do` body.
The initial single-expression return and naked runtime quote probes are
kept separately from the supported syntax checks.

## Receiving gate

The report separates genuine accepted behavior from source candidates,
already-rejected examples and incidental runtime failures. These first
observations define what Slice 01 must preserve or intentionally tighten.
The first pass identified no verified production source requiring
migration within the observed direct-source population. The runtime
replay still shows a compatibility decision for accepted applied
returns and a cross-compiler difference for tail positions.
Migration priorities still need review against the actual classified
source corpus and remaining macro-expansion provenance. L3 source and
Book edits require the separate Slice 01 authorization.

The [focused replay](migration-census-evidence/README.md) includes the Lykn
drivers, exact route observations and baseline summaries. The
[independent review](migration-census-evidence/independent-review.md)
distinguishes its source cross-checks from the focused compiler runs.
