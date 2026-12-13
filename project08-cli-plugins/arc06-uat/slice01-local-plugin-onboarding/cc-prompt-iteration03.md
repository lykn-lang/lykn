# Arc06 S01 correction03 — complete the normal current-host workflow

Prepared2026-12-12 for the same approved OpenAI gpt-6-luna/high context,
`/root/cdc_arc06/cc_arc06_s01`; return to CDC `/root/cdc_arc06` for independent
review. Predecessor issued `cc-prompt-iteration02.md` at planning75620f51;
initial/refinement01 and all receipts remain preserved. Source baseline is clean
`317ea793ee1f41eb1b0ddada005693be7753e00e`, branch codex/cli-plugin-onboarding,
at the existing attached codehome lang task (path has spaces). Original02
candidate8bc241889a667b2ef81713251a91c9415b927ace is archived locally; root
changed only its noncontiguous trailer message. Product tree for both is
e70a0251de45bf29d704ce0e3db1180068fb665c. Keep original8bc receipts with explicit
same-tree applicability; never invent earlier message compliance.

On issue you receive exclusive source/index/build lease. This is executed pass2/5
when begun;02 was pass1/5,01 pre-edit replacement0. Numbered files do not reset
the budget. All original9 rows remain open plus new user-originated row10.
Current child denominator37; no slice/arc/platform/human acceptance is implied.

## Governing intake and bounded readiness

Read this entire prompt, current S01 plan/ledger, arc0.5 prerequisite/current
authority and project1.28 current steering. Read source AGENTS and recover any
uncertain changed contract. Preserve exact prior full guidance extents and
applicability; do not re-read every unchanged guide solely for this pass. New
Lykn helpers trigger complete source03-error-handling1–958 before authorship;
retain already-completed core1–1372/testing1–613/full anti-patterns and full
Rust/JS/framework intake. Record source queries versus semantic reads, recover
truncation, then concise source-cited readback before dependent edits. No new
permission loop: choices below are resolved. Generated lock/behavior proof is
post-edit verification, not an indefinite pre-edit hold.

New helper/orchestration/validator/JSON/command-construction logic FOR Lykn must
be Lykn, including one-line probes. Never Python/Node/handwritten JS/Ruby/Fennel/
shell-as-logic. Product Rust/native Rust tests are proper. Existing product JS
compiler code is distinct, but this new caller bridge is authored in Lykn.
No ad hoc deno eval JS probe: only actual Lykn-compiled output may be evaluated.
Preserve the real02 violation/full command/result as deviation, not compliant
proof; the rule already existed before the probe, not newly created afterwards.
Native old/fresh controls replace it. No retroactive language exception.

Root approved the following bounded prerequisites after actual failures. Do not
weaken make check, relocate/shadow checkout, publish fixed packages or classify
an external old compiler as a green current-host witness. No new generic resolver,
graph framework, grammar, promised SDK, CLI command/options or unrelated upgrade.

## Source facts and concrete current-host test recipe

main.rs compile_lykn_test_files1226–1325 picks lang/mod.js when local
packages/lang/mod.js exists, else published jsr:@lykn/lang (actual0.5.2). Native
classifier preflight is not the JS codegen step. The consumer therefore misses
our current source/embedded URL repair even with fresh cache. Keep the local
route and its strict/.lyk behavior; replace only consumer published fallback.

Existing compiler seams suffice without a new API: source mod.js lykn is
compile(expand(read(source),{strict})); expander.js wraps private
expandWithMacroImports(forms,context,processImports). That function supplies
filePath=null/compilationStack=[] defaults and passes them to processImports;
pass0ImportMacros accepts {...options,resolveSpecifier}. Preserve those exact
defaults, reserved-name validation, passes and strict setting. Do not invent
new file-relative semantics while fixing compiler provenance.

Implement a small private native caller module (suggested test_compiler.rs)
plus two embedded surface Lykn programs (test-compile.lykn/test-resolve.lykn).
Use include_str and existing compile::compile_source(source,Some(path),false,
false) as the registry_fetch.lykn bootstrap does. Helpers have no import-macros,
so compiling them does not recursively invoke the test host or need a consumer
build. Compile their trusted code once for the invocation, not each resolution.
Keep source paths/roles explicit and helper bodies small/private.

Compiler driver imports existing files statically:

```text
./packages/lang/reader.js           read
./packages/lang/expander-core.js    expandWithMacroImports
./packages/lang/macro-imports-deno.js pass0ImportMacros
./packages/lang/compiler.js        compile
```

These are real Lykn import declarations, not new JS helper strings. Native
compiler process starts in canonical materialized root from existing public
lykn_lang::expander::embedded::materialize_packages. Use that root's
packages/lang/deno.json and deno.lock with frozen-lockfile=true, matching the
existing DenoSubprocess bootstrap. Relative imports are resolved by standard
Deno before driver body execution; do not invent URL escaping or new aliases.
Current embedded JS payload stays317ea's payload. No mod/expander hook/signature,
alias marker/cache-key/hash change is needed. Product-owned config/lock remain
the authority for astring/path dependencies; never borrow consumer compiler deps.

