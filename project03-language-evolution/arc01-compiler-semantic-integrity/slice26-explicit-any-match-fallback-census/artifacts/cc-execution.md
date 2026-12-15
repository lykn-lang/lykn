# S26 CC execution receipt

## Intake checkpoint — 2026-12-15

This receipt begins the authorized planning and migration census only. The
current assignment is the complete 171-line `cc-prompt.md`; I read the complete
166-line `slice-plan.md` and 13-line five-row `ledger.md`. The assignment's
required-reading section is the mutation gate: this checkpoint is recorded
before any observer patch, census helper, population query, or candidate run.
No source or planning helper mutation and no census command has occurred.

### Homes and state

- Source home: `/private/tmp/lykn-p03-a01-s26-census`, branch
  `codex/p03-a01-s26-census`, exact `HEAD
  5718221306e695cb4cc4d126e5c3e570d6d1f2a7`; clean status. The source `AGENTS.md`
  (197 lines) was read in full.
- Read-only Book: `/private/tmp/lykn-p03-a01-s25-book`, branch
  `codex/p03-a01-s25-native-book`, exact `HEAD
  2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5`; clean status. Read Chapter 10
  §§5 and 7 and Chapter 7 §1 for existing input/claim boundaries.
- Planning home is concurrently owned. Its current `HEAD` is
  `d0ce2d63ddd1b223f4ff2294ff1c55a70a66f36a`; existing dirty CDC verification
  and Project09 root-UI receipts are preserved. This CC owns only this receipt,
  `artifacts/census-result.md`, and scoped Lykn tooling/evidence under this
  slice. CDC owns plan, ledger, checkpoint and planning commit.

### Required reads and source-cited readback

The retained collaboration-framework 3.2, project-management and
prompt-authoring intake material was applied, along with the current
project-management wayfinder and work-verification evidence-strength guidance.
The Rust guidance re-attestation covered `rust-guidelines`' anti-patterns,
core idioms, ownership/borrowing, type design and error handling; testing
guidance covered testing discipline. The Lykn source-only/tooling rules were
re-read in source `AGENTS.md` and `docs/philosophy.md` (465 lines). No JavaScript
or Deno source is being authored.

At source commit `57182213`, `skills/lykn/SKILL.md`'s function section (read
around lines 172–340) requires typed parameters and calls `:any` the explicit
opt-out; its match section describes compiler-enforced exhaustiveness. The
relevant Guide05 material is lines 18–68 (`:any` has no runtime check) and
608–665 (the older broad exhaustiveness claims). A precise diff from source
baseline `b58e10eba4cf4a5b70843ad383d02fbe0fa417f7` showed only unrelated
function-tail `try`/finalizer additions in those two documents; no S26
`:any`/match guidance changed. The Book's current §§5/7 already say structural
matching still lacks a universal fallback requirement and distinguish the
newly proved closed-family subset.

The complete 107-line Project11 exhaustiveness contract and the migration/open
fallback clauses of its 197-line implementation sequence remain binding
context. The contract says `:any`, arbitrary JS objects, JSON/dynamic copies
without retained provenance are open; source must provide an explicit
unguarded fallback for open matches, and guarded clauses supply no guaranteed
coverage. Pattern spellings do not prove a closed subject. Migration inventory
precedes enforcement; the current assignment is a bounded first component,
not authority to enable that policy or edit the Book.

The native source surface contains enough structured formal data for the
bounded identity question. In `crates/lykn-lang/src/ast/surface.rs:4–60`,
`TypedParam` retains type name, raw name, name span, optional default and rest
flag, while `ParamShape` distinguishes simple from object/array destructuring.
`classifier/forms.rs:2834–2984` parses ordinary typed formals, default formals,
rest formals and destructuring as distinct cases. `ParamShape::bound_names`
also shows why a destructured leaf cannot be mistaken for a whole formal.

The current S25 visitor in `analysis/match_subject.rs` already identifies
retained classified matches and walks their actual expression regions:
`observe_forms` and unit-wide invalidation are at lines 169–228;
`visit_surface_clause` enters typed clause scopes at 1018–1085;
`visit_param_defaults` marks native surface spellings in raw defaults as
`RawDefault` at 1087–1172; executable expression routing begins at 1221;
raw function and class region traversal is at 1526–1825. Raw function formal
names are obtained through existing `kernel_param_names`; class methods also
shadow their raw parameters. The root/path/span tuple is the occurrence
identity; span alone may collide after macro expansion.

