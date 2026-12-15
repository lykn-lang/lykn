# S25 CC execution record — Gate A intake

Status: required-reading and preflight readback complete; **no product/helper
mutation, build, or candidate test had occurred at intake**. CDC reviewed all
196 lines and accepted the pre-edit checkpoint; Gate A work may now proceed
under the issued prompt, with diagnostics dormant and Book read-only.

## Assignment and live inputs

- Prompt: `slice25-native-closed-match-coverage/cc-prompt.md`; current planning
  HEAD `596f168519da164ad4c30621c0c3bd095be92eb5` (branch `planning`, clean).
- Source: `/private/tmp/lykn-p03-a01-s25-source`, branch
  `codex/p03-a01-s25-native-coverage`, exact HEAD
  `e4d431b7612c785ee624df5e69434d41926de7db`; clean.
- Read-only Book: `/private/tmp/lykn-p03-a01-s25-book`, branch
  `codex/p03-a01-s25-native-book`, exact HEAD
  `6461a26dfd4dca82125de40a8637c9a8397e626d`; clean.
- Preserved e4 native CLI: `target/s25-baseline/lykn`, SHA256
  `011761c8b12953b84c126c9a06538fc1bb0a12b065871b97e80a7ff7bdc2b557`.
  The prompt supplies the actual Deno 2.9.6 binary and absolute cache roots.
  No command setup failure was encountered; no build/test command was run.

## Required reading and coverage

Loaded the complete prompt (350 lines), current slice plan (330), ledger (21),
scope evidence (185), Project11 exhaustiveness contract (107), source AGENTS
(197), and Book AGENTS (111). The plan and ledger keep all eight NC rows open.
Loaded the installed collaboration-framework and rust-guidelines entrypoints
in full (587 and 611 lines respectively), testing (35), work-verification
(51), Lykn source skill (898), and anti-pattern guide 09 (1129). Loaded the
required sections in full: implementation-prompt-authoring 07 (532 lines,
including all four named sections); project-management README (232), guide 02
(per-slice artifacts and iteration preservation), guide 03 (authority,
increments and iteration); methodology 01 (roles/shared invariants,
Two-Contributor, Autonomous Mode); testing guides 01/03; work-verification
guides 01/02/05; Rust AP-04/AP-08/AP-12/AP-58 and TD-06 complete entries; and
the three named source philosophy principles. Reads were bounded to avoid
truncation. No conditional Gate B or Book chapters were loaded because they
are not current authority.

Loaded source-specific complete sections/definitions in e4:

- `analysis/mod.rs`: imports and `AnalyzedUnit`; declaration-collection and
  `analyze` phases; `Analyze::check` dispatch and root `SurfaceForm::Match`
  branch (lines 1–315).
- `analysis/match_check.rs`: complete production checker and pattern-derived
  owner inference (lines 1–320); all five S23/S24 structural row regressions
  (lines 828–970).
- `analysis/pattern.rs`: complete production `DeconPattern` and
  `deconstruct_pattern` mapping (lines 1–120).
- `analysis/local_types.rs`: complete owner/case handles, registration,
  declaration and constructor projection, owner/case lookup, and direct type
  view (lines 1–270); `type_registry.rs`: registration plus constructor,
  owner, full-family and local-case APIs (lines 1–160).
- `analysis/lexical_owners.rs`: owner facts/locators, top-level binding
  collection, sequence/binding traversal, classified expression visitor,
  raw expression roles, match clauses, function/class regions, pattern
  introductions, and alias/shadow helpers (lines 1–1735; test tail not needed).
- `resolver.rs`: complete `ScopePlan` and `scope_plan_with_shadowed`, including
  native match clause projection, plus enclosing-declaration, grouped-bind and
  scoped-let slot helpers and their sequencing (lines 44–346, 729–879).
- `classifier/mod.rs`: complete `classify_nested_statement`; `classifier/forms.rs`:
  complete match clause scopes/parser, match classifier, captured pattern and
  object-pattern classification (lines 2341–2580).
