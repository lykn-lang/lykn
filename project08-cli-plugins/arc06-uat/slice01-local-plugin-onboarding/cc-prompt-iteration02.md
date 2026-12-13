# Arc06 S01 correction02 — file-URL prerequisite and retained controls

Prepared 2026-12-12 for the same approved OpenAI gpt-6-luna/high CC,
`/root/cdc_arc06/cc_arc06_s01`. Source candidate/predecessor:
`b76773e5f0f8adf1b13ca68b7107362362904d75`, clean task branch
`codex/cli-plugin-onboarding` at
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`.
Planning home remains `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`.
This numbered assignment preserves the initial prompt/refinement01 and their
history. Initial refinement01 preceded source edits and consumed no executed
correction. This assignment becomes executed correction1/5 when begun. Do not
reset history/counter. All nine original rows stay open until independent review.

## Readiness and authority

Root explicitly authorized this narrow prerequisite after the actual mandatory
full-gate failure: repair file-URL-to-native-path conversion in env bootstrap,
source+embedded macro-imports and pass0, with focused regressions and exact
required dependency metadata/locks. No extra approval is needed for this settled
repair. This is required for the mandated task path, not a general resolver or
grammar/SDK change. Preserve the non-file routes and mirrored source ownership.
Keep both failed full-gate attempts and identical old/new fixture trace.

Before edits read this whole prompt, current S01 plan/ledger, arc prerequisite
amendment, source AGENTS, and re-read relevant initial/refinement01 obligations.
Retain truthful complete previous intake; recover uncertain ranges explicitly.
Load JavaScript-Deno SKILL in full and full anti-pattern guide before dependent
JS work, then relevant error handling ID01–05, runtime ID11/12/17/18 and No-Node
ID24/25 (actual filenames under its guides/). Rust SKILL/full anti-pattern/error
rules remain applicable. Applied reading must change the recipe: standard
conversion instead of URL pathname/hand decoding, contextual typed errors,
explicit versioned dependency ownership and isolated meaningful tests. Log exact
extents/source query coverage and read back the concrete contract before edits.
Do not substitute a query match for a required semantic read.

CDC author reconnaissance: env1–205, deno1–210, pass0 direct-file branch and ASCII
test, primary macro-imports header/277–299 with embedded mirror, all compiler
deno.json/locks, embedded cache materialization and root lock. The root lock
already has @std/path1.1.4 and @std/internal1.0.12. Native crate dependencies lack
a sound URL converter. `cargo info url@2.5.9` and downloaded metadata/source
confirm std enables `to_file_path`; direct deps form_urlencoded1.2.3, idna1.1.0
with compiled_data, percent-encoding2.3.2, optional serde disabled. Inspect actual
lock graph rather than claiming the transitive cost absent.

## Concrete repair recipe

1. `crates/lykn-lang/src/expander/env.rs` resolve action: after
   `import.meta.resolve`, convert only a file URL via standard Deno
   `fromFileUrl`. Retain existing file-versus-directory selection semantics and
   all non-file behavior. Do not decode twice or derive a path from `.pathname`.
   Use the pinned `jsr:@std/path@1.1.4/from-file-url` export, through a compiler-owned
   import-map entry if appropriate. Source code can directly use that pinned
   JSR specifier when needed to preserve imported-package/config independence;
   choose one coherent ownership route and prove actual caller configurations.
2. `packages/lang/macro-imports-deno.js` and identical embedded counterpart:
   replace file-result and direct-file pathname conversions with the same pinned
   standard helper. Do not change registry fetching/import-map precedence or
   existing node:path usage as an incidental migration. No new node:url import.
   Keep contextual Error diagnostics and existing domain diagnostic behavior.
3. `crates/lykn-lang/src/expander/pass0.rs`: parse only the direct file-scheme
   branch with `url::Url::parse`, explicitly verify `scheme()=="file"`, then
   `to_file_path`. Return contextual `LyknError::Read` or another existing typed
   ordinary error on malformed/unsupported native conversion. No unwrap/panic,
   string stripping or local percent-decoding algorithm. Keep unrelated
   local/import-map/registry branches untouched. Use `Url::from_file_path` for
   native test fixture URL construction, avoiding a test-only encoder.
4. Add the sole justified product Rust dependency in lykn-lang:
   `url = { version = "2.5.9", default-features = false, features = ["std"] }`.
   Preserve existing dependency versions/features; inspect Cargo.lock diff and
   `cargo tree -p url -e features`, record every new resolved package and any
   unavoidable version adjustment. No optional serde, broad cargo update or
   unrelated upgrade. Root expressly permits this exception to the initial
   default no-new-dependency scope.
5. Compiler-owned source/embedded deno.json/deno.lock must describe and freeze
   the chosen standard helper. Root project lock may gain the exact specifier/
   member dependency facts needed by its actual graph, while retaining existing
   package versions/integrities. Use native Deno lock generation, inspect exact
   diff, never hand-invent checksums. Source/embedded owned payloads must match.
   Do not relax frozen-lock use or widen user application dependencies for the
   compiler. Pinned std helper semantics are the authorized Deno approach, not
   an authored helper language exception. Imported dependency TS is upstream;
   author no new project TS or ad hoc JS validation scripts.

The JavaScript changes above are actual existing product implementation, not
orchestration helpers. All authored helper/script/orchestration/validator/
evidence-processing/JSON/command-construction logic FOR Lykn remains Lykn,
never Python/Node/handwritten JS/Ruby/Fennel/shell-as-logic. No Python execution.
Product Rust/native Rust tests are proper. Native commands/simple filesystem
lifecycle/standard escalated patch transport are allowed. Do not use the product
exception to add JS test harness logic; use native Rust and/or Lykn test sources.

## Discriminating proof

- Add focused native direct-file conversion tests covering plain ASCII, spaces,
  encoded `#`, literal `%`, Unicode and literal `%20` (URL `%2520`, no second
  decoding). Assert exact native path or actual macro result. Cover malformed
  URL/unsupported native conversion (including NUL) with truthful typed errors;
  platform-dependent hosts/drive rules follow the standard APIs, not invented
  cross-platform claims. Preserve the existing ASCII and non-file controls.
