# CC Arc08 S03 native test and staging repair — initial assignment

ISSUED after S02 accepted8/8/current42/native0 and root's clean rebase plus
staging-policy approval. Sourcea7b635960b6dc00e3c5e5e6a3c423dfcebc63dd9/
tree454cec0cba9611b043e54f8ee8b9285742fefbd5, clean, branch
codex/cli-developer-commands, checkout
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`.
Same explicit OpenAI gpt-6-luna/high CC, Sol6.1/high CDC `/root/cdc_arc08`;
finite Arc08 only. Duncan explicitly selected “Include the staging fix in
Arc08”; root approved the bounded mapping/collision policy below, same9paths.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
MUST be Lykn. NO Python execution/parity exception, Node/handwritten JS or
shell-as-logic. Direct native CLI and actual product Rust/tests proper. Existing
JS generator/script literals may move unchanged with their product orchestration;
do not author a new JS helper or rewrite compiler/harness logic. Test fixtures
are Lykn or existing unmodified JS witnesses, not fake Deno/CLI/services.
No hidden bypass, assertion weakening, skips, grants widened, retry/sleep/
serialization fixes. Native escalation UPFRONT for protected mutations/build/
Git; root fresh GH/local release receipt before EACH source commit, root-only
network/rebase/ref/transport. Preserve source ownership and all failure history.

## Bounded intake

Read this prompt, sibling plan/ledger, current Arc08 plan/ledger and
current project/source AGENTS. Reuse reliable loaded shared guidance; no broad
historical/framework re-intake. Read complete main Test Args/dispatch/cmd_test,
DEFAULT_TEST_OUT_DIR and owned helpers wipe_test_out_dir through run_deno_test,
their whole-crate callers/unit assertions, and shared dev_config/run_deno call
boundaries (shared run/add/publish users stay intact). Read doctest.rs resource
selection + complete run_doc_tests and all callers, complete test_compiler.rs
plus driver/resolver module contracts; do not edit those frozen helpers.
Read config.rs root/effective read/write/merge APIs and relevant tests; existing
docs_pattern_gating.rs and scaffold_runway.rs completely; lyk_runner_kernel_only
controls. Read CLI guide test section, run/test permission distinction and README
toolchain. Required source query covers EVERY caller of migrated helpers and
config/doctest APIs, not samples. Record extents/query coverage and brief own
contract readback in artifacts/execution.md, recover truncation, then CDC
coherent acceptance transfers exact source/output lease. Loaded Rust Args/
returning CLI guidance applies; JavaScript/Deno skill runtime permissions/cwd
sections are scoped guidance: existing dev-test -A is retained, generic skill
advice does not redesign Lykn config/permissions or add Biome/tooling changes.

## Exact nine-path recipe

1. New crates/lykn-cli/src/command_host/native/test.rs owns typed Args identical
   to old Test: patterns Vec<String>, docs/fence repeated Vec<String>, out_dir
   Option<PathBuf>, compile_only bool, deno_args Vec<String> with arg(last=true).
   Keep original docs/about `Run tests via Deno`, no defaults/flags/aliases added.
   command/handle parse then return CommandOutcome. Register in native/mod.rs;
   command_host/mod.rs final inventory core3/native fmt+lint+new+test/legacy7/
   hosthelp1,total15. main.rs removes Test variant/arm/cmd_test and ONLY owned
   orchestration/helpers/constants, moving existing assertions intact (including
   repeated-fence parser, discovery and compute-path unit tests). Shared core
   run/config/deno helpers keep their existing callers and behavior; no central
   legacy Test callback remains. Use crate::test_compiler and existing engines.
2. Keep logical/display paths separate from context-resolved I/O. Discover using
   NativeInvocation.cwd but reconstruct original operand-relative descendant
   paths, sort with original PathBuf comparison, retain duplicate behavior and
   filename/__tests__ classification on ORIGINAL logical spelling. Compute
   output plan BEFORE output wipe/compiled writes, using the authorized staging
   policy below. Display/log/Deno runner args retain original
   logical paths; actual reads/writes/metadata use resolved paths. No global
   cwd/env mutation or eager external plugin-context JSON.

   Staging: canonicalize invocation cwd and existing source for MAPPING/COLLISION
   ONLY. Compiler keeps original logical path/source-kind and caller-resolved
   IO path. Inside anchor→OUT/<relative nested tree>.js. Outside (absolute or
   ../)→OUT/__external__/<root-id>/<rootless canonical nested tree>.js. Root-id
   is `root` for POSIX; Disk/VerbatimDisk uses ASCII `drive-C` etc; UNC/
   VerbatimUNC uses `unc` plus validated native server/share components. Reject
   unsupported prefixes, never lossy conversion. Relative outputs contain only
   Normal components, no prefix/root/parent traversal. Preserve native PathBuf/
   OsString identity keys, no hashing/dependency or basename flattening.
   Private PlannedTest holds logicalsource/sourceIO/logicaloutput/outputIO.
   Preflight ALL selected corpus pairs before config/compiler materialization
   that writes test artifacts and before wipe. Destination→canonical-source map
   permits same-identity duplicate entries; DISTINCT identities sharing output
   reject1 before wipe/write (including .lykn/.lyk same stem/namespace overlap).
   No dropping failed sources. Deterministic status1 diagnostics:
   `error: cannot resolve test invocation directory 'CWD': OS_ERROR`,
   `error: cannot resolve test source 'LOGICAL': OS_ERROR`,
   `error: cannot stage test source 'LOGICAL': unsupported source root`,
   `error: cannot stage test source 'LOGICAL': unsafe output path`,
   `error: test sources 'FIRST' and 'SECOND' map to the same output 'OUTPUT'`.
   Fail once before destructive test-output work; no unwrap. Validate safe-root
   components as single native Normal components before joining output.
3. Preserve mode/phase order: docs with no explicit patterns does docs only;
   explicit corpus+docs compiles corpus, runs it unless compile_only, stops on
   failure, then docs. compile_only currently affects corpus compilation, not
   the docs runner; retain that interaction. Non-docs defaults to test/ only
   at execution. No Lykn files: compile_only prints original no-files message
   and returns0, otherwise delegates original patterns to Deno. Lykn found:
   original freshness guard unless compile_only, wipe/recreate output, compile,
   print original mapping/count, optionally return0 or run original directory/
   compiled output selection. No front-loaded new validation/error ordering,
   rollback, changed parse policy, filename matching or default-output policy.
4. Preserve actual compiler lanes: checkout-local packages/lang/mod.js selects
   original JS eval/import/script/strict behavior, executed with child cwd equal
   invocation cwd. Consumer lane reuses unchanged TestCompiler: absolute user
   config/source/output + consumer_cwd in its request, owned frozen compiler
   graph and Deno child cwd materialized-root AS BEFORE. Do NOT reset that bridge
   cwd to the consumer or substitute native source compilation. Existing Rust
   per-expression .lykn strict/.lyk kernel preflight remains. Output/diagnostics
   use original logical paths. Bridge helper compilation/resource/locks remain
   untouched; no new JS helper, resolver, engine or dependency.
5. config.rs adds narrow explicit-start read_effective_project_config_optional_from
   and write_effective_deno_config_from services. Use private root lookup plus
   existing effective_from_root/build_effective_config/writer; old no-argument
   APIs delegate with actual current_dir and retain all fallback/warnings/bytes
   for core run/compile/link/etc. Library/binary boundary requires pub for new
   service APIs; document start/path/failure/Option contract. No copied JSON
   merger or unrelated config refactor. Native Test's dev-config lookup uses
   invocation cwd, preserves nearest project.json/deno.json preference and
   literal project.json fallback, overlay precedence and existing output roots.
6. doctest.rs's binary-owned run_doc_tests becomes a status-returning path with
   explicit invocation cwd (only old main caller exists; no public-library API
   adapter needed). Keep resource/config fallback, Markdown/HTML/fence parsing,
   generated harness literals/annotations, per-file continue behavior, names
   and requested-config-parent output rooting. Pair display/IO docs paths as
   needed so reading relative docs from explicit cwd works without changing
   generated filenames/test names. No Markdown/HTML engine rewrite. Actual
   `deno test` child runs at invocation cwd and returns its numeric status or
   original1 fallback; no Rust process::exit hidden in migrated orchestration.
7. Every existing Deno argv vector retains --config, --no-check, existing -A,
   path order and exact trailing deno_args. No grant added, no new Run permission
   policy. Preserve phase-specific spawn/compile/validation messages and hints,
   stream inheritance, first-error stop and child numeric/no-status fallback;
   do not homogenize distinct old error prefixes. Compiler bridge owns its
   existing child env only; native host env/cwd stay unchanged.
8. New tests/native_test.rs exercises real public and registered paths below.
   README.md + docs/guides/15-lykn-cli.md align narrowly with actual native
   wrapper/Deno/compiler facts, preserve examples, disclose bounded residual
   where appropriate; no book. Exactly these nine paths (main, host mod,
   native mod/test, config, doctest, integration test, README, CLI guide) govern.

## Discriminating controls and gates

Obtain actual registration through catalogue, regain control after success and
expected runtime1 (and schema usage2 via process). Explicit NativeInvocation.cwd
differs from Rust test process cwd. Static/help tests execute no Deno/provider.
Real corpus fixtures are Lykn; use existing unmodified JS test witness for
JS-only delegation if needed, never a fake Deno executable. New relative nested
compile-only case proves output lands under requested ignored out_dir, stale
output is wiped, logical messages retained and source tree has no new JS.
Actual staging regressions: (a) absolute inside cwd preserves the ordinary
nested relative output; (b) two absolute outside sources with the same basename
under different parents keep distinct full nested external outputs; (c) ../
outside source stays inside selected output; (d) distinct .lykn/.lyk same-stem
sources reject1 BEFORE wiping an existing output sentinel; (e) ordinary relative
nested output unchanged. Assert actual compiled files and no JS beside sources,
not merely mapper strings; expected paths must not call the production mapper.
Exercise .lyk strict rejection, no-files compile-only, actual runner success/
failure and opaque pass-through (including a real deny/no-prompt rejection so
the old -A is not enlarged or user denial dropped). Original argv review plus
real behavior establish permissions; no shell/probe framework.

Existing scaffold_runway2 proves current consumer JS compiler/new-local-bin
test and checkout JS macro special paths. Existing docs_pattern_gating remains
intact; supplement actual successful docs, repeated/custom fence and HTML case,
docs-only versus explicit corpus and retained compile-only interaction. Keep
doc compiler/resource selection anchored as current services provide; do not
claim newly supported cold-consumer docs mode. Missing Deno test uses empty
PATH and real compiled host to assert original1 diagnostics, not a fake runtime.
Freshness guard remains effective; satisfy it with the actual current binary/
normal build artifacts (existing LYKN_BIN may name the genuinely current
Cargo-built binary), never bypass flags or disabled assertions. No sleeps.

Focused gates: native_test, unchanged docs_pattern_gating/scaffold_runway/
lyk_runner_kernel_only; binary command_host/moved Test unit assertions; relevant
config effective services. Preserve selected counts/exclusions, old assertions
and negative controls. Then ONE final current combined make check after all
edits (includes format/clippy/docs, no duplicate broad prerequisite), preserve
actual native exec/poll before formatting plus full direct raws/result fields.
Use direct redirection or proper pipeline status, never mistake tee0 for tool0.
No rerun merely for printing/committed label. Request root fresh receipt with
actual exact9-path diff, then commit same gated bytes via literal bodyfile,
contiguous trailers/git commit --only/native escalation. Normal committed
package list, return ALL leases, CC eight-row close/inventory/budget/bubble-up.
CDC independently reproduces affected behavior, closes/reviews/retro and
reconciles actual CLI-03 repair acceptance to maintenance (not a planning link); root
provides fresh final composition context and actual Linux/canonical delivery.
Stop at Arc08; no registry publication or next arc.