- `lexical_regions.rs`: function/class region identities and paths,
  `function_regions`, default path/value projection and `at_path` (lines
  1–110, 200–285, 500–575). Paths distinguish a traversal occurrence; they
  are not spans or binding identities.
- `emitter/forms.rs`: complete `emit_type` (lines 3806–3860); emitter
  `runtime_names.rs`: current parameter-default traversal, return-value
  tracking, and parameter/body environment split (lines 938–1035,
  1778–1875, 2235–2305), plus its e4 delta.
- `crates/lykn-cli/src/compile.rs`: compile validation and complete
  `prepare_source` pipeline (lines 52–145); `doctest.rs`: complete real fence
  extraction and section/continue assignment (lines 112–258, 302–368).

The current e4−d5 delta was inspected by name, stat and relevant changed
content. It is nine existing formatter/reader/runtime-name paths: Cargo lock
and CLI dependency, native fmt command, new source-preserving formatter and
its integration tests, native fmt tests, lexer source byte/comment ranges,
runtime parameter-environment/default semantics, and CLI guide 15. No
analysis/resolver implementation is in that delta. Preserve all of it. In
particular, `runtime_names.rs` now reports whether a real parameter expression
exists, including nested defaults/negative numeric pattern keys, and uses that
result to split parameter and body var ownership; do not regress or reinterpret
its writer boundary.

CDC added the exact-name identity boundary from
`emitter/runtime_names.rs::exact_spelling_shadowing_and_escaped_physical_collision_are_distinct`
(around line 3634): source spelling/binding identity remains distinct from
normalized physical JS-name collision handling. The producer environment must
not conflate declarations because `to_js_identifier` maps them to one physical
name. Actual emitted payload/discriminant keys still require the writer's
conversion behavior.

## Contract readback

Current native analysis checks only root `SurfaceForm::Match` in
`Analyze::check`. `check_match_with_owner_lookup` binds the subject as
`_target`; its inferred owner is derived from constructor patterns, then the
shared Maranget exhaustiveness/usefulness matrices process those patterns.
S23/S24 retain the rule that only prior unrestricted, unguarded patterns
guarantee reachability. This means existing `TypeRegistry` membership is not
subject membership evidence.

`LocalTypes` does provide unit-scoped `OwnerRef`/`CaseRef`: owner identity is
the analyzed unit plus declaration key; a case adds normalized case key and
constructor index, resolved back against the owning forms. `TypeRegistry`
projects constructor definitions, fields and a full declared family and maps
local constructors back to `CaseRef`. Neither API observes the value assigned
to a subject. `LexicalOwners` captures annotation/alias owner facts and uses
shadow barriers, but has no general expression producer identity. A
`NameRes::BindingRef` likewise does not itself identify the declaration/value.
The proof must therefore preserve a real producer-to-case identity and check
against the complete `OwnerRef` family, carrying the producing `CaseRef` only
for runtime-observation safety.

The existing syntax routes are reusable: `resolver::scope_plan_with_shadowed`
and its occurrence machinery distinguish actual native `match`, independent
call operands, grouped/scoped initializer order, conditional/body scopes,
functions and classes; `lexical_regions` supplies existing executable paths;
`classify_nested_statement` accepts only dispatchable heads through the native
classifier. The existing `LexicalOwners` visitor shows where classified
surface forms, raw kernel writer roles, match subjects/guards/bodies, defaults,
contracts and class members are executable, and where quote, patterns,
annotations and raw data remain opaque. Reuse these structures, not a second
parser or a tree-wide raw `match` grep. `prepare_source` is the real
reader→expander→resolver→compile-validation→classifier→analysis route.

Representation remains a hard proof boundary: fielded constructors emit an
ordinary object literal with `tag` first and payload properties afterward,
so a field named `tag` overwrites the discriminant; zero-field constructors
emit shared `const` objects. No const, zero-field reference, tag spelling,
pattern family or type assertion proves fresh membership. An opaque inherited
getter in a pattern or an effectful guard can mutate a fresh target before a
later arm; decline that enclosing proof. The approved narrow envelope is a
fresh fielded local constructor result with a proven lexical producer identity,
safe non-colliding representation and safe arm observations. Aliases and
other guards remain unproved; literal `true` is still a guarded/partial arm.
Do not expand into effect analysis or runtime representation repair.