- Exercise the env resolver via its real DenoSubprocess action and test actual
  primary and embedded JS macro-import paths through compiler/expander entry
  points. Use native process setup or Lykn fixtures with distinctive output,
  not a parallel decoder or static source-string assertions. The relevant path
  character population must reach each changed boundary. Source and embedded
  byte equality is necessary but is not runtime proof by itself.
- Use isolated owned XDG/cache homes when proving embedded behavior so stale
  version-only materializations cannot make a changed payload appear tested.
  Do not purge shared user caches or redesign cache identity. If normal product
  recovery still requires unapproved cache changes, report exact evidence.
- Re-run the exact failing generated scaffolding workflow at the authoritative
  spaced task path; retain old/new pre-repair trace plus repaired candidate
  result. No checkout relocation, alternate shadow tree or gate weakening.
- Complete original S01-06 actual runtime-denial controls for undeclared
  read/env/write/net after public add, proving generated policy is in effect
  with distinctive success controls. Original S01-07 must also prove plugin
  invocation succeeds with a deliberately broken consumer build without running
  that build. Your candid closing report currently leaves these unexecuted;
  they are existing required criteria, not deferred/waived work.
- Check actual core command/alias collision population; no unsupported claim
  from testing only one core name. Retain independent old-host static receipt,
  separate from generic tests: no foreign-binary absent skip counted green and
  no historical-binary dependency in include-ignored CI.
- Root's immutable prose review found examples/plugins/README.md says a
  "0.6 host" rejects buildPolicy, which also describes the updated host. Use
  "older/pre-onboarding host" as the guide already does; do not invent a release
  version floor. Keep source/descriptor v1 distinct from provider grammar.
- Run focused path tests and affected plugin/process matrix, then unchanged
  native full `make check`. Retain all failed attempts and exact populations.
  Existing full-gate/real current Linux obligations remain. macOS proof never
  supplies a Linux or Windows witness.

## Ownership and return

On actual issue, CC receives exclusive source/index/build lease for this bounded
correction; CDC remains independent and authors no product fixes. Original seven
S01 files may change only to complete original obligations/affected regressions.
Additional scope is the three native expander sites, source/embedded macro
helper, necessary native/Lykn regression tests, Cargo.toml/Cargo.lock and exact
source/embedded/root Deno dependency metadata/locks. Explain any further file
before touching it. No general dependency/cache/build/resolver redesign.

Delegated planning writes stay ONLY `artifacts/cc-execution.md` and
`closing-report.md`. Update report's stale pending-commit line to actual
b76773e5, preserve its original partial/gate-failed disposition as history, then
record this correction/candidate. No canonical plan/ledger/prompt/independent
verification mutation by CC. CDC commits delegated records after lease return.

All source commits name exact files and use `git commit --only`, with contiguous
trailers `Co-authored-by: Codex <noreply@openai.com>` and
`Co-authored-by: Billo AI <ai-engineering@billo.systems>`. Use normal authorized
escalation for this codehome worktree as needed; never copy/shadow/relocate it.
Preserve accepted old worktrees and unknown changes. No push, remote CI, merge,
publication, book edits, S02 or human UAT close authority.

Return exact commits/status, dependency footprint/locked-input ownership, all
nine row proposals with actual receipts/limits, corrected reading/readback,
executed correction1/5, old/new/repaired scaffold trace, focused/full gate results
and source/index/build lease. If a gate fails, return its real failure; do not
invent platform success or silently defer a named row. CDC independently reviews
the combined candidate before any local acceptance or sequencing amendment.