After import bootstrap driver chdirs to original consumer invocation cwd so
existing findProjectImports/current-cwd behavior and downstream macro operations
remain in the consumer context. Native caller captures that cwd and makes the
existing selected dev_config path absolute before changing child cwd. Continue
calling the existing dev_config flow; no manual project/importMap/scopes parser.
Do not disable or reinterpret normal user graph lock behavior.

Native argv/data contract:

- Native runs deno eval --config OWNED_CONFIG --lock OWNED_LOCK
  --frozen-lockfile=true --ext=js COMPILED_LYKN_DRIVER, cwd materialized root.
  Structured request is one child-only JSON env value containing source/output
  paths, original consumer cwd, exact selected absolute consumer config path,
  strict boolean and the Lykn-compiled resolver source. Use native serde JSON
  and Command.env/arg, not shell interpolation or hand escaping. No global env
  mutation or helper source/payload written into consumer manifests/locks.
- Driver reads source, creates a synchronous resolve callback and invokes the
  same read→expandWithMacroImports/pass0 callback→compile pipeline. Write output
  only after successful compilation, as the current driver does. This remains
  JS compilation, not native Rust output substituted for test codegen.
- Callback uses Deno.Command(Deno.execPath(),...) with outputSync, null stdin,
  piped stdout/stderr. Child argv is deno eval --config EXACT_USER_CONFIG
  --ext=js COMPILED_LYKN_RESOLVER. Request {specifier} is a child-only JSON env
  value; eval has no extra argv support. Resolver has no imports/dependencies;
  it calls standard import:meta:resolve and emits exactly one JSON string URL.
  Deno owns real external import maps/scopes and selected user lock semantics.
- Check child success first, then complete JSON and string type; malformed/nonzero
  results throw contextual Error naming specifier/config. No Promise return,
  silent fallback, first-line guessing or discarded stderr. outputSync waits/
  reaps ordinary child completion; state actual Deno network behavior rather
  than promising a new deadline. Bound displayed diagnostics sensibly and mark
  truncation. Do not build a supervisor/IPC framework for hypothetical cases.
- Driver catches at the CLI boundary, reports useful ordinary error and exits
  nonzero; native caller propagates actual child status and existing
  error-compiling-source behavior. Keep the native classifier preflight and
  local-source path intact. Runtime Deno test invocation still uses the original
  selected consumer config; no compiler dependency pollution in its lock.

Use typed private Rust request/error/result shapes and native path argv. Standard
Deno performs relative-import/file URL resolution; fromFileUrl remains pinned
standard conversion. Same url/std crate may be a direct CLI dev edge if needed
for native fixture URL generation, with no new family/version/feature expansion.
No new raw percent encoder/decoder, node:url or JavaScript validation harness.

## Normal owned cache recovery

embedded.rs currently checks sentinel+config/lock existence. Independently at
317ea, resolver case fresh1/1 passes, same case with actual copied old cache
fails1/1/cargo101 empty response; source/embedded metadata pairs match. Compare
cached deno.json and deno.lock bytes with PACKAGES_LANG's current files in
cache_is_ready. Missing/mismatch returns not-ready and follows the existing
owned materialization path. Update owned-cache unit fixtures to current actual
metadata and add stale-byte controls. Preserve unrelated siblings/parents;
do not purge user caches manually or redesign key/hash/concurrency behavior.
Remote99 race maintenance is not integrated or claimed fixed.

Owned old-cache→normal resolver/scaffold recovery must show exact cached
metadata equals embedded after normal materialization; fresh-cache and repeated
current-cache controls remain. Current std-bearing317ea payload is unchanged
by this bridge, so no pretend payload identity bump is needed. Test behavior,
not merely source-string equality. Retain old/new/repaired exact specimen trace.

## Complete original onboarding findings

Correct explicit path checks using consumer root: permit an explicitly chosen
project directory including '.', reject native lexical filesystem-root
equivalents and existing-target canonical roots. Preserve genuinely scoped
explicit outside/parent directories. Keep persisted explicit choices and show
their consumer-root interpretation. Do not grant directories by default or
claim a general sandbox against later filesystem changes. Mac /tmp/.. is only
lexically root-equivalent (native realpath /private); /usr/.. and
/private/tmp/../.. actually canonicalize '/'. Cover these distinctions.

