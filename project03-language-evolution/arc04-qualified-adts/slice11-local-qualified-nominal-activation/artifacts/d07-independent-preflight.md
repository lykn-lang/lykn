# S11 migration independent CDC preflight

2026-12-17. Sol 6.1 High CDC; diagnosis and bounded scratch research only.
No product/plan edits, Git identity edits, ref writes, commits, Python, mocks,
fake CLIs or substitute implementations. All authored replay logic is Lykn.
The one experimental change below is a compiler-source prototype in an archived
scratch copy, not a research implementation of compiler behavior.

## Verdict

Private corpus/Book migration can proceed within its authorization. Do not
accept final S11 LQ-05, integrate or release the candidate while the actual
browser budget fails. The failure is already present on the rebased D05 parent,
but the latest live release passes. It is inherited by the migration delivery,
not inherited from the current public release. Bridge activation needs a separate
compiler assignment after the owned D08 corpus work, especially the actual named
flat-export boundary. No product ABI choice or S13 optimization is accepted here.

## Pins and inspected contract

- Compiler D06: ce45825269290288f3f117d3f568bdff4b4f7753; source worktree
  `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-s11-local-qualified-adt/0.6.x`.
- Latest live compiler pin supplied by root and read from local object database:
  d91e3ba6443bb05c9a5d5d31a18b7a6510bc5b57.
- D05 rebased parent: 275dfcb6979be94dbfb1befc3ea2ad9bdf5d37b1.
- Historical meter baseline: 4b9546cdba6bdcd4e5dd82d7cdf6cf58da9edde0.
- Book private ff5d438984111d050e67e5e2c6b513618538a6d6 and live
  a3da36ad895aeb5d51cbb3e336c77e483fc47b3f are supplied pins; this review does not
  independently review Book deltas or supersede peers' current census work.
- Read complete S11 plan v1.11, ledger, D04 and D06 prompts, prior migration gate
  replay and D06 independent review. D04 explicitly calls the use-triggered
  activation temporary, to be removed during corpus migration. D06 explicitly
  excludes annotation-only activation and retains inline/export/raw/lax/fragment
  limits. S11 LQ-05 explicitly requires browser budget. S12 retains public ABI;
  S13 retains private typed trusted-initialization purity provenance.

## Personally executed bundle checks

Official root-provided pinned Deno `/private/tmp/lykn-s11-migration/ci-deno/deno`
reports 2.7.7, V8 14.6.202.9-rusty, TypeScript 5.9.2, aarch64-apple-darwin.
Other local runtime `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` reports 2.9.6.
All runs use the canonical current `scripts/bundle-size.js`, project.json and
committed lockfile, real esbuild and astring. No meter/config/lock diff exists
between latest live and D06. Source-only archives are real git archive exports.

| Source | Raw | Minified | Gzip, 2.7.7 | Gzip, 2.9.6 |
| --- | ---: | ---: | ---: | ---: |
| Historical fixed baseline | 217692 | 105439 | 27906 | 27906 |
| Latest live d91e3ba6 | 594944 | 276567 | 79132 | 79132 |
| D05 rebased 275dfcb6 | 620749 | 288615 | 82770 | 82770 |
| D06 ce458252 | 635347 | 294656 | 84362 | 84362 |

D06's real canonical `make bundle-size-check` exits 2 on BOTH runtimes,
prints baseline 27906 and hard-fails above 81920. D06 is 2442 bytes over
ceiling, 5230 above live; D05 is already 850 over; D06 adds 1592 above D05.
This is a local macOS arm64 run with CI-pinned runtime, not a Linux CI result.
Do not substitute the older documented macOS gzip constants for actual results.

Exact D06 canonical command (working directory compiler D06 checkout):

```sh
PATH=/private/tmp/lykn-s11-migration/ci-deno:$PATH DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno TMPDIR=/private/tmp/lykn-s11-migration/cdc make bundle-size-check > /private/tmp/lykn-s11-migration/cdc/d06-canonical-check-2.7.7.log 2>&1
```

Latest live full archive was exported by:

```sh
git archive d91e3ba6443bb05c9a5d5d31a18b7a6510bc5b57 | tar -x -C /private/tmp/lykn-s11-migration/cdc/upstream
```