Writer boundary: `typed-default-complete.lykn` is syntactically a complete
match in a parameter default, but the existing default writer emits it as raw
`match(...)`, which can fail at runtime. It is not a retained surface match
occurrence and must not be certified or newly rejected as one. In contrast,
`:pre`/`:post` matches in `contract-executable-match.lykn` are retained
expressions and remain statically visitable even with assertions stripped.
The e4 parameter/body environment split is binding: later body declarations
must not be guessed into default evaluation, while actual same-region hoisted
writer shadows (including `later-nested-producer.lykn`) are respected.

The real CLI validation route is mandatory for the future census: observer
sightings alone are not accepted baseline behavior; native `check` has
file-aware `prepare_source` validation and no strip flag. Doctest markdown
population must use the actual `extract_blocks_with_fences` and section
assignment/continue semantics, not a second markdown parser. Gate A remains a
dormant private proof/traversal and actual native migration inventory only;
it does not switch live diagnostics or edit Book. No Rust dependency or
nominal activation appears necessary for the narrow proof; if implementation
requires a resolver, writer, or representation change, stop for a concrete
dependency decision.

## Required fixture data: exact committed population and hashes

The named committed planning-tree query
`git ls-files '.../slice25-native-closed-match-coverage/artifacts/fixtures/*.lykn'`
returned **23 tracked `.lykn` inputs** (17 scoped plus 6 opening controls),
not 24; 137 source lines total. No untracked file was added to the population.
Every input was opened/read in full, and SHA256 is recorded here. These are
frozen inputs; no source was rewritten.

