# S03 — reversible local override and composition

Closed2026-12-09 Chicago:6884d0a65aa9f72877a3fb3047ac13cad48f7542 after
correction3/5, all9 rows independently done. Final Mac gate/public-byte bridge,
direct admission controls, actual Ubuntu48469837571 at validation7edd5141 and
unconditional fresh assembly PASS complete the scope.1/3 CI attempts used,
2unused. CDC owns final planning/source verification after root's lease return;
no source edits/builds or further remote action are needed. No Arc03 starts.
Initial/C01/C02/C03 issued bytes and all candidate/failure histories are
preserved. Exact accepted slice input is
e170a7915f106f01199bc7a5db76bbaba9354b0d on codex/cli-plugins-packages in
the existing .worktrees/0.6.x task checkout. S02 closes9/9 at planning2bfd5f89;
S01/S02 supply18 accepted child rows and A02-01/02/03. Release82/Arc01dacb stay
unchanged. The bounded four-file planning return closed at90084672; CDC owns
product acceptance and planning/index.

Same authorized Autonomous whole-Arc02 endpoint and requested models:
CDC/review gpt-6.1-sol/high, CC gpt-6-luna/high. Existing fresh approved CDC-model
context checks final assembly and actual external receipts. Two contributors;
cdc-verification.md, not doer self-acceptance. No Arc03/project completion,
source propagation, additional push/CI/release/PR/merge/VM or publication/version.
Root's separately approved one validation run is complete; the fixture upload
is complete and unused Arc01 CI attempts never transferred.

## Useful increment and binding public behavior

A consumer with an exact prepared public package can select a matching local
source provider, edit/rebuild it, fail closed on broken source, then unlink to
restore the exact committed remote pin/lock/cache and grants. Complete the
remaining native/platform/docs/arc composition evidence. No scaffolder, SDK,
npm adapter parity, build hook, ABI, global discovery or new supervisor.

The authoritative [shared contract](../artifacts/package-contract.md), section
Reversible local override — S03 binding, defines exact commands/schema,
replacement grants, source ownership, Git safety and atomic commit outcomes.
Publisher admission definitions and S02 raw-pin/context rules remain applicable.
The [source preflight](../artifacts/s03-readiness-notes.md) records resolved
choices and bounded fresh design review; proposed earlier private signatures
are superseded by the precise owner adapter below. No unresolved API menu.

NAME is an exact registered package command, not a dependency alias. Link
through an unknown/disabled/non-package name fails2; invalid unrelated catalogue
entries retain normal isolation. Unlink may clean an exact orphan record and
is idempotent for a valid absent name. Last removal writes valid empty state.
Link does not compile/fetch/run provider code; actual source build happens once
on invocation through the existing host path. Matching package name/admitted
export/plugin metadata/code/assets are required; local exact version may differ.

Runtime replacement is explicit and complete, never merged. Omission inherits
the committed source-policy vector; relink without arguments clears the prior
replacement. Empty stored arrays are valid replacements. Strict unknown/weakening
flags fail2 before mutation/use; no inferred asset read/env/net grant. Relative
grants mean consumer-root cwd. Local execution retains provider root config,
imports/overlay/lock and normal environment; do not impose remote no-config or
consumer-owned DENO_DIR on this branch. Original strict flags must survive
remote argument normalization. Native command tail/context/actual LYKN/I/O/status
and foreground lifecycle remain unchanged.

## Source-grounded implementation recipe

1. main.rs PluginCommands: add Link { name:String, project:PathBuf,
   runtime_args:Vec<String> } and Unlink { name:String }. Repeatable
   --runtime-arg=ARG requires equals and accepts the flag-shaped inline value;
   missing options means inherited policy. Route through Discovery methods,
   passing original cwd for link path resolution. Core top-level census/escape
   behavior stays automatic and unchanged. Parse/usage errors2.
2. plugins.rs: add private local module. Package launch selects/validates local
   state before package::launch and every remote lock/cache/preflight operation.
   Executable and ordinary lykn-project providers never consult this state.
   Valid empty/nonselected state proceeds remote without Git/provider probes;
   malformed state fails named2. Static list/root-help do not read local state.
3. package.rs PackageProvider: retain a second validated source runtime vector
   before removing redundant frozen=true/cached-only for remote execution.
   Expose narrow borrowed identity/export/source-policy accessors to its parent;
   preserve existing remote vector and strict frozen=false rejection. Reuse
   normalized_runtime_args for selected local replacement and reject weakening
   there too. Never reconstruct local policy from the stripped remote vector.