Its real recipe, cwd that archive:

```sh
PATH=/private/tmp/lykn-s11-migration/ci-deno:$PATH DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno make bundle-size > /private/tmp/lykn-s11-migration/cdc/upstream-bundle-2.7.7.log 2>&1
```

D05 packages were exported via git archive of exact 275dfcb6; cwd `cdc/d05`:

```sh
DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno /private/tmp/lykn-s11-migration/ci-deno/deno run -A --frozen --config '/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-s11-local-qualified-adt/0.6.x/project.json' '/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-s11-local-qualified-adt/0.6.x/scripts/bundle-size.js' > /private/tmp/lykn-s11-migration/cdc/d05-bundle-2.7.7.log 2>&1
```

The 2.9.6 logs have matching `*-2.9.6.log` names. Historical separate 2.9.6
archive run is in historical-bundle-2.9.6.log; pinned historical result comes
from the actual canonical D06 check's historical leg. Initial curl download
failed DNS; root subsequently obtained the official pinned binary, so that
initial inability does not remain a verification limit.

## Concrete ABI trap and ordinary-binding discriminator

Copied the accepted D06 optimized binary to `cdc/lykn-d06`, SHA-256
436c26752278613ed7b85eaffe62da1385fd89af54e40970167a86607304727c,
matching the accepted D06 receipt.

`exports-flat.lykn` declares Outcome with Accepted(count:number)/Rejected and
then `(exports Accepted Rejected)`. Native emits working flat exports.
`exports-active-flat.lykn` adds an authentic `(Outcome:Accepted 7)` use.
Native, canonical Public Source and canonical browser Source all compile it,
but emit namespace-only Outcome and still `export {Accepted, Rejected};`.
Real Deno rejects all three outputs with `SyntaxError: Export 'Accepted' is not
defined in module`. `exports-owner.lykn` instead exports Outcome; native rejects
it as unknown top-level binding before emission. Thus neither simply enabling
namespace exports nor blindly retaining named case exports is currently safe.

`exports-ordinary.lykn` declares Label:Text, a separate ordinary `(func Text ...)`,
uses Label:Text and exports Text. Native compiles and prints `ordinary qualified`.
`exports-macro-active.lykn` emits both type and exports through real macros,
with owner/case names and annotation passed as macro arguments: native/Public
compile then reproduce the same undefined-export SyntaxError.
`exports-macro-ordinary.lykn` emits type and exports through macros around the
same separate ordinary Text function: native/Public both print `ordinary qualified`.

The first scratch macro drafts put literal type keywords inside quasiquote;
they failed compilation and were replaced by the retained argument/unquote
versions. Those failures do not establish compiler or export regressions.

Exact native command shape (cwd cdc is sufficient):

```sh
PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno XDG_CACHE_HOME=/private/tmp/lykn-s11-migration/cdc/xdg /private/tmp/lykn-s11-migration/cdc/lykn-d06 compile /private/tmp/lykn-s11-migration/cdc/exports-active-flat.lykn -o /private/tmp/lykn-s11-migration/cdc/exports-active-flat.js
```

The authored `public-compile.lykn`, compiled by that real binary, imports actual
canonical lang/mod.js and browser/compiler.js through `public-config.json`.
It calls the selected real Source compiler and writes its output, with no
substitute parsing/emission logic. It is ordinary Lykn orchestration.

```sh
DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A --cached-only --no-lock --config /private/tmp/lykn-s11-migration/cdc/public-config.json /private/tmp/lykn-s11-migration/cdc/public-compile.js public /private/tmp/lykn-s11-migration/cdc/exports-active-flat.lykn /private/tmp/lykn-s11-migration/cdc/exports-active-flat.public.js
DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run /private/tmp/lykn-s11-migration/cdc/exports-active-flat.public.js
```

Use route `browser` and output `.browser.js` for reproduced browser counterpart.
Use retained macro source/output names above for reproduced macro counterparts.
All retained .js files are actual compiler outputs, not authored test harnesses.

## Safe activation seams and recommended assignment

Native:

- compile.rs prepare_source expands macros, resolves Source roles, validates,
  classifies and only then invokes strict Source analysis. This is the right
  owned unit; do not add a separate reader/string scan.