| Input | SHA256 | Baseline/prospective disposition from exact source |
| --- | --- | --- |
| `contract-executable-match.lykn` | `c4e26e61e57acf12bca2fb3c98c6808eba43ccc15fdc9d630183d78f15ae564c` | Real retained pre/post matches over fresh fielded `Filled`; visit both, including strip mode. |
| `default-before-body-shadow.lykn` | `6ea6643cd490d2847e2ea09774be396f30d2e09edb3bef5aebdc69dc0b8dfd62` | Parameter default precedes a later local `Filled` function; respect split environments and actual function shadow. |
| `direct-partial.lykn` | `4a0387ded1cc2a82c76304bc17b9b3f216eb91a4cba5271617cebeb2e33c71a7` | Fresh `Filled` match in bind initializer missing full-family `Empty`; baseline accepts, prospective proof is incomplete. |
| `escaped-alias.lykn` | `11e97820eba563c3a35eedc58dbaa7a95d4c495547011a638820ca067f2311f8` | Mutable alias changes held value's tag; no fresh proof. |
| `guard-mutates-subject.lykn` | `9e10b905638a144105f27b3461590d5c54b490099a600fe1aa55132b15e75b1a` | Whole-binding guard mutates tag then returns false; decline enclosing proof. |
| `later-nested-producer.lykn` | `9170967f871add25d01dae6284db4e95a8df68d07d5dbc16074e461ddeea760c` | Later same-function nested `Filled` declaration is hoisted and shadows apparent producer. |
| `pattern-mutates-subject.lykn` | `22e913552f60399fb59a4cd2b52b58acc63ec64f4cef019c09d145b96a29af9e` | Root inherited getter mutates tag during structural pattern observation; decline enclosing proof. |
| `producer-eval-assigned.lykn` | `20fd03e06a75b359ff3cb859f10fe5359e6291fe67a173123b3c80b15cc15c38` | Direct eval reassigns lexical `Filled`; treat genuine opaque direct lexical eval as a barrier. |
| `shadowed-constructor.lykn` | `5458e372e8117643a43c36e1037b8c7e4ec4a0ea5feb07dc19f066aa81eb218f` | Parameter shadows `Filled` and supplies foreign tag object; name alone is not producer proof. |
| `shape-bind-complete.lykn` | `e15103ccc87e5bbc9fe3705603e2078d17de8f299ae041e0bebd280fe2848876` | Existing complete bind-initializer control; current root-only analysis accepts. |
| `shape-bind-partial.lykn` | `3b7f12928b86d171c62275e3af1ca9bb51c31ffc243946dfe124bbcdd01c03cb` | Existing incomplete bind-initializer control; current analysis accepts, migration candidate. |
| `shape-fn-complete.lykn` | `bf3fbd8655d67cb593d99e7c50a1d70e740e381fbb6be58006f17ee651134db6` | Existing complete function-body control. |
| `shape-macro-partial.lykn` | `a853d1bd3ff40ff64ea2bfea918e8f606d853f64c297de6d3bf1600809995970` | Real macro expands to root partial match; current native CLI rejects (legacy diagnostic control). |
| `shape-nested-if.lykn` | `a73be0c574afc47914bcd70c1022634d74b632010685979090b910c6519800b0` | Existing complete conditional-nested control. |
| `shape-param-shadow.lykn` | `bde0b8b38a307a47d40196f6ec9600c3252b10c0ed3be57c4b240a60e3ea0a14` | Function parameter shadows producer name; leave match unproved. |
| `shape-tag-collision.lykn` | `65d240854fa116d74d89548ecfa073f26e378f532786c4a9375c379d83402fc9` | Payload field `tag` is emitted after discriminant; exclude owner from proof. |
| `shape-top-complete.lykn` | `d0e5b9e1f3618312151b516883c819588c157478c952414d47b76e0d69a63813` | Existing complete root match; current native accepts. |
| `shape-top-partial.lykn` | `0fa6f056ecac39dad6eae253e86b4bcebc134ef791c66170b850d898c1ce895a` | Existing root partial match; current native rejects with missing `Empty`. |
| `shape-wrong-owner.lykn` | `4bd8aa653eac6facb3e5920dc899c3bb9122ccf45eb2467cafb6c5a95bf3fa43` | Red/Green rows over fresh Shape; baseline accepts pattern-derived family, future full Shape family must expose wrong-owner arm. |
| `tag-field.lykn` | `6e0a2d9c7de93c5c69693d25889d6b4f1ffadc5f0641fbc93282221adc7078fa` | Actual emitted duplicate `tag` property; fresh-looking producer is unsafe. |
| `typed-default-complete.lykn` | `9f7e7ff9abb96d602264b137873c297c2cfe72b75bca2c8a37da01472867eadd` | Syntactic complete match is a raw writer boundary, not a retained match occurrence. |
| `wrong-owner-arms.lykn` | `3453d3414c28fb69df8021f7d4df5f172979e470972982d1fb0794c2e098df81` | Root fresh Shape with Stoplight rows currently compiles but fails runtime; prospective full-family validation needs one primary wrong-owner fact. |
| `zero-field-singleton.lykn` | `9e6e82718e19457189cad0e2d732a8626fd13e1c3479121e40c872763944630c` | Shared zero-field `Empty` was mutated before match; no fresh proof. |

## Pre-mutation checkpoint

Required intake is complete and its ordering is explicit: all listed reading,
status/pin checks, exact fixture enumeration/content/hash queries and source
delta review preceded product/helper work. CDC's review passed the pre-edit
checkpoint. The source and Book worktrees were clean at that boundary; no
output log, test, build or helper existed before approval. Subsequent Gate A
changes and evidence will be recorded below without activating diagnostics or
editing Book.

## Gate A implementation and evidence

Source work was performed at `/private/tmp/lykn-p03-a01-s25-source`, branch
`codex/p03-a01-s25-native-coverage`, based on exact source pin
`e4d431b7612c785ee624df5e69434d41926de7db`. The Book worktree remained
read-only at `6461a26`. The only product paths changed are
`crates/lykn-lang/src/analysis/mod.rs`, the new private
`crates/lykn-lang/src/analysis/match_subject.rs`, and
`crates/lykn-cli/src/doctest.rs`.