4. dist.rs: add a narrow read-only library/bin admission adapter at the existing
   validator owner. Recommended named result PluginSourceEntrypoint has owned
   package_root, short_name and output:PathBuf (normalized built-relative .js).
   Recommended resolve_plugin_source_entrypoint accepts &Path project root,
   &ProjectConfig, &str package identity and &str public key, returning
   Result<PluginSourceEntrypoint,DistError>. Reuse workspace_packages for safe
   members/unique identities/short outputs, then validate_plugin, admitted-key
   membership, live_js_outputs and exports[key].output. Require plugin metadata;
   never duplicate those predicates, infer a private entry or call build/dist.
   Return named DistError with package/path. Document the precise public Rust
   helper contract/errors; this is no Lykn SDK or new plugin protocol.
5. Existing LyknProjectProvider/launch_lykn_project: add a private typed admission
   mode distinguishing ordinary Arc01 source providers from plugin overrides.
   The override mode uses the owner adapter after reading the current provider
   config, at the existing export-selection point; ordinary mode preserves its
   accepted resolver behavior. Build once with actual LYKN in provider root,
   verify selected output, then run from consumer root with provider config/
   overlay/lock/source runtime vector. Do not cache an old descriptor/code choice
   or execute stale output after failed build. Other private representations
   are discretionary only if they preserve this ordering/ownership.
6. local.rs strict state: typed version1/commands map and records with only
   project and optional runtimeArgs; deny unknown/duplicate fields and duplicate
   command keys, invalid command names, relative/empty project paths and nonstring
   arguments. Use non-following metadata: absent is empty, symlink/nonregular/
   unreadable/malformed is named2. Validate the entire structural schema, but
   stat/canonicalize/admit only the selected provider and parse only selected
   runtime arguments. This lets unlink remove structurally valid unusable records
   and preserves unrelated entries without running them. Link canonicalizes the
   caller-relative provider path, rejects same consumer root/non-UTF8 and stores
   canonical absolute JSON. No lossy native path/argv conversion.
7. Git safety: detect any non-following ancestor .git entry or metadata error,
   and presence of GIT_DIR/GIT_WORK_TREE/GIT_COMMON_DIR/GIT_INDEX_FILE (do not
   log values). No indicators means ordinary non-Git operation without a Git
   process or verified-tracking claim. Detected/indeterminate context requires
   native read-only Git success, otherwise named2. Recommended commands are
   git --no-optional-locks -C ROOT rev-parse --is-inside-work-tree (exact true),
   ls-files -z -- lykn.plugins.local.json (any indexed path means refuse), and
   check-ignore -q -- lykn.plugins.local.json (selected use/link needs ignored).
   Honor actual Git context, not a custom index parser. Do not infer untracked
   from a failed command. Unlink needs untracked status but not existing ignore
   policy. No Git install, HOME/PATH masking or ambient global permission policy.
8. Mutations use one cooperative local-state guard under the existing owned
   target/lykn/plugins directory, acquired create_new before arming cleanup.
   A narrow package.rs delegation to existing ensure_owned_dir can prepare that
   fixed host directory safely; keep S02's writer intact. Guard collision/error2
   preserves unknown existing output; no automatic stale-guard deletion. Retain
   discovery project bytes, state bytes and ignore bytes; validate then acquire/
   recheck before changes and recheck before state commit, so cooperative Lykn
   writers do not lose unrelated entries. No arbitrary-editor CAS promise.
9. Link transaction: validate selected registration/args/local source admission/
   existing state and tracking before changing .gitignore or state. Preserve
   .gitignore bytes, insert a missing newline and ensure anchored
   /lykn.plugins.local.json is last (idempotently if already last); reject
   symlink/nonregular ignore files. Atomically replace the ignore file, verify
   effective ignore in Git, then atomically replace state. Unlink atomically
   removes only the selected record and preserves ignore policy. For each file,
   preopen fallible parent resources, create_new private temp then cleanup guard,
   write/sync, rename, disarm, parent sync. Precommit state errors preserve prior
   state. After state rename, sync failure is nonzero2 COMMITTED/named state/
   durability-unconfirmed with the new selection active; no rollback. A prior
   ignore update can remain on failed state installation. No two-file atomicity.