Fix alias-aware fallback summary (chosen NAME), sorted package/export choices,
README wording 'older/pre-onboarding host' rather than all0.6 hosts. Complete
actual undeclared read/env/write/net denial and explicit bounded env/path success
controls after public add. Broken consumer build must not run during add/invoke.
Exercise the actual built Clap core/alias population including synthetic help.
Retain integer-only editor/UAT debt, byte/transaction failures, source/asset
admission/no execution, unbuilt recovery/exit17 and legacy manual/link behavior.

## New originated compiler-provider compatibility row

Duncan asked whether extensions are implemented for JS and Rust compilers. The
host/add/prep/dispatch implementation is Rust CLI; public JS mod.js is a compiler
API with no separate extension host. New A06-S01-10 asks for actual compatibility
proof, not a second host. Original nine rows and all evidence remain.

Generate one ordinary canonical starter provider and use its complete runtime
source closure/assets, identical source/metadata for two clean provider copies.
Native bootstrap of the scaffold itself remains current behavior. Native side
uses normal public Rust build. JS
side compiles every runtime CLI/library module through actual current public
mod.js lykn API in an allowed Lykn adapter, not the private test-driver pipeline.
Stage normal declared assets/output layout with exact provenance; no Rust-emitted
runtime program may remain selected in the JS copy. If layout bootstrapping uses
native build, delete/replace all runtime JS and say precisely what supplied
metadata/assets. Prefer clean JS output staging. Do not invent a JS build/dist
CLI or claim the JS API performs native lifecycle work. If only runtime modules
are re-emitted, label that exact emission witness, not a whole package JS-build.
Do not expand this into proving all language programs or a compiler parity project.

Register each via public plugin add in separate normal consumers and invoke via
the SAME normal host executable. Assert distinctive output, declared assets,
context/native argv/status and source/output identities. Record which frontend
produced CLI and library. JS compilation of tests does not discharge this row.
If actual canonical source fails a compiler, retain concrete failure and return
scope need before broad grammar/SDK repair. Book claims await actual result.

## Discriminating checks and return

- Actual public cold consumer scaffold test recovers through CURRENT embedded
  JS fallback: original exact failed specimen and fresh normal new/build/test
  workflow at spaced task path, no compiler0.5.2 fetch in fresh DENO_DIR.
- Conflicting consumer compiler alias must not execute/pollute host compiler
  graph; actual consumer macro aliases/overlay still work. Real external
  importMap plus scope control uses original selected config and standard Deno,
  not a manually interpreted approximation. Record normal user-lock behavior
  separately from forbidden incidental compiler-dependency changes.
- Retain actual toolchain-local JS route. Exercise source AND embedded JS path
  handling through allowed native/Lykn callers, including ASCII/space/#/%/
  literal%20/Unicode population and scheme→file plus direct-file branches.
  Native Rust1+2+1 tests alone and Deno check alone are not JS runtime proof.
  Existing testing macro payload may be copied unchanged where native/JS macro
  export forms differ; do not repair grammar or author JS fixture helpers.
- Child resolution failure/invalid map/JSON failure yields nonzero contextual
  diagnostic without output activation or old-compiler fallback; normal child
  completion waits/reaps and leaves no helper files in consumer source.
- Run focused cache/test-host/path/onboarding and existing plugin matrix, new
  provider frontend witness, formatting/citations/appropriate checks, then
  unchanged full native make check at committed candidate. No known-failure
  rerun is required merely to restate red before repair; repaired normal gate
  IS mandatory. Actual current Linux remains separately pending authority;
  no Mac result becomes Linux/Windows parity.

Allowed added files: small private native test caller module, two Lykn helper
sources, meaningful native/Lykn fixtures/tests. Existing main.rs, embedded.rs,
onboarding/dist/plugins seams and maintained guide/examples may change only for
these scoped prerequisites/original findings/new witness. Avoid broad formatter
churn; full default JS compiler payload stays317ea. Explain additional scope
before editing it. No source publication/merge/push/remote CI/book implementation.

Delegated planning writes ONLY artifacts/cc-execution.md and closing-report.md;
preserve old return history then append current ten-row proposals, all attempts,
deviation/counter/metadata transport and exact new source evidence. CDC owns all
plans/ledgers/prompts/independent verdicts and commits these records after return.

Commit exact named files with git commit --only. Put full message in a plain
temporary message file, with these ADJACENT lines in ONE trailer paragraph:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Use --file for the message and inspect raw final message; separate -m options
for individual trailers insert the blank line that failed twice. Preserve
original receipts/archived8bc, no retroactive compliance claim. Normal authorized
escalation applies for codehome writes/builds; no shadow checkout or tool hack.

Return exact source commits/status/ten-row proposals, native/Lykn bridge source
and config/lock provenance, current-host versus local-route and provider frontend
witnesses, all failed/retried controls/full-gate populations, process deviation
disposition and source/index/build lease. Keep Linux/human close gates explicit.
CDC independently reviews and repeats normal workflow before local acceptance or
any later sequencing amendment. No unknown correctness/policy issue passes on.