The implementation is dormant: the subject proof and occurrence traversal
are private and registered only under `cfg(test)`. Production analysis uses
the shared declaration collection extraction without enabling new diagnostics.
The visitor keeps structural occurrence paths unique across sibling operands,
surface pre/post/body regions, raw-function bodies/defaults, and nested
matches. Proof is tied to a fresh fielded producer and its resolved owner
family; safe observation is separate from Maranget coverage credit. Unresolved
or unsafe producer, guard, inherited-read, tag-collision, zero-field, and
shadow cases remain unproved. Raw typed defaults are not counted as retained
surface matches; executable contract matches remain visitable in strip mode.
The doctest extraction seam reuses the generator's actual accumulated block
sources and remains test-only.

The retained census is the successful frozen run3 under
`/private/tmp/lykn-p03-a01-s25-source/target/s25-census-run3`; it was not rerun
against a later helper version. Its source population is 265 tracked `.lykn`/
`.lyk` files. The documentation population is 31 source Markdown files plus
376 tracked Book `src/` Markdown files (407 total), yielding 962 extracted
blocks: 910 ordinary, 2 continue, 16 compile-fail annotated, 31 skipped, and
3 fragment blocks. The actual sealed e4 CLI was used for 928 compiler-source
blocks. The report records 77 source sites (7 proved complete, 70 unproved,
4 stage-failed units) and 61 documentation sites (0 proved, 61 unproved,
4 stage-failed units). Parent's independent Lykn metadata query against these
raw run3 records verified unique IDs/population reconciliation, no accepted
stage failures, no accepted legacy rejects misclassified, and zero projected
new invalid units. Its separate source and run3 evidence are in
`artifacts/tooling/cdc-census-query.lykn` and
`artifacts/cdc-verification.md`; this is attributed independent evidence,
not a rerun by this agent.

The later run4 attempt is preserved under
`/private/tmp/lykn-p03-a01-s25-source/target/s25-census-run4`. It failed at the
late input-hash step because the helper passed the source root and
`/project.json` as separate `shasum` arguments (`Is a directory` and `No such
file or directory`). The helper path construction was corrected. Run5 was not
started; no run4 result or final-helper rerun is claimed. The run3 raw
documentation CLI partitions predate the final corrected partition labels;
the independent Lykn query cross-linked actual CLI outcomes to the raw unit
records. `project.local.json` is absent at the source root; effective imports
come from tracked `project.json`.

The canonical retained-region native suite contains 17 proven-complete match
occurrences. Its exact source is
`target/s25-observer-input/region-suite.lykn` (SHA256
`58dea16d3e69177aac7678c68266a7d4702a116877c917e06c23ab893da8e3fa`),
generated JS is `target/s25-observer-input/region-suite.js` (SHA256
`9191ece66e650099257d3ccfff92b7b791d501b7179ab368ee39ab8b66e020aa`), and
real Deno execution printed `85` and exited 0. The native request/report are
`target/s25-observer-input/region-suite-request.json` and
`target/s25-observer-input/region-suite-native-report.json`. The test selector
is `analysis::match_subject::tests::canonical_retained_region_suite_has_only_proven_complete_occurrences`.
The class statement-field case is retained for static analysis but is a
runtime boundary: sealed CLI check/compile passed, while emitted JavaScript
fails with `SyntaxError: Unexpected token target__gensym0` in that field
initializer. The value-context class and class-expression field controls
execute successfully. No emitter repair is part of Gate A.

The sealed baseline controls for direct partial, literal-true guarded partial,
and a nested match within an opaque guard all pass check/compile and execute
with outputs `7`, `7`, and `true`, respectively. The observer reports the
partial outer occurrences unproved/incomplete as appropriate while retaining
the independently proven nested match with missing `Empty`. Real expanded
macro partial control remains the baseline legacy diagnostic case. Raw
typed-default match is excluded as an unretained writer form. Parent's
independent baseline/candidate parity covered six configurations and twelve
compiles with identical diagnostics and complete JavaScript/`.d.ts`; its
actual `lykn test --docs` continue/skip/fragment fixture passed 3/3 public
compile-string tests with 2 skipped and generated directories byte-identical.