10. Guidance: extend guide15 and source skill plus examples/plugins/README and
    package-consumer README/.gitignore with normal Lykn link/edit/unlink recipe,
    explicit local asset runtime replacement and exact reset/ignore/Git/error
    limits. Keep public0.1.0 and committed remote lock byte-stable. Provider
    source/README is outside this slice's tracked allowlist; edit only owned test
    copies. Pure library remains pure and downstream deps never autoactivate.

## Meaningful proof and point-of-use oracles

Use native Rust tests and the actual CARGO_BIN_EXE_lykn, owned temporary projects,
existing .lykn provider source and real Git. No authored helper framework needed.
Keep source process fixture programs .lykn, generated JS ignored. Existing
plugins_package seeded process1 remains explicitly local; actual public witness
below is separate and never an ignored/env-absent test body.

- Parsing/strict state: repeatable = flag values and relative provider path from
  nested cwd; unknown/non-package/disabled name2; malformed/unknown/duplicate
  JSON, relative path, symlink/nonregular state and bad selected flags2. Preserve
  state/ignore bytes on rejection; adjacent valid controls exercise same reader.
- Admission: matching identity/export/plugin/assets with local version0.2.0
  succeeds; wrong identity/unadmitted or missing export/metadata, unsafe/missing
  assets and colliding live outputs fail2 before link writes. Reuse actual owner
  validators and ordinary source/.js-template positives. Ordinary Arc01 adapter
  retains its previous non-plugin behavior.
- Local-before-remote: valid source override runs with remote lock/generation
  removed or malformed. Broken/missing/incompatible selected provider2 with no
  remote marker; source compile failure1 cannot run prior built output. Restore
  source then local execution recovers. Remote invocation without override still
  requires the accepted pin/lock/cache and rejects stale/tampered state.
- Runtime policy: committed prepared-cache read grant alone denies local asset1;
  explicit narrow local asset replacement succeeds0, without implicitly retaining
  committed env/net grants. Inherited explicit frozen=true/cached-only survive
  source routing: use provider-owned lock/cache contrary cases so dropping those
  flags changes the result, supplemented by parsed-vector checks. Literal tail
  --frozen=false stays a provider argument. Re-link omission restores inherited
  policy; unlink restores exact original remote grants/pin/lock bytes.
- Actual sequence: prepare real public0.1.0 in an independent consumer; remote
  greeting Hello,Ada; link owned source with local asset prefix Local, and local
  version0.2; local greeting; change helper function's template to add SOURCE,
  invoke again and observe SOURCE Local,Ada; break source and observe failure
  without stale success; restore, unlink and observe original remote greeting.
  Preserve tool-lock/project/consumer lock hashes and remote generation. A local
  seeded protocol fixture is not renamed public evidence.
- Git/non-Git: non-Git success without Git process; real repository ignore-byte
  preservation/no-final-newline/last-rule/idempotence, tracked state refusal on
  link/unlink/selected use, lost-ignore unlink recovery, orphan/absent unlink,
  dangling .git/explicit Git context/unavailable or failed verification named2.
  Use private injection for missing-tool errors rather than HOME/PATH mutation;
  use Git environment settings only as actual intended Git-context specimens.
- Ownership/transaction: existing guard/temp regular and symlink collisions keep
  their exact bytes/targets; malformed/unwritable ignore and precommit state
  failure preserve old selection; safe ignore-only residue is explicit. Inject
  postrename directory-sync error deterministically, assert2 COMMITTED/path and
  usable new selection; no false unchanged-state/rollback claim. Unrelated
  records and project/tool-lock remain preserved under cooperative contention.
- Composition: metadata catalogue/root help ignore even malformed local state,
  no build/fetch/Git/provider stat; existing core/duplicate/isolation/downstream
  cases remain. Mixed executable/project/package/local override context/native
  args/17/inherited I/O/grants/foreground Ctrl-C and child-only status compose.
  Retain unchanged Arc01 native populations plus actual local/public witnesses.

## Gates, platform and external boundary

Run meaningful focused new native tests and existing package/dist/project/
executable/lifecycle/permissions/scaffold regressions, then unchanged
NO_COLOR=1 make check, first original log under target/lykn/arc02-s03. Use the
known narrowly permitted network route for isolated pinned astring; don't
rediscover sandbox DNS failure. Commit new source/doc links before canonical
committed-HEAD citations. Preserve all failed observations/warnings and exact
populations; no force/skip/dirty/noverify/-A, ignored required test or extra full
run solely for captures. Actual docs15 nonselected blocks/nine empty files and
per-run DD53 body scope remain explicit; no Windows/Deno2.3/fullMycelium claim.

