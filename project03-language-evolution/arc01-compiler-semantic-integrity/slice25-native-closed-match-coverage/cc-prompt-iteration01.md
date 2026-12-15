# S25 iteration01 — Gate B native checking and paired Book

Execute this CC implementation pass and return to Sol6.1 High CDC. Predecessor:
[cc-prompt.md](cc-prompt.md), preserved. Governing [plan](slice-plan.md),
[ledger](ledger.md), [Gate A decision](artifacts/gate-a-cdc-review.md), and
[Project11 contract](../../../project11-adt-research/artifacts/exhaustiveness-contract.md).
All NC-01…08 remain open for final delivery. This is the authorized second gate
inside S25, not a new slice or investigation.

## Authority, ownership and exact start

Operator authorized Autonomous Mode through Gate A, then Gate B after independent
acceptance. Gate A is independently accepted at clean source
`ad8281de716d80f6c6b4ddfce88092e3db11d773`, parent e4d431b7. Use the existing
source worktree `/private/tmp/lykn-p03-a01-s25-source`, branch
`codex/p03-a01-s25-native-coverage`. Book worktree
`/private/tmp/lykn-p03-a01-s25-book`, branch `codex/p03-a01-s25-native-book`,
is clean at `6461a26dfd4dca82125de40a8637c9a8397e626d`. Do not repin, rebase,
integrate, publish, push, release, trigger hosted CI or open another slice.
Canonical release i18n and concurrent Project09 planning work remain untouched.

Same expressly selected roles: Luna6 High Rust-principal CC implements; Sol6.1
High CDC independently verifies; root owns separate spot-checks and in-app Book
reading. You are not alone in these repositories: preserve others' changes and
coordinate rather than revert them. Source ownership returns to you only after
the required intake/readback checkpoint below. No extra role/model is assumed.

Own native changes in `crates/lykn-lang/src/analysis/{mod,match_subject,match_check}.rs`
and focused real tests in `crates/lykn-cli/tests/native_semantic_preparation.rs`
(or one specifically named new S25 CLI integration-test file). Keep the Gate A
doctest extraction seam intact; no new generator feature. Source caller/test
migrations outside those paths require a concrete ownership readback to CDC
before editing. No resolver, reader, emitter, representation, Cargo dependency,
public compiler/API/signature, CLI option, package build implementation or
other-project product edit is authorized.

Book edits are exactly:

- `src/part2/chapter10/3-match.md`
- `src/part2/chapter10/6-match-expression.md`
- `src/part2/chapter10/7-exhaustiveness.md`
- `src/part7/chapter33/4-three-phases.md`
- `src/part7/chapter33/5-maranget.md`
- `src/part7/chapter33/6-parallel-compiler.md`

CC may append `artifacts/cc-execution.md` and own new `artifacts/gate-b-result.md`
and scoped Lykn verification helpers under `artifacts/tooling/`. CDC owns ledger,
plan, independent verdict, retrospective and final closing report. Preserve all
issued prompts and frozen fixtures. Local exact-path source/Book commits are
authorized; no planning commit by CC.

Research helpers, scripts, command construction, JSON/validation/orchestration
and evidence processing MUST be Lykn. Native direct commands and simple
filesystem lifecycle are permitted. No Python execution or temporary parity
exception is authorized; no handwritten research JS/Node, Ruby/Fennel/jq,
research Rust CLI, replacement parser/engine, mocks, fake commands/services or
new research dependency. Generated output stays in ignored `target/` paths.
Never alter Git identity, inject bypass flags or broaden Deno permissions.

## Complete intake before dependent edits

Read this entire numbered prompt from disk and confirm the plan names it as
current. Load complete plan/ledger, Gate A decision/result, CDC verification,
CC execution, original prompt and Project11 contract; distinguish historical
run3 facts from final committed replay. Re-attest installed collaboration-
framework3.2.0 and routed project-management README/iteration rules,
engineering-methods07 intake/prompt sections, testing01/03,
work-verification01/02/05, Rust guidelines (AP-04/08/12/58, TD-06), and applicable
Lykn source skill/guides/philosophy. Existing complete reads still present in
your executing context need not be repeated; identify actual coverage and pin.
Summaries/file presence are not full text. Missing/changed content must be read.

