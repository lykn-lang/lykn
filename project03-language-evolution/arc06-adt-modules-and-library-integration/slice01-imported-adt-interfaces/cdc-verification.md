# Independent CDC verification — LI-01

**ACCEPT the technical LI-01 candidate at
3f20af81d561e7ef2c2dbd95220ccd976eb640cb.** The four reproduced defects in
the original c4e40516 candidate are corrected. No remaining blocking defect
was found within the admitted v1 contract and file-adapter scope.

Reviewer: independent context /root/m1_cdc, separate from implementers and
the coordinator. Prepared 2026-12-23 UTC. Private Book pin independently
checked: 4f85bf6b2d4ea469b4044d8da1c93205214bef48. Both source and Book were
clean at the final pin check. No product, Book, planning or Git changes by
this reviewer; authored helpers and generated evidence stay in this scratch.

## Candidate and products

Before tests, isolated each staged CLI and Public/browser build, dist and
classic product, so concurrent full gates could not replace tested inputs.
Final CLI SHA-256:
cbc640b2f60a00180b880d220086007850ab55848c88f328e55b03481e3677e8.
Final classic bundle:
7645348ed8571868f337f95aa3cb803192db89668318aa2f1e24bdd1ec02aef5.
See products-7.sha256, isolated-products7.log and final-product-pins.log.
Original and intermediate products/logs remain distinct. Large copied
compilers/products are intentionally omitted from the portable archive.

Executed with Deno 2.9.6, V8 15.0.245.2-rusty, TypeScript 6.0.3 on
aarch64 macOS. The coordinator's bundle measurement uses its separately
pinned Deno 2.7.7 toolchain; these are not mislabelled as the same tool run.
No network, Python, Node or handwritten JS helper tooling was used.
Every authored script/graph constructor/orchestration helper is Lykn;
JS files in this evidence are actual generated compiler output.

## Review and reproduced checks

Read the v1 contract, LI-01 assignment/ledger, integrated language guidance,
all changed implementation surfaces and both focused corrections. Source
review traced exact decoders, logical references, module and field closure,
lexical imported-owner installation, source/ESM route checks, lowering,
guards and nominal matching, declarations, local-file resolution and actual
dependency recompilation. Public source, embedded mirrors and staged files
were reconciled in the coordinator's exact-candidate hash receipt.

The frozen cohort is cohort-plan.md, hash
4c02320d59447917b7dd72a15e00998b3976fad55719c52474e76b6a36a12445.
staging-amendments.md records explicit scope refinements and Operator-approved
temporary 114688-byte cap, replacing the earlier cap rule without inventing
another budget change.

Final independent evidence:

| Evidence | Result |
| --- | --- |
| probes7-run.log | 164 observations, 41 per actual Public build, browser ESM, Public dist and classic compiler entrypoint; all expected |
| native-probes7-run.log | 42 native observations; all expected, including six identical multi-installation checks |
| supplement7-run.log | 10 additional observations; all expected: ungrounded reexport cycle, null-prototype data, duplicate JSON case key, native query instance and real Unicode field pipeline |
| final-native-controls7.log | Seven additional native negatives; all expected: arity/case failures in checked/stripped modes, inaccessible private guard in both modes and absent real ABI binding |
| runtime-run7.log | Six executed ESM routes, eleven identity/behavior booleans per route all true |
| private-runtime7-run3.log | Four paired native/Public graph-versus-no-graph producer comparisons; all expected |
| checked/types7.log | Real strict TS simple aliases and nominally incompatible second installation pass, including expected-error negatives |
| private7/typed/types7.log | Real private payload narrowing, hidden declaration exports and plain counterfeit payload rejection pass |
| checked/query-runtime7.log and unicode/runtime7.log | Real native query-instance consumer falls through to foreign; Unicode payload consumer returns cedar |

That is 223 final validation observations, separate from 66 runtime identity/
behavior booleans, four private producer comparisons and five strict TS
consumer files. Preparatory native check/compile pipelines and helper
compilations are not inflated into those denominators.

The controls establish:

- Exact v1 envelope and every record level reject missing/extra fields,
  unsupported versions/ABI/nodes, duplicate modules/declarations/cases/
  fields/specifiers, dangling refs, visibility errors, orphan modules,
  malformed actual export maps and normalized/escaped physical collisions.
  Public inert-data checks reject accessors without invoking their getter,
  invalid prototypes, sparse arrays and extra array properties. Valid
  null-prototype data admits. Native textual duplicate keys reject before
  object conversion, including caseExports.
- A direct import and renamed explicit typed forwarding preserve one original
  owner. Same URL aliases share namespace/token/case/singleton. Distinct
  installations, query and fragment instances keep distinct runtime tokens.
  Native static query rebasing and real execution also pass. A wrong-owner
  input cannot select the wrong match arm after assertions are stripped;
  checked guards reject it. Typed arity and case errors remain static in both
  modes. Ordinary shadowing and direct immutable alias use still compile.