Final focused checks after the class-field restoration and canonical-suite
update: `cargo test -p lykn-lang analysis::match_subject --locked --offline`
passed 17/17; `cargo test -p lykn-lang analysis:: --locked --offline` passed
173/173; `cargo test -p lykn-cli doctest::tests --locked --offline` passed
59/59; `cargo fmt --check` passed; and
`cargo clippy -p lykn-lang -p lykn-cli --all-targets --locked --offline --
-D warnings` passed. The private recursive visitor has exactly five
`#[allow(clippy::too_many_arguments)]` style annotations; they suppress no
correctness or safety lint. The explicit path/scope/output layout and partial
stable-context consolidation keep state transitions auditable at recursive
edges. Canonical `make check` was not run in Gate A and remains a later gate.

No live diagnostic switch, Book edit, source integration, push, or remote CI
was performed. This record is Gate A evidence, not slice closure or Gate B
acceptance. The run3 snapshot, run4 failure, and later test chronology are
preserved as observed; no counts are inferred from earlier global baselines.
The source candidate was committed locally as
`ad8281de716d80f6c6b4ddfce88092e3db11d773`; its tree contains exactly the
three source paths listed above and the source worktree is clean. This commit
has not been integrated or pushed.

### Final verification rerun and independent paired partial

The first final `cargo test -p lykn-lang analysis:: --locked --offline` run
used the default process `PATH`; it exited 101 with 171 passed and the two
real-Deno macro tests failing because Deno could not be spawned. An escalated
retry without the prompt's Deno path still failed with the explicit
`user-defined macros require Deno` error. The corrected retry used the prompt's
actual Deno executable at `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` on
`PATH`, plus the assigned `DENO_DIR` and `XDG_CACHE_HOME` caches; it passed
173/173. No test was skipped or substituted. The final CLI doctest selector
passed 59/59, `cargo fmt --check` passed, and
`cargo clippy -p lykn-lang -p lykn-cli --all-targets --locked --offline --
-D warnings` passed.

CDC independently ran the paired incomplete 17-occurrence retained-region
source `/private/tmp/lykn-s25-cdc/target/region-suite-partial.lykn` (SHA256
`f5b2d4faef11d6634b77b11ac5c0e7b9f1087bcf440e28d4b953268da9e0d4d4`). The
sealed CLI accepted check and compile; real Deno printed `85` in both checked
and strip modes. The native observer reported 17 unique `Shape`/`Filled`
occurrences, each missing `Empty`; CDC independently checked this through its
real Lykn metadata query. Its raw report is
`/private/tmp/lykn-s25-cdc/target/region-suite-partial-report.json` (SHA256
`e3e86e69e8ed29476ced9855cc416e2b690bef45b2c3ed0ff39196b16f420e39`). This
is attributed CDC evidence, not a run by this agent.

The durable proposed result is [gate-a-result.md](gate-a-result.md). The exact
final corrected Lykn census helper is preserved at
[`tooling/s25-census.lykn`](tooling/s25-census.lykn), SHA256
`2e6cb0dd97ac8e11bbcfe6bae08dc76645dcff12a9a361d97374adfa0097aa2d`. It is
not the original run3 helper and was not executed; run3's original helper and
exact observer test-binary snapshots were not retained/identifiable. The
sealed baseline CLI and run3 raw request/reports remain available and are
hashed with full partition/route details in `gate-a-result.md`. The final
source handoff is clean commit `ad8281de716d80f6c6b4ddfce88092e3db11d773`;
no source or Book paths were changed after that commit.

CDC subsequently derived CLI partitions from the retained run3 raw records via
its executed Lykn metadata query (not a census rerun): 259 source accepted/6
rejected; docs 895 ordinary/continue successes/17 rejects, plus 2 successful
and 14 rejected compile-fail-annotated blocks. The query source/output are
`/private/tmp/lykn-s25-cdc/target/cli-partitions.lykn` and
`/private/tmp/lykn-s25-cdc/target/cli-partitions-run3.json`. Full partition
and attribution details are in [gate-a-result.md](gate-a-result.md).