Current `ProducerScope` (`match_subject.rs:71–95`) has a raw-name
`HashSet<String>` of shadows plus shared effect state and deferred declaration
barriers. `shadow()` records names and `callable_scope()` clones captured state
then installs deferred declaration shadows. This is the appropriate existing
scope event seam, but it carries no formal-origin identity or annotation.
`observe_match` (`:100–166`) sees only a classified `SurfaceForm::Match` and
its whole `SExpr` target. `NameRes` (`ast/sexpr.rs:16–25`) has only
`Unresolved`, `BindingDef` and `BindingRef`, not a unique lexical binding ID;
resolver `scope_plan_with_shadowed` (`resolver.rs:186–195`) uses a borrowed
shadow predicate. Thus neither raw name equality nor `NameRes` by itself
establishes the active formal origin. A test-only map must be keyed to a
unique source formal identity and updated at the existing parameter/shadow/
callable events. Only an exact direct symbolic target may count; aliases,
members, calls and literals are other/unproved categories. Surface `Simple`
formals with explicit `:any`, no default and no rest flag form the active
stratum. Default, rest, destructured and raw kernel parameter shapes remain
reported separately, and other typed formals/shadowed locals remain out of it.

The existing actual native request seam is the test-only
`LYKN_S25_NATIVE_REQUEST` test in `match_subject.rs:2143–2163`, followed by
`observe_request_unit` (`:2166 onward`), which reads/expands/resolves,
classifies strict `.lykn` versus lax `.lyk`, collects analysis inputs and
reports the current `analysis` plus observer facts. Preserve the meaning of
that current analysis field; additive formal/catch-all facts stay test-only.
The current real doctest extractor seam is
`crates/lykn-cli/src/doctest.rs:841–880`, selected by
`doctest::tests::s25_extraction_request_report`, using
`LYKN_S25_DOCTEST_REQUEST`; it extracts real Markdown/HTML fences with
annotations and grouping behavior rather than scanning text independently.

The source CLI path (`crates/lykn-cli/src/compile.rs:120–151`) reads source,
loads effective project imports, expands, resolves, validates and strictly
classifies `.lykn` while `.lyk` uses its existing lax classifier route, then
analyzes. For extracted docs, `main.rs:621–645` constructs a synthetic filename
inside the supplied `--source-context-path`; that option is a directory, while
the observer's source path remains the original document. Effective imports
come from source-root `project.json` (`config.rs:537–565`) with optional
`project.local.json` keys merged last. Under census CWD
`/private/tmp/lykn-p03-a01-s26-census`, `project.json` SHA256 is
`6c87aae5329749ae2011dff30a0952f4766575b898e14ca56c406fc0ae2ad3fb`; it maps
`lang/`, `browser/`, `testing/`, `htmx/`, `@lykn/consl` to generated targets and
`astring` to npm. `project.local.json` is absent. Config discovery is CWD-based;
document parent is used only for relative source import resolution. No empty
config fallback is being invented for the census.

Toolchain and frozen tools match the prompt: Rust/Cargo 1.97.0 and Deno 2.9.6
at `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`; sealed
`target/s26-baseline/lykn` SHA256
`5c6ec115c6afca73265ac475532b47717f9d43c9ccdd9aa896e6aa29247895ca`;
sealed extractor SHA256
`4e915041a4c03e2b16c5cb36b4fd24ae84684ed41800dd3bd72468dbcb6b68fb`;
clean native observer SHA256
`5769a748d33f5226fec4f6d8128563b77a7aea35a5b9a9f9a585cb909eabaa69`. Census
commands will use the exact prompt PATH, DENO_DIR and XDG_CACHE_HOME on each
invocation and coordinate Cargo locks with CDC. The prompt's raw populations
(293 source `.lykn`/`.lyk` and 376 Book `src` Markdown/HTML files) are cross-checks,
not parsed result counts. Actual Make source-doc roots and the Book's `lisp`
and `lykn` fence tags must be derived with the sealed extractor.