Read source/Book AGENTS completely at the assigned worktrees; source is the Lykn
guidance home, planning is not another source tree. Load source
`skills/lykn/SKILL.md`, guide09's match/testing/source-only rules and actual
`lib/consl/README.md` local resolution instructions. Read all six Book chapters
above completely, plus current chapter10§4/§5 as context; do not edit those two.
If authoring/reviewing JS/Deno-specific material, load the installed
javascript-deno-guidelines relevant entrypoint/sections too.

Actual source context: `analysis/mod.rs` complete analyze/collection and private
Analyze check/track_scope dispatch; complete production `match_subject.rs` and
its17 regressions; `match_check.rs` production and S23/S24 tests; `pattern.rs`
deconstruction; `maranget.rs` production; LocalTypes owner/case lookup and
TypeRegistry projection. Read relevant actual compile/check/run/build/dist
consumer functions and existing native-semantic CLI tests before adding tests.
Record current paths/branches/HEAD/status, source delta and helper/test identities.
Append a coherent contract readback to cc-execution and send CDC the checkpoint
BEFORE product/Book mutation. No new Operator permission step is required.

## Concrete native implementation recipe

1. Preserve the independently accepted proof envelope, full-family query and
   actual traversal. Remove only the `cfg(test)` registration that prevents
   production use, retaining test-only JSON/env/source-echo seams under cfg(test).
   No shipping environment switch or global proof registry. Reuse the same
   collected registry/LocalTypes and typed OwnerRef/CaseRef; never certify from
   pattern names, tags, annotations or removable assertions.
2. In `analyze`, compute final occurrence facts once from the actual classified
   forms and shared collection. Final means AFTER whole-unit direct-eval and
   producer-write invalidation. Do not emit a diagnostic from a provisional
   proof later invalidated by a guard/default/callable effect.
3. Current private `Analyze::check` handles only direct root Match diagnostics;
   scope tracking is separate. For each direct root form, suppress that legacy
   match check ONLY when the final corresponding root/path occurrence is proved.
   Keep every other per-form check and all track_scope calls. Run the ordinary
   legacy root check for unproved roots exactly as before. Do not recursively
   activate old pattern-derived coverage on newly visited unproved expressions.
4. Give each final proved occurrence one authoritative coverage result from its
   full owner family, even for a currently known Filled value. Reuse the Gate A
   query; no second checker. All guarded rows remain partial, including true.
   Safe object/literal constraints still receive no whole-case credit; missing
   facts name actual owner cases even without unguarded constructor rows.
5. Factor/reuse existing constructor deconstruction/validation, genuine
   reachability and witness formatting in match_check. Preserve S23/S24's prior
   unguarded structurally-unrestricted admission rule. Keep public check_match
   behavior/signature and other Maranget consumers unchanged. Do not duplicate
   a warning loop or modify shared Maranget defaults.
6. For a proved family, a known foreign-owner constructor arm receives one
   primary error at the first offending arm, not a cascade of missing cases.
   Validate local and prelude/nonlocal constructor metadata without using it as
   subject proof. Existing unknown-constructor diagnostics must not become
   successful coverage; retain the frozen unproved-subject boundary rather than
   adding a general nested-validation policy. No double legacy/new report.
7. Bind formatting to actual Match/clause spans, not the constructor declaration,
   and retain zero-span macro occurrences independently by root/path. Borrow
   the classified form while available. Recommended private shape: create
   pending owned diagnostics at the actual visit, publish them only if final
   post-effect proof remains valid (clear/discard on invalidation). This avoids
   cloning whole ASTs to retain temporary nested classifications. A second pass
   using the SAME visitor/final facts is also contract-preserving; a second
   traversal grammar is not. Routine private helper choices remain yours.
8. Keep all emission unchanged. Root statement-class fields are surface-
   redispatched and statically visited despite the pre-existing malformed field
   writer; do not blacklist them or repair the emitter. Both bound class and
   class-expr fields work. Raw defaults are unretained match spellings; keep
   their observation exclusion while preserving executable effect discovery.