- analysis/mod.rs collect_analysis_inputs obtains exact local owner identities,
  walks lexical owners, validates real qualified calls/patterns, then currently
  calls lexical_owners.activate_qualified_private_owners at line 352.
- That method at lexical_owners.rs:338 selects only owners reached by authentic
  qualified calls/values/patterns. LocalTypes.activate_private_owner at :254
  enforces same-unit identity and excludes only inline-export declarations.
- The registry then drops flat constructor bindings for active owners; emitters
  allocate tokens in declaration order and initialize at declaration sites.
  Preserve this route and raw/lax/generic compatibility gating.
- Post-hoc SurfaceForm::Exports names are available in this same analyzed unit.
  Existing pre-analysis export validation still projects type constructor names,
  whereas DTS emission still uses legacy structural/flat declarations.

Public:

- emitTypeMacro records exact owner plus legacy emitted node identities and a
  dormant namespace emission function (classifier.js:1913–2007).
- Pass2 completes the actual user macro fixed point and scope expansion, records
  root module outputs, then seals and validates before selection
  (expander-core.js:3038–3098). Selection precedes Source-binding transport.
- activateQualifiedDeclarations (surface-type-context.js:669) builds an active
  set from requests, then filters exact moduleOwners and exportedOwners.
  exportedOwners is currently populated only by linkInlineExportExpansion.
- Source Exports is lowered to `(export (names ...))` at classifier.js:947.
  Macro output reaches the same real route. Keep actual AST/owner identity and
  role gates; do not search arbitrary strings/nested nodes for export spellings.

Recommendation: separately assign compiler activation after D08. Define
private accurately enough to preserve existing real flat case exports as a held
S12 boundary. Detect authentic module export entries and distinguish separate
ordinary value declarations from dormant type-case projection using the existing
binding machinery and exact Source spelling policy. A normalized-spelling
intersection of case names and export names is insufficient, as the ordinary
Text discriminator proves. Keep unsupported/ambiguous boundaries explicitly
held rather than silently changing or advertising their ABI. New public owner
exports, declarations, graph identity and precise consumer acceptance remain S12.

Required discriminators for that assignment: bare-only type declaration now
emits owner namespace; annotation-only local owner now rejects plain tagged input;
unused same-short-name cases from two private owners are admitted; reserved payload
and owner collisions diagnose without needing a qualifier trigger; normal/macro
flat exports remain real consumers; normal/macro ordinary same-case function
exports still refer to the ordinary function; normalized-distinct Source names,
root-vs-nested exports, imported binding barriers, inline-export, explicit kernel,
lax and fragment routes retain their existing scope. These are recommended tests,
not newly executed future-activation acceptance.

## Bounded size remediation prospect and S13 boundary

Measured a concrete scratch-only deduplication: archived exact D06 packages in
`d06-error-share/`; replace the duplicate builtin/structural TypeError message
builder with its existing annotationError function. Actual pinned canonical meter
produces raw 634563, minified 294361, gzip 84273: 89 gzip bytes saved, still
2353 over. The patch changes only that scratch compiler source and is NOT a
semantically accepted implementation. Initial apply_patch failed to match the
exact fallback identifier; retry used inspected bytes and succeeded. No failed
patch changed the source tree.

This measures a real compiler-source factoring prospect, not a claimed full fix.
Routine message factoring is insufficient to recover 2442 bytes. A substantive
fixed-helper emission design has not been implemented or proven smaller here.
Do not promise a byte target from source line counts or assume a helper winner.

The budget bundles packages/browser/mod.js, whose compile API dynamically uses
the public compiler and its nominal builders. S13 concerns purity provenance of
EMITTED owner/namespace/case initialization and safe downstream removal, not a
license to delete compiler functionality from the browser payload. It may expose
useful factoring, but cannot be presumed to solve this retained compiler graph.
A separate bounded compiler-payload remediation may share genuine builders and
private feature-local support while preserving all semantic routes and mirrors;
any change in representation, optional runtime dependencies, browser feature
coverage, the budget or trust/purity policy needs its existing owner decision.
No further policy choice is required merely to commission that bounded evidence
work; do not mark the gate passed until the actual unchanged meter passes.