Root owns the four named independent control modules under
`/private/tmp/lykn-s26-root-review/target/`; they are not the population. Root
has also supplied `formal-boundaries.lykn` as an economical separate
default/rest/destructured control, not as an addition to the active simple
formal census. Reuse those exact controls and their ownership. Book 10.5 and
10.7 are proposal-only context. The S26 endpoint remains an independently
reconciled planning census and Operator checkpoint; no live enforcement,
Book implementation, release, source commit or integration follows
automatically.

### Research and census execution

CDC accepted the intake/readback before the test-only source patch. The only
source path changed was `crates/lykn-lang/src/analysis/match_subject.rs`; no
shipping diagnostic, analyzer policy, resolver, classifier, emitter, or public
API was changed. The final working-tree source file SHA256 is
`cf4ada6948c7d5caa05b6fd645609d396f581c4c9ec0105f4c46a0c1c5aa518a`. Its
archived `git diff --binary` patch is
`artifacts/receipts/s26-match-subject-observer.patch`, SHA256
`dc8e573e8d81173e580cd3833b29802d578cebffc587ab4560a13bc1fc85ce05`. The
different hashes identify the source file and its diff representation. The
patch archive was verified byte-identical to the source worktree's generated
diff before source restoration.

Focused tests completed: the first 4-test attempt had 3 pass and 1 fail
because a test source string lacked a newline between `:returns` and `:body`;
that fixture-only syntax error was corrected. The focused selection then passed
4/4, the full `analysis::match_subject::tests` selection passed 24/24, and
`cargo clippy --locked --offline -p lykn-lang --tests -- -D warnings` passed.
`cargo fmt --all` was run. Current test binary SHA256:
`d02a32242d3999705997aeb7929fabe74f2a0204628276e344d64eb8ef3be335` at
`target/debug/deps/lykn_lang-acd79b76ebf8b533`.

The two immutable requests were supplied by root's real Lykn request builder;
they were not reconstructed. Source request `population-source-native-request.json`
SHA256 `7012eaa12be35b5435de5965c77862abcff0fbd64124dffa398d74e0001de969`
contains 293 units. Documentation request
`population-doc-native-request.json` SHA256
`e86cd7748596560c2df0eefca6b9ca23238e442d32a630781f3a58eec11533ab`
contains 922 extracted inputs.

#### Preserved real observer attempts

1. First source request invocation without the specified PATH/environment and
   sandbox file access exited 0 as a test harness but produced 124
   `Operation not permitted` expansion failures. The report is preserved at
   `/private/tmp/lykn-s26-root-review/target/population-source-native-report-sandbox-attempt.json`,
   SHA256 `69c2d988fdf4fd983cd7246d4de46087a40cd3a64b58c5207da8999d75439786`.
2. A first escalated source retry omitted the prescribed Deno PATH and produced
   `user-defined macros require Deno` expansion failures. Preserved at
   `/private/tmp/lykn-s26-root-review/target/population-source-native-report-escalated-no-deno-path.json`,
   SHA256 `5a3efb4e2e05ff998e0e3158fc8286aa0802be8b617ec8517ee61486c9d99b83`.
3. The final source run used the exact prompt PATH, DENO_DIR and XDG_CACHE_HOME
   and the actual pinned Deno 2.9.6, with escalated filesystem access for macro
   expansion. Command selector:
   `analysis::match_subject::tests::s25_native_observation_request_report --exact --nocapture`
   with `LYKN_S25_NATIVE_REQUEST` set to the unchanged source request. Harness
   exit 0 (1/1); report SHA256
   `5c67c902978b5dc12a36bb2df310c05cf6f9bad27b873d31f3314fbcd017bfbe`.
   It contains 289 complete units and 4 read/expand failures, all 4 among the
   six baseline CLI-invalid macro fixtures.
4. The first documentation run likewise recorded sandbox expansion failures;
   that report is preserved at
   `/private/tmp/lykn-s26-root-review/target/population-doc-native-report-sandbox-attempt.json`,
   SHA256 `4674136c5ad472e90b73bf68eb6fe03cd24966a1dcb2ae33c50d7f2f6ab67c4a`.