- Producer discovery/check/compile does not execute the visible producer
  marker; actual runtime controls do. Native verifies adjacent source, actual
  emitted JavaScript and generated declarations. Changed JS, changed source,
  missing source, stale declaration and plausible absent ABI bindings reject.
  Real checked and stripped v1 products may mix for nominal ABI only.
  Actual source/byte comparison, rather than a sidecar/digest trust protocol,
  is the adapter mechanism; this review did not invent a supported receipt
  format or claim checked-helper proof.
- Private definitions close field references without acquiring runtime
  exports. Full imported guards diagnose unavailable nested owner tokens in
  both assertion modes. Graph-built native and Public private producers
  accept genuine values and reject plain fake private payloads. Their
  no-graph controls retain the established structural behavior. Neither
  private namespace/token nor the hidden declaration brand key is exported.
  Private nominal DTS now rejects counterfeit payloads and keeps its type
  and brand key out of imports while supporting public-field narrowing.

## Original defects and correction verification

Original c4e40516 native accepted a reexport with no graph edge. It also
nondeterministically failed identical two-installation checks (3/6 failed)
because local owner selection could choose a synthesized external declaration.
Correction 404ce3c0 confines local lookup to source declarations, validates
selected dependency closures and counts reexports/kernel escapes as routes.
Both fixes pass independent final replay.

Original private DTS implicitly exposed private Metadata and a non-runtime
brand-key binding and incorrectly described a graph-private nominal payload
structurally. Public graph producers also retained the flat private layout.
Corrections through 3f20af81 add explicit declaration export barriers,
private type-only nominal tokens and graph activation of private Public
owners. Real TS and paired runtime witnesses above pass. Historical failures
remain in review-checkpoint-c4-and-6.md, original logs and private negative
fixtures. The genuine graph-produced and fresh plain c4 producers are
separate controls, not interchangeable evidence.

## Row dispositions and remaining boundaries

| Row | Independent disposition |
| --- | --- |
| IM-01 | Accepted exact v1 readers/identity/closure/name/provenance and no-evaluation evidence within supported routes |
| IM-02 | Accepted native checked/stripped typed constructor, guard, match, alias, shadow and wrong-owner behavior |
| IM-03 | Accepted Public/browser strict ESM, classic compiler, no-leak and malformed-input evidence; established explicit-any route difference retained |
| IM-04 | Accepted local-file adapter and actual source/output/declaration comparisons, real alias/copy/query/fragment runtime identities |
| IM-05 | Accepted reproduced JS/TS/private-closure evidence; reviewed Chapter 16/guide delta and inspected coordinator Book receipts |
| IM-06 | Independent replay accepted; exact-candidate full-gate/hash/Book/size receipts inspected below. Their executions remain coordinator-attested |

The supported typed forwarding shape is an explicitly imported named owner
binding followed by exports. An ordinary bind alias does not synthesize a
new ABI export; its rejection is preserved and documented by coordinator
decision. Local ordinary immutable aliases still preserve known-owner use.

Public acceptance versus native rejection of an explicit :any parameter
without fallback is an established documented route difference, independently
compared with local release behavior. Portable examples must keep the
fallback. This review does not silently change wider exhaustiveness policy.

The native file route is strict .lykn with explicit graph, relative .js/.mjs
dependencies and adjacent authoritative source and generated declarations.
It rejects user-macro evaluation, package discovery, incompatible producer
selection and path overrides. Pure Public/browser calls validate data/current
source; their trusted caller owns actual dependency association. Do not
promote a Public graph-only success to file-adapter evidence.

Classic compiler execution was under Deno global eval, not a browser GUI.
No separately authored embedded-runtime integration or fresh Book rendering
was executed by this reviewer. The coordinator's actual full-suite and
Book evidence was inspected, not relabelled as independently run. Source
and current receipt pins are local; no remote ref/publication check occurred.
No LI-02–06, generic/v2 M1 delivery, M2 helper proof, M3 rehearsal, release
integration, publication, human acceptance or default producer change follows.

## Coordinator receipts independently inspected

At the exact final candidate, inspected target/li01/check-7.log
(1923 tests plus 121 steps, 499 documentation tests, all checks passed);
publishing-7.log (publishing pipeline tests passed); reconfirm-7.log
(CLI/classic/source/embedded/build/dist pins OK); fence-7.log
(six Book fences passed); ex-5.log (actual compiled Chapter 16 alias
declarations and strict TS witness); book-build-3.log (HTML and EPUB);
epub-3.log (archive integrity); size-7.log (114091 gzip bytes against
Operator-approved 114688, 597 bytes remaining).

These are inspected execution artifacts from the coordinator. My acceptance
rests on independent source review and the reproduced focused cohort plus
honestly attributed full-gate receipts. It does not claim another full-suite
run or Operator disposition.