The algorithm is local, synchronous and unit-owned; no concurrency/lifecycle
service or new process API is needed. Preserve cheap typed handles and borrowed
state. The five existing narrow argument-count style allowances are disclosed;
do not add blanket lint suppressions. Do not broaden provenance, Boolean,
nested-field, primitive/open fallback, nominal/imported/library or public policy.

## Real regression and consumer gates

Use the actual Gate A ordinary CLI as the before-policy control (CDC binary
SHA b3e84d116e55e33d34806d258b9156d90a2052fb74ad1e482c65661b3afc73dd at
`/private/tmp/lykn-s25-cdc/target/candidate-build/debug/lykn`, or a verified fresh
ad828 build sealed before mutation). Retain the original e4 sealed binary too.
Before/after evidence is actual native acceptance/diagnostics and whole output,
not the compile failure of a new API/test. Do not overwrite baseline binaries.

Frozen canonical complete/partial data is in `artifacts/fixtures/`:
`canonical-regions-complete.lykn` (58dea16d…)
and `canonical-regions-partial.lykn` (f5b2d4fa…). Both before-policy modules
actually compile/run85 in checked and stripped modes. Native facts respectively
show17 complete sites and17 missing Empty. After activation complete still
accepts/runs85 with byte-identical JS; partial rejects with17 meaningful unique
occurrence results in ordinary check and both compile modes. Retain direct
root/macro controls separately: this multi-region module's first match is a
binding initializer, not a direct root Match. Use actual recorded spans.

Cover the small frozen proof/control set already accepted: guard literal true
partial; nested inner match in unproved outer target/guard; wrong owner/no
unguarded rows/constrained payload; ordinary wildcard and real redundancy;
alias/parameter/hoisted/later-local shadows versus unrelated/escaped spelling;
genuine eval/actual compound/raw-default writes; tag collision/zero-field;
own-tag partial versus inherited/prototype reads; quote/pattern/annotation,
bound match head and raw default exclusions. Do not add a wrapper cross-product.
Unproved controls retain old accept/reject category, severity/span/suggestion,
JS and runtime. Keep guard-only/structural-only behavior and authentic warnings.

Actual ordinary `check` has NO strip option. Use `compile` and
`compile --strip-assertions`; accepted outputs must preserve complete JS and
actual Deno values/exceptions. A partial constructor still needs its zero-field
sibling although its current value is Filled. Negative output files must not
be newly written where the existing command contract promises that.

Run real user-visible `run` for one accepted module and one early coverage
diagnostic. Build isolated real complete/partial workspaces and runtime-package
dist gates; do not implement consumer shortcuts. Root's retained baseline dirs
`/private/tmp/lykn-s25-root-scope/target/package-preflight/{complete,partial}`
are read-only for you. Copy config/source to owned dirs and use the sealed old
CLI to generate genuine warm partial artifacts before the new candidate; keep
source unchanged between warm baseline and rejection. Re-analysis must happen
despite emission cache hits. Dist clears only its owned isolated dist tree.
No build --browser/public bundle policy test or shared-project staging.

Gate A corpus:265 source files,31 source+376 Book docs,928 compiler units;
no projected new invalid caller. Final committed replay finds4 source and6
doc native stage failures (old run3 doc count4 was lax observer metadata);
all are baseline CLI rejects. Source77 sites=7complete/70unproved; docs61 all
unproved. Actual CLI259/6 and doc895 ordinary success/17 reject plus2 annotated
success/14 annotated reject. Preserve this provenance; do not repeat928CLI
compiles for optional metadata. Actual full tests must expose embedded-string
migrations omitted from the file/fence projection. Inspect any failure's actual
source; coordinate any out-of-scope caller before editing, never insert blanket
wildcards/skips or patch generated output.