5. The final documentation run used the same exact PATH/caches and the actual
   Deno binary with escalated filesystem access. It used the unchanged docs
   request and same test selector; harness exit 0 (1/1), 0.40s. Final report
   SHA256 `10b7d6e9a259dfd1623b80a40db38f477665046366bbe1409d7ccc5e70c5f2da`;
   916 units completed and 6 failed at read/classify (1 read, 5 classify),
   with no sandbox or missing-Deno expansion errors.

The final source census therefore has 78 retained sites, including 12 active
simple-any sites: 3 already have an unguarded source fallback and 9 do not.
The final documentation census has 56 retained sites, 16 active simple-any
sites, and 0 unguarded fallbacks (16 candidate sites). Candidate IDs are in
`census-result.md`; root's real `reconcile-final-cli.lykn` joined each candidate
against the sealed actual CLI receipt. The 5 source candidate units (9 sites)
passed `check` and root separately compiled all 5 (5/5 exit 0); all 15
documentation candidate units (16 sites) compiled with exit 0.
The source CLI population is 287 accepted/6 rejected; 2 of its rejected units
had complete observer records. The six docs read/classify failures and six
independently replayed existing invalid inputs are not new candidates; the
remaining 901 docs inputs were not all CLI-replayed.

The real extractor report has 31 source docs/501 blocks/486 compiler inputs and
376 Book `src` docs/455 blocks/436 inputs (407 docs, 956 blocks, 922 inputs in
total). Skip, fragment and compile-fail annotations are preserved as distinct
extractor dispositions (31 skips: 15 source and 16 Book; 3 fragments; 16
compile-fail). No Rust/JavaScript embedded source-string scan is claimed.

#### Independent checks and limits

Root's actual sealed-CLI source receipt is
`/private/tmp/lykn-s26-root-review/target/source-cli.json`, SHA256
`32f6d8017947939bf41d7193b1e198e01dc1f34ac001821786db64ce7bd9d471`.
Root's actual extractor receipt is
`population-doc-report.json`, SHA256
`910ac1b269bbf95fc527b8174805bf59a007c37a1d60910c6a8e4794bf9e3a6e`;
actual candidate-doc CLI receipt is `doc-cli.json`, SHA256
`47360eadcbfbf1c6049a8c035e0718def1c90c5594a7b7b4ddb1784567776003`.
CDC's durable real Lykn reconciliation helper is
`artifacts/tooling/cdc-assert-census.lykn`, SHA256
`2d7716be4698905a845ecef8499134122001e4d586896688ca6e711385f7c01d`.
CDC ran it against both complete reports, checking unique occurrence IDs,
formal-origin/direct-reference consistency, fallback facts and candidate CLI
joins. Root's independent control batches and ordinary CLI generated-JS /
diagnostic parity checks are attributed checks, not CC reruns.

Root's runtime replay found a pre-existing limitation in
`examples/surface/data-types.lykn`: compile succeeds, but execution fails at
the first `Some` use with `ReferenceError: Some is not defined`, despite the
file's Option auto-import comment. This census neither repairs the Option
runtime import nor claims its positive sample executes. It is not evidence
against the observed candidate classification.

No full `make check` was required or run for this census. No Book edit/render,
source commit, production behavior change, enforcement diagnostic, integration,
push, release, or hosted CI is claimed. Generated JSON and JavaScript remain in
ignored target directories; the copied raw JSON receipts were removed from
planning to honor the prompt's generated-output boundary. The exact diff patch
is retained at `artifacts/receipts/`.

### Source worktree handback

The only changed source file was the one named above. Its diff was archived
and hash-checked before restoration. `git restore` could not acquire the
linked-worktree index lock (`Operation not permitted`), so I restored only
that file's worktree bytes from `git show HEAD:<path>`; no index operation or
other file was changed. The source home is now clean at
`5718221306e695cb4cc4d126e5c3e570d6d1f2a7`; restored source-file SHA256 is
`ea564f17fb783c5e4f896436f459cc56190d2b5bbc99f7d4899de9eb1cd66073`.
`git apply --check target/s26-match-subject-observer.patch` against that exact
clean pin passed with exit 0 and made no changes. Planning artifacts remain
uncommitted for CDC's final scoped planning commit.