CC returns locally reviewed candidate with Linux/arc gates open. CDC reproduces
substantive new controls, reviews actual diff/intake and obtains fresh no-edit
assembly judgment. A concrete exact-product single Ubuntu workflow/validation
branch packet goes to root for separate Operator approval; no remote action is
inferred. Preserve frozen @std/assert graph prime and NO_COLOR prerequisites,
read-only permissions/pinned tools, actual public/local composition, product
equality and final tracked diff. Capture actual original job logs once; final
fresh verdict must reconcile actual registry/Linux receipts. S03-08/09 and arc
platform/final rows cannot close from conditional pre-Linux review alone.

## Ownership, allowlist, artifacts and author readiness

Allowed source paths only: crates/lykn-cli/src/{main.rs,plugins.rs,dist.rs,
plugins/package.rs,plugins/local.rs}; crates/lykn-cli/tests/plugins_local_override.rs;
README.md; docs/guides/15-lykn-cli.md; skills/lykn/SKILL.md;
examples/plugins/README.md; examples/plugins/package-consumer/{README.md,.gitignore}.
No provider tracked edits, tool-lock repin, Cargo dependency, source AGENTS,
other branch or workflow changes by CC. Raise an actual needed allowlist change
to CDC rather than silently widening. All authored research/helper/probe/
orchestration/validator/JSON/command-construction logic is Lykn. No Python
execution or handJS/Node/Ruby/shell helper logic. Native Rust product/harness
and direct native CLI/simple lifecycle allowed. Never repurpose HOME/system
variables or mask PATH; generated code stays owned ignored target paths.

Durable supporting evidence defaults to this slice's artifacts/. Original logs
and concise intake/readback are target/lykn/arc02-s03 until serial evidence return;
no routine exports/new capture machinery. Issued prompt/iterations remain slice
root. Commit explicit changed paths --only with static actual-LF messages and
contiguous Codex/Billo trailers. Request serial planning ownership only for
artifacts/execution-notes.md, closing-report.md, ledger.md and slice-plan.md;
CDC completes independent verification/retrospective and arc reconciliation.

Author readiness: inspected actual e170 main/discovery/package parsing and
source launch, dist export/live/workspace/build validators, store ownership/
commit primitives and real process harnesses. Public contract and integration
delta have bounded fresh review at153fd594; owner adapter is refined here to
reuse workspace validation too. Full source wayfinder09/philosophy and actual
scoped guides were loaded before dependent Lykn authoring (read extents in
s03-readiness-notes). Applied Rust critical RAII/error/native-argv rules and
CLI31/32/34/35/37/38 (config sections225–516 and testing1–191/296–end): strict
explicit project state/override policy follows the approved contract, with no
new ambient/XDG layer; validate before effects, real-binary error/permission/
temp controls with retained failure state. Existing deps/tempfile/std process
patterns suffice, no new test framework. All consequential choices/oracles are
resolved; private helper names/representations preserving them are discretionary.

Assignment history: initial cc-prompt.md, issued on the open-set commit after
accepted S02; candidate dc0ef74f passed its doer gate but is not accepted.
Correction01 groups strict JSON shape/null, effective-ignore and unlink recovery
defects, discriminating cached-only/safety evidence and promised guidance.
See cdc-verification.md for reproduced failures and preserved original receipts.
Correction02 adds the remaining inherited cached-only contrary, successful
distinct native source-edit positive and detected-Git wording qualification.
No production implementation repair is requested. Correction03 now addresses
the independently reproduced cold-host setup failure in the warm frozen/cached
test, preserving the separate cold contrary and normal Lykn preparation.
Correction count3/5; source transfers to CC on dispatch. The required
registry/Linux/final composition gates remain explicit, with original source
and published artifact provenance preserved. See artifacts/execution-notes.md
and closing-report.md for exact current counts/log hashes and the row walk.

Postissue bounded applicability check: the existing approved fresh
gpt-6.1-sol/high context read all three open-set files/shared S03 section at
09407416 and relevant fixed e170 source (no WIP). It found no concrete
contradiction, omitted required positive or impossible oracle in its named
scope, including workspace admission, unlink semantics, strict duplicate keys,
Git/non-Git, acquired ownership/commit phases and source strict-flag contrary
checks. No edits/builds/tests/network/acquisition. This is packet support after
issue, not implementation/registry/Linux/final arc acceptance.