Focused iteration tests first, then required unmodified `make check` at the
exact candidate with real Rust1.97.0 and Deno2.9.6. Do not chain make test-docs
again. Commands must actually carry prescribed PATH/cache, not merely mention
them in prose: Cargo `/Users/oubiwann/.cargo/bin`, Deno
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, absolute DENO_DIR
`/private/tmp/lykn-p03-a01-s25-source/target/s25-cache/deno`, XDG_CACHE_HOME
`/private/tmp/lykn-p03-a01-s25-source/target/s25-cache/xdg`. Both npm/remote
caches are real. Set RUSTUP_TOOLCHAIN=1.97.0 for make; no fake tool/version,
identity changes, --no-verify/--allow-dirty/--unsafe/skip or hidden permissions.

## Paired learner delivery and Book gates

Start chapter10 with a complete safe local fielded constructor example and
explicit zero-field sibling arm. Show the same source match in ordinary value
positions, then a genuinely missing sibling rejected by native CLI. Use actual
consl from the repository package, a short pinned local-resolution setup link,
and actual paired output. Keep source-first pacing; generated JS is explanatory,
not the user's workflow. A short actual emitted excerpt is fine, not invented.

Correct those six chapters' blanket every-match/open/Boolean/nested-family
claims. Explain precisely the fresh local native proof, full-family domain,
guard partiality and explicit fallback practice; don't imply new finite Boolean
semantics, arbitrary typed/aliased/foreign values or nested mutable-field proof.
Keep existing legacy checks distinct and runtime defensive failure visible.
Chapter33's metadata prelude is not an implemented mandatory library import.
Describe one shared usefulness engine with different consumers and bounded
subject evidence; remove unsupported algorithm/publication/global claims.
Correct the public path to actual `packages/lang/surface.js` / `mod.js` and
describe the maintained JS/Deno/browser path without native coverage parity.
Do not turn six-file documentation into a public analyzer/tooling repair.

Every full positive Lykn fence authored here must actually compile and execute
with paired native candidate + actual consl package/config and observed output;
run genuine negative native CLI diagnostics separately. Fence tests use the
actual public compiler and often only assert a string: state exactly what they
prove. Do not mark new native-only errors as a public compiler parity guarantee.
Use readable prose/blockquote for output; preserve the known output-fence eval/
import limitation, no S25 tooling fix. Exact Book revision/compiler pin and
all positive/negative denominators go in the receipt.

Run the real focused lisp fence gate and configured HTML/EPUB build. Toolchain:
`/private/tmp/lykn-arc08-book-baseline.snbNbOvZ/toolchain/bin/` contains actual
mdbook/mdbook-mermaid/mdbook-epub. Use Book's real make/test-build recipes and
actual EPUB archive check. Serve the real built Book with mdbook serve on a
free loopback port; send root the exact URL and current Book file/commit hashes
for in-app reading. Root owns CUA. Record AI browser observation as such, not
Operator human/edition approval. Later human/promotion gates stay held.

## Ordered return

After intake acceptance, activate/check native policy, report first actual
before/after comparison promptly, run focused regressions/real routes, then
full make check. Complete six Book files and real paired/render gates. Preserve
all failed attempts, warnings, unavailable checks and actual denominators.

Commit only exact authorized source files and six Book files locally, using
existing identity and real multiline messages with adjacent trailers:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Use explicit paths and git commit --only; inspect raw messages/parents/trees and
clean scoped states. Append execution and Gate B proposed result with this
prompt identity, all NC rows, exact local commits, tool/binary/helper identities,
commands/exits/test populations, source/Book outputs/render receipt, limits and
remaining owners. Hand source and Book ownership back to CDC and stop. No
integration/push/remote CI, next opening or self-attested final acceptance.

CDC author readiness: Gate A verdict and actual source call graph above were
reviewed; installed prompt-authoring07 was loaded in full at opening and its
design/recipe/readiness sections reloaded for this pass, as were PM iteration
filename/handoff rules. The recipe uses private Analyze::check/track_scope
separation, final post-effect facts and existing checker consumers, resolving
duplicate/stale-proof failure risks without public/writer changes. Tests
distinguish17 baseline gaps from retained complete behavior; real routes and
six Book files stay with delivery. No unresolved consequential design question
is delegated to CC; a real outside-scope dependency must be returned to CDC.
