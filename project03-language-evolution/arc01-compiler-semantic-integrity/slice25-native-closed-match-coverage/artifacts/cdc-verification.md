# S25 CDC verification

Current verdict: **accept local S25 delivery, all8 NC rows reproduced**, at
source b58e10eba4cf4a5b70843ad383d02fbe0fa417f7 and Book
2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5. Both task worktrees are clean;
no promotion/push/remote CI or next opening is authorized. See the
[eight-row close](../closing-report.md), [ledger](../ledger.md) and
[retrospective](../cdc-retrospective.md). Historical checkpoints below retain
their actual pending/failure states. Later successful source, consumer and
Book sections supersede those timepoints; do not repeat completed gates to
make old chronology read as current. Gate A acceptance at ad8281de remains
the ordered prerequisite, not the final policy candidate.

## Roles and exact baseline

Sol6.1 High CDC owns independent reproduction and acceptance. Luna6 High
Rust-principal CC owns the dedicated implementation. Root supplies separate
technical spot-checks and owns the eventual in-app Book review. This is the
authorized Two-Contributor Autonomous arrangement, not self-attested closure.

Source baseline is `e4d431b7612c785ee624df5e69434d41926de7db`, branch
`codex/p03-a01-s25-native-coverage`, worktree
`/private/tmp/lykn-p03-a01-s25-source`. Book is unchanged at
`6461a26dfd4dca82125de40a8637c9a8397e626d`, branch
`codex/p03-a01-s25-native-book`, worktree
`/private/tmp/lykn-p03-a01-s25-book`. Historical d5 scope observations remain
in [scope-evidence.md](scope-evidence.md); they are not relabelled as e4 runs.

Before product edits, CDC built the actual e4 CLI with
`cargo +1.97.0 build --locked --offline -p lykn-cli` (exit0), using the actual
Cargo under `/Users/oubiwann/.cargo/bin`. The original build log was moved
intact from a root-level scratch name to ignored `target/s25-baseline-build.log`.
The sealed CLI at `target/s25-baseline/lykn` has SHA256
`011761c8b12953b84c126c9a06538fc1bb0a12b065871b97e80a7ff7bdc2b557`.
The retained baseline is not rebuilt over while candidate work proceeds.

Runtime is real Deno2.9.6 at
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`. Source commands use absolute
`DENO_DIR=/private/tmp/lykn-p03-a01-s25-source/target/s25-cache/deno` and
`XDG_CACHE_HOME=/private/tmp/lykn-p03-a01-s25-source/target/s25-cache/xdg`,
with both real npm and remote caches copied from `/private/tmp/lykn-11-deno`.
No mock service, substitute parser, research JS/Python or Git identity change
was used.

## Fresh e4 native baseline

The frozen inputs are [committed fixtures](fixtures/). These CDC executions
preceded product edits and used the sealed real native CLI; runtime executions
used the actual Deno binary. Generated modules and declarations are retained
under source `target/s25-baseline/`.

| Input / mode | Native result | Actual runtime / interpretation |
| --- | --- | --- |
| `direct-partial.lykn`, ordinary compile | exit0; existing unused `Shape` warning at1:7 | exit0, `7`; binding initializer currently lacks the new coverage policy |
| `shape-top-partial.lykn`, ordinary compile | exit1; `non-exhaustive match: missing 'Empty'` at2:1 with existing suggestion | Existing root policy control; no runtime claim |
| `shape-macro-partial.lykn`, ordinary compile | exit1; missing `Empty` at0:0 with existing suggestion | Real expanded legacy root control; no runtime claim |
| `contract-executable-match.lykn`, ordinary compile | exit0 | exit0, `7`; actual retained pre/post matches |
| Same, `compile --strip-assertions` | exit0 | exit0, `7`; static traversal must remain independent of assertion emission |
| `typed-default-complete.lykn`, ordinary compile | exit0 | exit1, `ReferenceError: match is not defined`; emitted raw default call is a pre-existing writer boundary |

The default output contains raw
`match(Filled(7), (Filled(amount))(amount), Empty(0))`, rather than lowered
surface dispatch. It is not evidence that this source spelling is an
executable surface-match region. No default writer repair is authorized.

## Ordered intake and review checkpoints

CDC independently read the complete 196-line
[CC intake](cc-execution.md), checked actual source/Book state and accepted
the mandatory pre-edit readback. The recorded fixture population is23 tracked
inputs, correcting an initial estimate of24 without adding an untracked input.
All eight NC ledger rows stay open.

Early core checkpoint: CC reported3 focused tests passing, with1309 filtered;
this was a direct-proof unit checkpoint, not a visitor/census or policy gate.
A test-helper compile error was corrected and remains a distinct failed attempt.
The next visitor checkpoint selected7 tests:5 passed and2 failed. One assertion
still expected missing-case cascades beside a wrong-owner primary fact; the
other real-expander test lacked the prescribed Deno/cache environment. Neither
is presented as a passing Gate A result or a behavioral fail-before test.

In-progress CDC source review confirmed the collection refactor preserves the
normal collection/check ordering and does not invoke new live diagnostics.
The proof query was tightened to reject zero-field calls, validate complete
owner/case correspondence and use existing Maranget queries over the full
declared family. Actual emitter inspection establishes that omitted payload
patterns impose no read/check; admitted constructor rows require corresponding
wildcard normalization. Review also tracks disjoint occurrence paths, genuine
whole-unit direct-eval effects, raw lexical identity versus physical JS-name
collision handling, and safe own-data observation separately from coverage
credit. These are review requirements under the issued prompt, not accepted
candidate claims.

Subsequent CC checkpoint: the real macro test passed1/1 after adding the
prescribed actual Deno to PATH. An expanded focused set then passed7/8; its
remaining assertion expected a different unproved reason for the special-key
negative, while the implementation declined as `ObservablePattern`. The
assertion correction and final focused rerun remain pending at this checkpoint.

Next actual CC checkpoints:9/9 focused tests passed with the real environment,
including19 uniquely identified native occurrences and the special-property
controls; the existing `analysis::` selection then passed165/165. Subsequent
genuine direct-eval controls in nested functions/conditionals, a raw default,
and a lexically shadowed eval call brought the focused set to10/10. These are
CC-attested checkpoints; the final exact-commit independent Gate A replay and
census review remain pending.

## Independent extraction-effect discriminator

During the dormant-code review, CDC authored and ran this additional scratch
Lykn input against the sealed e4 baseline. It supplements the existing effect
row; it does not alter the original23-input intake population or assign a
representation remedy.

```lisp
(type Shape (Filled :any __proto__) Empty)
(kernel:function breakTag ()
  (set! this:tag "Foreign")
  (return 1))
(bind proto (obj))
(Object:defineProperty proto "__proto__"
  (obj :get breakTag :configurable true))
(match (Filled proto)
  ((Filled value) :when false (console:log value))
  ((Filled _) (console:log "filled"))
  (Empty (console:log "empty")))
```

Retained source:
`/private/tmp/lykn-s25-cdc/target/constructor-prototype-read.lykn`, SHA256
`41c0bf5ab2df9b5dcc4bcf745d401abc944aa9dfdaea214ee11d8c30624b8d0c`.
Actual `lykn check` exits0 (`ok (5 top-level expressions)`); ordinary compile
exits0 with the existing unused Shape warning. Complete generated JS SHA256
is `ba9553c44e62889b42c6e676783b42be670ed300e8c77f3114cc9d3ae7f2b4ca`.
Its constructor returns `{ tag: "Filled", __proto__: __proto__ }`; the first
arm reads `target__gensym0.__proto__` before evaluating its literal false guard.
Real Deno `run --cached-only` exits1 with `match: no matching pattern` at36:11:
the inherited getter mutates the fresh object's tag, so later complete tag
arms miss. The private proof must decline this observation even though the
subject call is fresh and the guard is literal Boolean. CC reports the
corresponding ordinary-own-field read restriction is now in the draft;
independent candidate observation remains pending.

CDC also independently tested a genuine lexical write in a raw parameter
default. This preserves the distinction between default surface redispatch
(unclaimed) and other actual executable default effects (relevant to proof):

```lisp
(type Shape (Filled :number amount) Empty)
(func inspect
  :args ((default :any changed
    (eval "Filled = (amount) => ({ tag: 'Foreign', amount });")))
  :returns :number
  :body (match (Filled 7)
    ((Filled amount) amount)
    (Empty 0)))
(console:log (inspect))
```

Source `/private/tmp/lykn-s25-cdc/target/default-eval-producer-write.lykn`
has SHA256 `cb7455bfd80bf3bac06fd23606a08255cb2f99fa5db234b469bac079b66eb2ac`.
Sealed native check exits0 (`ok (3 top-level expressions)`), compile exits0
with existing unused bindings, and actual Deno run exits1 with unmatched
defensive failure. Emitted JS SHA256
`107c22715a4783d3ef7dfa387067a9589730bd06a4c474cac6b85f6050158e60`
contains a real `function inspect(changed = eval(...))` before the retained
body match. The executed default can replace the mutable module constructor.
The private effect observer must not skip this lexical write merely because
raw default match spelling itself is not a surface coverage position. This is
an existing eval/default proof control; no default writer repair is requested.

CDC then grounded an actual supported lexical assignment, separately from
direct eval. The successful source is:

```lisp
(type Shape (Filled :number amount) Empty)
(kernel:function replaceProducer ()
  (&&= Filled (fn (:number amount)
    (obj :tag "Foreign" :amount amount))))
(replaceProducer)
(bind result (match (Filled 7)
  ((Filled amount) amount)
  (Empty 0)))
(console:log result)
```

At `/private/tmp/lykn-s25-cdc/target/raw-compound-fielded-producer-write.lykn`,
source SHA256 is
`d049142ae2a861e8d1774024618b96c46d138b6bdeccb1a05827543647a39849`.
Sealed native check exits0 (`ok (5 top-level expressions)`), compile exits0
with existing unused Shape warning, and actual Deno run exits1 unmatched
at30:9. Complete emitted JS SHA256
`3d383484eed62d66be799adb16c1e2dfeef62297f3fd40f5b4e5093dbe8897dd`
contains the real `Filled &&= amount => { ... }` assignment inside the raw
function, which is called before the fresh-looking subject. This is an actual
producer replacement, unlike an equality expression.

Failed setup attempts remain separately named under the same scratch target:
`raw-function-producer-write.lykn` used bare `set!`, which correctly failed
compile1 because the form requires a property path; its subsequent attempted
Deno run merely reported the absent module and proves no runtime behavior.
`raw-compound-producer-write.lykn` used invalid `fn :args` syntax and failed
compile1. The successful third input uses the actual source-skill `fn` syntax;
neither earlier failure is counted as evidence of an executable lexical write.

The scope review also distinguishes hoisted callable declarations from a
deferred closure's later local lexical binding:

```lisp
(type Shape (Filled :number amount) Empty)
(func inspect :args () :returns :number :body
  (func deferred :args () :returns :number :body
    (match (Filled 7)
      ((Filled amount) amount)
      (Empty 0)))
  (bind Filled (fn (:number amount) (obj :tag "Foreign" :amount amount)))
  (deferred))
(console:log (inspect))
```

`/private/tmp/lykn-s25-cdc/target/later-local-binding-producer.lykn` has SHA256
`3340198973c2aa8f54b60cd413911975f6dae23a92087bd359f900b8b5d10d2c`.
Actual sealed native check exits0 (`ok (3 top-level expressions)`), compile
exits0 with existing unused Shape warning, and actual Deno run exits1 unmatched
at23:13. Complete JS SHA256
`bcebacd9effd31a7852cd9c98bb964abb183361e33230b71eecb726780f74330`
shows the earlier `deferred` function's call resolves the later same-body
`const Filled`, initialized to a foreign factory before `deferred()` runs.
Predeclaring callable names alone cannot establish module producer identity in
such a closure. This is a concrete discriminator for the existing scope rule;
initializer sequencing, parameter/default environments and unrelated sibling
scopes must still retain their own actual writer behavior.

CDC separately tested the draft unit's alleged destructuring-write source:

```lisp
(type Shape (Filled :number amount) Empty)
(kernel:function replaceProducer ()
  (= (object Filled) (object (:Filled (fn (:number amount)
    (obj :tag "Foreign" :amount amount))))))
(replaceProducer)
(bind result (match (Filled 7) ((Filled amount) amount) (Empty 0)))
(console:log result)
```

At `/private/tmp/lykn-s25-cdc/target/raw-destructure-producer-write.lykn`,
source SHA256 is
`fb6fd29c3abc6fe23ac9f21db9cd3620c22e1f1de0dee1c7887b04a8449b3d0d`.
Native check/compile both exit0, but complete emitted JS SHA256
`eee7c1101ff47a24a0333f166f891f6f300b46b38781ee6eef39c4902e3d6337`
contains `{ Filled } === { "Filled": ... };`. Actual Deno run exits1 with
`SyntaxError: Unexpected token '==='` at12:14. This is **not** an executed
assignment. CDC returned the draft assertion/claim for correction: an observer
must distinguish surface equality from a writer slot that really emits an
assignment. The independently verified compound-assignment witness remains
valid. No destructuring writer repair is in scope; an unverified route cannot
be counted as supported-write evidence.

The real default writer supplies a contrasting supported destructuring route:

```lisp
(type Shape (Filled :number amount) Empty)
(func foreign :args (:number amount) :returns :any
  :body (obj :tag "Foreign" :amount amount))
(func replaceProducer
  :args ((default :any changed
    (= (object Filled) (object (:Filled foreign)))))
  :returns :number :body 0)
(replaceProducer)
(bind result (match (Filled 7) ((Filled amount) amount) (Empty 0)))
(console:log result)
```

Source
`/private/tmp/lykn-s25-cdc/target/default-destructure-existing-producer-write.lykn`
has SHA256 `2042df3ebc3aa878f0df3f718f0024536446bf6e85ece6d6ff613ec87afd0fb3`.
Sealed native check exits0 (`ok (6 top-level expressions)`), compile exits0
with existing unused bindings, and actual Deno run exits1 unmatched at35:9.
Complete JS SHA256
`9aa0122ff6a6df5b2264b54028b1a9fc93874af6e2649c09ac8daf64e44ced08`
contains `function replaceProducer(changed = ({Filled} = { "Filled": foreign }))`.
Here the raw default writer really emits the destructuring assignment. The
effect observer must distinguish that retained role from ordinary surface
equality, rather than treating all `=` spellings as writes or discarding every
raw-default assignment. This adds no default surface-match guarantee.

An earlier retained scratch input `default-destructure-producer-write.lykn`
used an inline surface `fn` inside the raw default. Compile exits0 but its
actual JS calls undefined `fn(...)`; Deno exits1 with `ReferenceError: fn is
not defined`. That attempt proves no completed assignment. The successful
input above references an already declared real function instead.

Finally CDC replayed the draft's proposed nested-default function-positive:

```lisp
(type Shape (Filled :number amount) Empty)
(func inspect
  :args ((default :any deferred
    (fn () (match (Filled 7) ((Filled amount) amount) (Empty 0)))))
  :returns :number :body
  (bind Filled (fn (:number amount) (obj :tag "Foreign" :amount amount)))
  deferred)
(console:log (inspect))
```

Source `/private/tmp/lykn-s25-cdc/target/nested-native-fn-default.lykn` has
SHA256 `3ec4b469681fba97ffccb913e3ddd9e70f5f03ffe0850d2950ba3372da78429f`.
Native check/compile exit0, but actual Deno run exits1 with `SyntaxError:
Expression expected` at10:32. Complete JS SHA256
`6c7efd2960559f4559255e980c3ead63fc5f9f800def4041d57597ec0d9367bc`
contains `function inspect(deferred = fn(, match(...)))`: neither the native
`fn` nor its contained `match` is redispatched by this default writer. CDC
returned the unit's claimed proved occurrence for correction. This precise
source may be retained as a writer-boundary negative, never as successful
retained native surface coverage or a repaired default behavior.

CC reports the returned distinctions are now reflected in12 passing focused
tests: ordinary surface equality is not a write; the verified raw-default
`=`/destructuring route is an effect barrier; raw defaults are scanned for
effects but all contained surface-match sightings are suppressed, including
native `fn` spellings. Later local lexical captures remain unproved, while
unrelated raw escaped spellings remain distinct. This is still an in-progress
unit checkpoint, not independent final-candidate acceptance.

## Concurrent interim dormant CLI parity

While CC consolidated the test-only visitor, CDC built the actual ordinary
candidate CLI in an independent Cargo target:
`env CARGO_TARGET_DIR=/private/tmp/lykn-s25-cdc/target/candidate-build cargo +1.97.0 build --locked --offline -p lykn-cli`.
It exited0 in9.71s. CC held the shared collection file during this build;
its SHA256 is
`5555042e4ff16e20aaea7785b4429e41c0035677a972b8f776ccfb490dbf9a04`.
The new module registration is `#[cfg(test)]`, so this ordinary build contains
no dormant checker. All other production input is the sealed e4 source.
This is an uncommitted interim tree, not an exact-final-commit gate.

Candidate binary `/private/tmp/lykn-s25-cdc/target/candidate-build/debug/lykn`
has SHA256
`83b728c27ba67ee2500daff490416d5d1ba24320a82ac0638ab5494e26673b0a`.
From the committed fixture directory, CDC directly invoked both actual CLIs
with the prescribed real Deno PATH and absolute caches, saving stdout/stderr
separately under `/private/tmp/lykn-s25-cdc/target/dormant-parity/`.

| Configuration | Sealed e4 compile exit | Dormant candidate compile exit |
| --- | --- | --- |
| direct-partial ordinary | 0 | 0 |
| shape-top-partial ordinary | 1 | 1 |
| shape-macro-partial ordinary, real expansion | 1 | 1 |
| typed-default-complete ordinary | 0 | 0 |
| contract-executable-match ordinary | 0 | 0 |
| contract-executable-match stripped | 0 | 0 |

All6 configuration pairs (12 real compile invocations) agree. Actual native
`diff -r` between the baseline and candidate output directories exits0: exact
stdout/stderr (including2:1 and0:0 missing Empty diagnostics/suggestions),
four complete emitted JS modules and their declarations are identical. CDC
also opened/read all four complete candidate modules: direct match retains its
defensive throw, normal contracts contain actual lowered matches, stripped
contracts disappear, and the raw default remains an undefined match call.

Actual candidate Deno runtime replays exit0 with `7` for direct-partial,
ordinary contract and stripped contract (3/3). The raw-default control exits1
with `ReferenceError: match is not defined` at10:17, preserving its existing
writer failure. Runtime logs sit beside the parity directories. This is a
finite independent compatibility checkpoint; it does not replace the full
frozen/control suite, parsed census, final commit pin or Gate A acceptance.

## Concurrent interim native seam replay

CDC copied the actual native test binary to
`/private/tmp/lykn-s25-cdc/target/native-observer-interim` before replay, so
CC's concurrent rebuild cannot silently change its identity. SHA256 is
`76d3e4b729db49c3f7e9ffb8ae8462a41cb446cffaaa3acdf95ab03a28b5b603`.
The literal request-data fixture (no helper/alternate policy implementation)
is `target/native-observer-interim-request.json` under the CDC scratch home,
SHA256 `526be1b910279734de004207288bfff25320e1be65e8ca7f3f97644d10e35b8a`.
It contains6 explicit units. The exact actual selector is
`analysis::match_subject::tests::s25_native_observation_request_report --exact`
with `LYKN_S25_NATIVE_REQUEST` pointing to that fixture and the prescribed
actual Deno/cache environment. It passed1/1,1322 filtered.

The real native report contains5 completed units and1 reader-stage failure,
with5 observed matches total:

| Unit | Actual prospective native fact |
| --- | --- |
| direct-partial | Proven Shape/Filled, missing Empty, root1/path[2] |
| raw-default-boundary | No retained surface-match observations |
| later-local-binding | Unproved ShadowedProducer |
| literal-true-guard-stays-partial | Proven Shape/Filled, missing Filled |
| inner-match-in-opaque-guard | Enclosing proof declined EffectfulGuard; distinct inner match proven Shape/Filled, missing Empty |
| reader-negative `( ` | Read-stage failure, unterminated list at1:1 |

All5 completed units separately report legacy native analysis accepted. That
field is not actual file-aware CLI acceptance; the independent real CLI
baseline observations above cover the direct/default/later-local programs.
The result/report is retained as `target/native-observer-interim-report.json`.
This run precedes final per-unit strictness/effective-import reconciliation
and the clean source commit. It is an interim independent discrimination
check, not the full parsed census or Gate A verdict.

CDC also independently replayed the actual doctest extraction test binary,
copied to `target/doctest-observer-interim` in the CDC scratch home, SHA256
`30f647854ca739eee12330c54bcb0038f87598b67fe90e1190d0b063d47af05a`.
Its literal request reproduces CC's two-section5-block input, with an
independent report destination; request SHA256
`88fb9460a08ae573d00baab25a3a349871fefe64a0f63678faaf4e615b5ef019`.
Actual selector `doctest::tests::s25_extraction_request_report --exact`
passes1/1,266 filtered. CDC opened/read all reported blocks: first continue
has `(bind a 1)`, second accumulates `(bind a 1)\n(bind b 2)` in section1,
the next heading resets to `(bind c 3)` in section2, and skip/fragment preserve
their positions with null compiler inputs. The report is retained as
`target/doctest-observer-interim-report.json`. This reproduces actual shared
extraction/grouping; it is not the selected-source/Book population census.

## Independent successful run3 census query

CC completed real census run3, exit0. CDC wrote a small Lykn-only metadata
query under `/private/tmp/lykn-s25-cdc/target/census-query.lykn`, compiled it
using sealed e4 and ran the actual generated module with Deno cached-only and
read permission scoped to the retained census file. This is independent
reconciliation of actual native/CLI facts, not another pattern/proof engine.
The exact tested source is preserved as
[cdc-census-query.lykn](tooling/cdc-census-query.lykn).
The script asserts unique IDs, identical native/CLI unit populations and
exclusive site partitions. Its source SHA256 is
`5dee2de22e6465f255a1f0e00e62c3115e6c96542da3d30e4f2afa243e436044`;
the input `target/s25-census-run3/s25-census.json` in the source worktree has
SHA256 `da098f147557dc4e345e839f46ca7721abf6ddd50fcd4e1a593e9a756ff934f0`.
Query compile exits0 with an existing unused-binding warning; real execution
exits0. Complete enriched output is retained as
`target/census-query-run3-with-sites.json` in the CDC scratch home, SHA256
`fa1a30cbf7a846ef02bf6d3479f85e63b0569bec7537a6fe0cca869c0253e830`.

| Actual population/fact | Source files | Extracted document compiler units |
| --- | ---: | ---: |
| Units | 265 | 928 |
| Native read/expand/classify failures | 4 | 4 |
| Observed native matches | 77 | 61 |
| Proven complete | 7 | 0 |
| Proven missing / invalid owner | 0 / 0 | 0 / 0 |
| Unproved | 70 | 61 |
| CLI-accepted native-stage failures | 0 | 0 |
| CLI-accepted legacy-analysis rejection | 0 | 0 |
| Projected newly invalid native sites | 0 | 0 |

The document selection is31 source documents plus376 tracked Book `src/`
documents,407 total, with928 actual non-skipped compiler units. Skip/fragment
and precise CLI acceptance counts remain in CC's full manifest/partitions.
The query independently cross-links accepted actual CLI results before
projecting a new rejection; existing native-invalid inputs are not caller
migrations. This does not scan embedded Rust/JS string literals or promise
public compiler parity.

All7 proved rows are in3 files: `test/fixtures/semantic-roles/adt-pattern-correctness.lykn`
(3), `adt-pattern-macro-hygiene.lykn` in the same directory (3), and
`test/surface/type_test.lykn` (1, real expanded zero span). CDC read all three
files completely (134/29/105 lines) and independently ran sealed real native
check on each: exit0 reporting57/13/20 top-level expressions. The first
two contain own-field bindings plus fallback; the expanded type test covers
Some and None. Their `Option` is an explicit same-unit local type declaration,
not builtin/library Option activation. Arbitrary nested/getter cases remain
outside the7 narrow proofs. No other project caller migration is projected.

Run4 subsequently completed route passes but failed an added configuration SHA
inventory because the draft split one path into two arguments; CC retains that
failed attempt and is correcting run5. This does not relabel run3 as the final
candidate census. Final source/helper identities and any later full-run change
must be reconciled before the gate.

## Independent production doctest generation comparison

CDC rebuilt the ordinary candidate CLI containing the shared production
extraction helper in its isolated Cargo target (exit0,1.29s), binary SHA256
`bcf0888afdd1193b8b6e1b15f84b1134c9f9069300fcd0a2140143a42d4090f0`.
At that build, `doctest.rs` SHA256 was
`f691d1ae240666f8d8eee0bed4c9677608f7cfea345ce6cd80081496072f986d`.
Both sealed and candidate actual `lykn test --docs` wrappers ran the literal
two-section5-block Markdown fixture:3/3 public compile-string tests passed
for each, with2 skip/fragment blocks. Actual generated-test directories have
native `diff -r` exit0; complete generated source was opened/read, SHA256
`9cdbdc81cca5b26b691751cc2b4ce9049eddce695ddbd362de7f72aff1ec1091`.
It compiles the first continued block, the accumulated pair, and the reset
third block through the actual public `lykn` import. It asserts string results;
this does not establish native output execution or new exhaustiveness policy.

Baseline/candidate generated files and stdout/stderr remain under the CDC
scratch `target/docgen-*` paths. The first attempted wrapper command used an
unsupported `--config` flag and exited2; that receipt remains separately named.
The corrected ordinary wrapper commands add no flags or permission bypass.

## Retained class fields versus a writer defect

The canonical root class field attempt exposed a pre-existing lowering defect:

```lisp
(type Shape (Filled :number amount) Empty)
(class Worker ()
  (field value (match (Filled 16) ((Filled amount) amount) (Empty 0))))
(bind worker (new Worker))
(console:log worker:value)
```

CC preserved it at source `target/s25-observer-input/class-field-match-boundary.lykn`,
source SHA256 `9bbffb3e80907ff2dce94a06b280077cd945307651fc567e7752633d9eb3bb58`,
JS SHA256 `621c55144a32760ab12de9f8cbfee74f1c839aac4241423ea05b1315790ffa47`.
CC's sealed check/compile exit0; CDC separately repeated actual sealed check0
and actual Deno run1, SyntaxError at13:11. CDC opened/read complete JS: it has
the native match target/matched temporaries, tag branches and defensive failure,
but places that statement block after `value = {`, which is invalid as a field
value. This is retained native match redispatch with an emission-context bug,
not the raw-default literal `match(...)` boundary.

CDC independently proved the same field works in both value contexts below:

```lisp
(type Shape (Filled :number amount) Empty)
(bind Worker (class-expr ()
  (field value (match (Filled 16) ((Filled amount) amount) (Empty 0)))))
(bind worker (new Worker))
(console:log worker:value)
```

The named form substitutes `(class NamedWorker () ...)` for `class-expr`.
Both actual sealed CLI check/compile exit0 and actual Deno runs print16,
exit0. CDC read both complete emitted modules: each field value is a valid
native match IIFE. Sources are `class-expression-field-match.lykn` and
`named-class-value-field-match.lykn` under the CDC scratch target, SHA256
`9c12406b8f3c0181fe6006db7aafa8ae928fc805cd2f4c637c3d9b6e92dfd551`
and `74db135c6059edb475e3163cd80b7f345109bb556e9e03fe1203062b53774043`;
JS SHA256 `97f15e6f9235afb96eb703e9cb4beaf6ebc418c071db0fcaec3eaf41c3fb2715`
and `2d64dad2cbe1eea54ee1fd6db0959c77651ff4d2528b46e402406030ab28033b`.

Root independently read the exact failure and `emit_class_member_form`, and
accepted the CDC disposition: retain native static field coverage for both
Class and ClassExpr; do not reproduce a writer-context blacklist in the new
checker. The provisional field skip was returned and removed. Record the
root-statement writer failure separately, verify functioning field behavior
with the value-context controls, and make no added root-field runtime claim.
No emitter repair or additional language policy is authorized.

## Independent canonical positive/partial pair

CDC opened/read the complete17-site canonical source and its complete normal
generated JS, independently ran sealed CLI check/compile (exit0), and executed
normal plus assertion-stripped outputs with real Deno: both print85, exit0.
Normal JS is byte-identical to CC's inspected output. Source SHA256 is
`58dea16d3e69177aac7678c68266a7d4702a116877c917e06c23ab893da8e3fa`;
normal JS `9191ece66e650099257d3ccfff92b7b791d501b7179ab368ee39ab8b66e020aa`,
stripped JS `5990ede44971a239be876af04998b2243e5215669bb42254c119113e5e3ed311`.
The exact data is preserved as
[canonical-regions-complete.lykn](fixtures/canonical-regions-complete.lykn).
This includes binding/let/call/if/logical/nested body, function pre/post/body,
lambda, while/for-of, working value-context class field and method. The false
while body is not dynamically entered; its complete lowered code was reviewed.
Direct root statement matching remains covered by the separate frozen controls.

Without product edits, CDC authored the corresponding fixed source data with
the Empty arm omitted from each of those17 occurrences, preserved as
[canonical-regions-partial.lykn](fixtures/canonical-regions-partial.lykn).
Source SHA256 is
`f5b2d4faef11d6634b77b11ac5c0e7b9f1087bcf440e28d4b953268da9e0d4d4`.
Actual sealed native check/ordinary compile/stripped compile all exit0; both
actual Deno outputs print85, exit0. This is the intended native baseline gap
across the real retained positions, not a fake failing implementation.

The actual current native observation seam passed1/1 on that exact source,
1325 filtered. Report SHA256
`e3e86e69e8ed29476ced9855cc416e2b690bef45b2c3ed0ff39196b16f420e39`
is retained under CDC scratch `target/region-suite-partial-report.json`.
The real Lykn [request-data helper](tooling/cdc-observe-file-request.lykn)
loads the source and writes its literal native request; the real Lykn
[metadata assertion](tooling/cdc-assert-region-report.lykn) independently
asserts one completed unit,17 unique root/path identities, and every actual
fact is proven Shape/Filled with missing exactly Empty and no wrong-owner fact.
Both helpers were compiled by sealed e4 and actually executed with scoped
read/write permissions; assertion execution exits0. They do not reconstruct
patterns or implement compiler coverage. Additional2 data fixtures are frozen
after the initial23-input intake, before Gate B conclusions; no historical
fixture population is rewritten.

## Final Gate A check chronology (still pending commit)

CC's final proposed source check readback was17 observer tests,173 inclusive
analysis tests,59 doctest tests, fmt0 and Clippy0. The last real analysis
rerun then exited101 with171 passes and2 macro-expansion PermissionDenied
failures. CC preserves that attempt and is retrying the same real command
with justified sandbox escalation; those failed tests are not skipped and
this record does not claim the latest gate is green yet.

CDC accepted exactly5 local `too_many_arguments` style exceptions on private
recursive workers, disclosed by CC, while path/scope/output channels stay
explicit and stable context consolidation is partial. This is not a
correctness/safety suppression. The rationale must not claim immutable context
threading is impossible under Rust borrowing; no further blanket suppressions
or weakened checks are authorized. Source commit and exact independent
acceptance remain pending below.

## Active census API clarification

Root independently read the actual CLI and corrected CDC's issued prompt:
`--source-context-path` accepts a **directory**, not the original Markdown
file. CDC then read `cmd_compile` at e4, lines681–744, and `prepare_source`
at lines112–142. The command appends `__compileBoth__.lykn`; pass0 consumes
its parent. Therefore document compilation passes `dirname(original)` while
the observer `source_path` remains the original file. The issued prompt is
preserved, and the current plan/execution recipe records the correction before
any document CLI census partition is accepted.

The same source read confirms effective project imports are CWD-based. Both
census CLI and observer deliberately use source-root CWD; source project imports
can therefore be shared with Book units to mirror that actual route. The
document context directory only changes the relative import base. CDC's earlier
generic concern about sharing imports was too broad for that declared route.
The helper must still read the real effective configuration without silently
turning parse/read errors into empty imports, and match strictness to actual
CLI classification (`.lykn`/in-memory strict, `.lyk` lax). Actual file-aware
CLI rejection remains distinct from observer analysis facts.

## Pending independent gates

The earlier Gate A pending items are satisfied by the exact committed decision.
At ad8281de, CDC independently passed17 focused observer tests (1309 filtered),
173 inclusive analysis tests (1153 filtered),59 CLI doctest tests (208 filtered).
Other integration tests were filtered and are not counted as executed. Ordinary
CLI build passed2.77s, SHA256
`b3e84d116e55e33d34806d258b9156d90a2052fb74ad1e482c65661b3afc73dd`.
All four complete/partial canonical normal/strip JS modules byte-match sealed
e4 and run85. Actual final candidate legacy root and macro controls retain
missing Empty errors/suggestions at2:1 and0:0.

CDC replayed all265 native source requests,928 native documentation requests
and407 actual extraction requests at the clean committed source. All three
real seam invocations passed (11.19s/0.41s/0.07s); extraction bytes match the
frozen report. Complete source facts match; native docs differ only in two
zero-site rows now correctly rejected by strict classification. Both were
already actual CLI rejects. Final doc native-stage failures are6, not the
historical4, while61 unproved sites and0 projected new invalid sites remain.
Accepted diagnostic multisets agree; only16 source/99 doc arrays permute their
existing warning order; rejected error text is unchanged. The
[comparison](tooling/cdc-compare-native-reports.lykn),
[request redirection](tooling/cdc-redirect-request.lykn),
[replayed-input assembly](tooling/cdc-replayed-census-input.lykn) and
[CLI count query](tooling/cdc-cli-partitions.lykn) are actual executed Lykn,
not replacement compiler behavior. Final request/reports and reconciliation
live under `/private/tmp/lykn-s25-cdc/target/gate-a-final/`.

Actual frozen CLI counts are259 accepted/6 rejected source files; documents
895 ordinary+continue success/17 reject and2 compile-fail-annotated success/
14 reject. Native annotation outcomes are observations, not public parity.
The exact final counts and hashes are in the independent Gate A decision.
No optional full CLI census was repeated. Original run3 helper/binary loss is
explicit; final committed whole-population fact replay supplies the missing
candidate identity. The corrected final orchestration helper was not falsely
labelled as executed.

Book is still unchanged at6461a26. Live native enforcement, all eight NC rows,
canonical `make check`, real consumer routes, paired Book/render/IAB and local
slice closure remain Gate B work. Human/edition/promotion gates remain separate.

## Gate B intake and first live native checkpoint

CDC accepted Luna6 High CC's complete iteration01 intake/readback before
returning exact source and six-file Book ownership. The issued prompt is
`cc-prompt-iteration01.md` at planning9ab4f8cc. The readback keeps final
post-effect subject proof distinct from provisional occurrence facts, suppresses
legacy root checking only for a final proved direct root, and preserves all
other checks/scope tracking. No new Operator permission gate was introduced.

First uncommitted live CLI SHA256 is
`990276c1a76f8ff078cf5cf94c4475c6012acf5556d3089cc267fc616aa1369a`.
CC preserved an initial wrong fixture-path failure and the first nested-dispatch
wiring gap before the corrected result. CDC independently invoked this actual
CLI on its fixed partial17-position fixture: ordinary check exits1 with17
occurrence-specific missing Empty diagnostics and existing suggestions;
stripped compile exits1. Before-policy exact ad828 CLI accepted this same
fixture. CDC's complete module ordinary and stripped compiles both exit0;
each full generated JS compares byte-identically with the frozen Gate A/e4
output, and real Deno execution prints85/exit0 in both modes. Captures are
`/private/tmp/lykn-s25-cdc/target/gate-b-first-*`. This is an interim checkpoint,
not exact-final-source acceptance or the canonical make gate.

Root independently sealed that same first CLI and ran12 real calls. Ordinary
check, ordinary compile and stripped compile each reject literal-true-guard
partial at3:3 missing `(Filled _)`, and independently proved inner match in an
opaque outer guard at3:19 missing Empty. Those three routes each accept the
producer-eval-assigned and raw typed-default controls; ordinary emitted whole
JS compares identically with e4. Actual Deno failures remain the pre-existing
mutated-producer unmatched error and raw-default `ReferenceError: match is not
defined`, both exit1. Root's sealed CLI/captures remain under
`/private/tmp/lykn-s25-root-scope/target/`. Its warm package fixture stays
untouched e4 baseline until the final candidate test. This is attributed root
evidence, separately pinned from CDC's replay.

After the ordered-consume cleanup, CDC sealed the rebuilt interim CLI at
`/private/tmp/lykn-s25-cdc/target/gate-b-ordered-lykn`, SHA256
`30064d962eaf501c9149f3b7eea5cb2a01623d9b1790d1e78975d4a2697f65b0`.
Three independently authored Gate A hazards retain check0: actual raw-default
destructuring producer write, later local producer binding, and inherited
prototype read. The raw-default write and prototype programs each compile0
with the same original warnings; whole JS compares byte-identically with
fresh sealed-e4 compiles. Actual Deno execution still throws the defensive
unmatched error/exit1 for each, as recorded before policy activation. Files
are `gate-b-{baseline,current}-{default-write,prototype}.js` under CDC's
ignored target home. This checks that provisional diagnostics were actually
discarded when producer/effect evidence invalidated subject certification;
it does not claim these programs gained a safety guarantee.

## Exact Gate B source freeze and consumer replay

Source is clean at `b58e10eba4cf4a5b70843ad383d02fbe0fa417f7`, parent
ad8281de. CDC inspected its raw commit message, exact four authorized changed
paths and contiguous trailers. The initial unpublished commit
`a8edb68664ab3dd3cf1a720af701a3982c25ed2f` was amended only to correct the
trailer block; the old/new tree diff is empty. No integration/push occurred.
The final ordinary debug CLI SHA256 is
`9d0ec7e8ee63ef8b2d21dfeabb62342edd5a07bc9c8c4e19970094774c7a5b12`;
canonical `bin/lykn` and `target/release/lykn` both have SHA256
`ea052ca97e72776364da188c402dbe112e68e2937d4256fc2ef1eb5d49653afe`.
CDC sealed both profiles under its target home as `gate-b-b58e10-{debug,release}-lykn`
before its independent canonical make could replace generated binaries.

CC's unchanged make check passed on this exact source tree, after two preserved
sandbox attempts each stopped at the existing real plugin loopback test
(266/267 CLI tests, Deno.listen PermissionDenied). The accepted escalated full
run retains all actual tools/flags and passed the real test, not a replacement
or skip. Its principal populations include1329 lykn-lang unit tests,267 CLI
binary unit tests,114 CLI library unit tests, all listed integration/doctest
groups,1732 public/Lykn tests (80 steps), and485 documentation tests with15
documented skips. Full logs are source `target/s25-gate-b-final/make-check-escalated.*`.
This paragraph records CC's run; CDC's separate exact-commit make is in progress.

Root independently replayed actual consumers against its immutable exact-final
debug9d0ec7 copy. Both genuinely warmed package workspaces were unchanged since
the e4 baseline. Complete build/dist each exit0. Partial build/dist each exit1
at `unit/mod.lykn`3:3 missing Empty. The prior warm JS existed before build,
SHA256 `0fe24506ca5c5bc738e20cdb5d14faa9d1985e9be2e2b8b771e2612b0314f62a`,
and is byte-identical afterward; partial source SHA256
`c679d304999993ba2a7a41e1df1fb06b897068167006d3ef379abad8219d6166`
is unchanged. Failed partial dist has zero files. Using the immutable canonical
release ea052 copy, root's real run complete exits0/prints7 and partial exits1
at3:3 before JS execution. Final release check controls reject literal-true
partial at3:3 missing `(Filled _)`, reject inner opaque-guard match at3:19
missing Empty, and accept eval/raw-default controls. Root's exact-final files
remain under `/private/tmp/lykn-s25-root-scope/target/`, separately from interim
receipts. This is attributed independent root evidence; CC's own small isolated
route leg is still pending at source handoff.

CDC's separate unchanged `make check` at clean b58e10eb completed exit0 with
the exact prescribed Rust1.97.0/Deno2.9.6 PATH and absolute Deno/XDG caches,
under justified escalation for the real subprocess/loopback tests. Its raw
logs are `/private/tmp/lykn-s25-cdc/target/gate-b-b58-make-check.{stdout,stderr}`.
All principal populations match above:1329 lang units,267 CLI binary units,
114 CLI library units, all listed integration and Rust doctest groups,
1732 public/Lykn tests with80 steps, and485 docs/15 skipped across22 generated
doc test files. The recipe compiled104 Lykn test files. An existing optional
Mycelium test prints that its external expected path is unavailable; no new
skip or test weakening was introduced. Source remains clean; debug/release/bin
hashes are unchanged after this independent run. No corpus migration was needed.

CDC then repeated the canonical17-position pair through the sealed final
release ea052 copy. Partial ordinary check, ordinary file compile and stripped
file compile each exit1 with17 missing Empty occurrence results. Check/strip
diagnostic captures compare byte-identically with the earlier interim result;
neither negative compile creates JS or d.ts outputs. Complete ordinary and
stripped compiles each exit0, their full JS compares byte-identically with the
frozen Gate A/e4 modules, and actual Deno prints85/exit0 for each. Original
unused Shape/worker warnings remain; their HashMap ordering can vary. Captures
are `gate-b-b58-{partial-*,complete*}` under CDC's ignored target home.

### Final legacy and warning compatibility

CDC executed a Lykn-only orchestrator against the actual frozen audit/S24
source files, sealed e4 CLI011761c8 and final release ea052. Six controls in
checked/stripped modes produced24 native compiles and10 actual Deno executions.
All compile categories, full emitted JS bytes and diagnostic-line multisets
match. Guard fallback logs `fallback` without the old false warning; duplicate
retains4:3 warning and logs `first`; guard-only rejects2:1 missing `(Filled _)`;
structural-wildcard logs `other` without the false warning; structural-only
still compiles then throws unmatched/exit1; wildcard-before-structural retains
3:3 warning and logs `first`. Original suggestions and unused warnings remain.
The first orchestrator compile had a closing-parenthesis error; it was corrected
before execution. Its existing loop-reference unused warnings remain disclosed.
Actual source, report and raw captures are CDC target
`replay-legacy-controls.lykn` and `legacy-final/`; the executed source is
preserved in `artifacts/tooling/` at close. The helper invokes real tools only;
it does not model compiler or runtime behavior.

## Paired Book independent verification

Book is clean at local `2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5`, parent
6461a26. CDC inspected exact six-path scope and adjacent trailers. Source
b58e10eb and immutable canonical release ea052 are the paired compiler.
CDC read the six changed chapters and matched the two full positive lisp
fences to actual native inputs. Both modules compile and execute normally and
stripped (4/4), using the actual built consl package via source project.json:
Chapter10.3 logs `filled 7`; Chapter10.6 logs7,17,17 on separate lines. Original
unused Shape3:7 warnings remain. Three complete native-negative inputs
(function return, binding initializer, all-guarded rows) reject in check and
both compile modes (9/9). First two name missing Empty at3:9/2:14; guarded-only
names both `(Filled _)` and Empty at3:3. The Escape Hatch is explicitly a
handler fragment, not a claimed complete runnable module.

CDC's real focused six-file `lykn test --docs ... --fence lisp` passed2/2,
zero skipped. CDC inspected both generated tests: each only asserts the public
compiler returns a string. This does not prove native diagnostics/runtime;
the separate actual native calls above do. Four chapters have no lisp fences.
The positive input SHA256 values are b9583eee… and a2b93b23…; negative values
are d813b588…,eafd0cc4…,815faeda…, retained in Book target/s25-book-examples.
CDC output modules/captures are target/book-s25-* in its own scratch home.

CC's actual Book make test-build passed fmt, locked Clippy and15 protocol tests;
CDC inspected those logs. Configured HTML/EPUB rendering passed after the
existing Creative Commons badge fetch required network escalation. The initial
sandbox fetch and serve-bind denials remain recorded. Existing mermaid version
warning (preprocessor0.5.0, mdBook0.5.4) is nonfatal and disclosed.

Root's AI in-app reader visited all six actual pages at127.0.0.1:5099, observed
the documented examples/diagnostics, phase/metadata distinction, bounded
usefulness and JS/browser policy, and followed Next/sidebar navigation. A stale
AX index after watcher reload was recovered from fresh state. The preserved
SUMMARY navigation title differs from the new10.3 page heading; root found no
blocking usability concern. This was before the final small link/prose deltas,
not a claim that an Operator read the final commit. CDC statically verified
those final HTML and EPUB deltas without reopening CUA, as root instructed.

That artifact check caught a genuine EPUB-only link failure: HTML rewrote a
new relative `.md` link, but EPUB kept `href="3-match.md"` while its archive
entry was3-match.html (intermediate EPUB91866972…). The same new Chapter33
relative reference was corrected together to named prose, following the
existing Book convention. Final EPUB6 and33.5 contain named section/chapter
references; final EPUB3 and HTML3 retain the exact external pinned e4 consl
README URL. No code input changed. Final unzip-tq passes; EPUB SHA256 is
`b4814745329db621b696e80ccc2290e47512534186b066ee4bbeb6f5f3bcf270`.
The task-owned real mdBook preview was stopped after root finished reading.

CDC's final domain reassessment loaded the full767-line installed JS/Deno
entrypoint plus documentation ID10/18/19/22 and type-discipline ID24/25/30.
This occurred during final review, not before the initial Book draft. It
supports the ESM/Deno route, runtime-discriminant versus proof distinction,
checked-return staging and honest test contract; no JS product edit or new
tooling dependency was authorized. Future human/edition and promotion gates
remain held.

CC subsequently completed its own isolated Book-target package leg: sealed e4
build/dist accepted both workspaces, actual old outputs were7; final complete
build/dist/runtime remains7, partial build/dist rejects missing Empty, cached
partial JS remains unchanged and failed dist is empty. This is separate from
root's fixture. A stale current-status header and historical pending sentence
then led CC to duplicate that already-completed leg in a fresh source-target
directory; the same decisions passed, with warm JS0fe24506… retained. This
later duplicate is not the first completion or additional acceptance coverage.
CDC corrected its current header and preserves both actual sequences. No
product file changed in that receipt reconciliation.

## Final row and bubble-up disposition

CDC read the complete CC Gate B result and appended execution record before
committing the close. Two factual receipt corrections are explicit:17/173/59
are retained Gate A counts, whereas actual Gate B focused selectors are20/20
match-subject and6/6 native integration, with final analysis in canonical make;
the six-control24-compile/10-runtime matrix is CDC's run, distinct from root's
checks. No additional product repair or test was needed for these corrections.

Opening8 rows equal closing8 rows, each done/reproduced. The per-row verifier,
exact source/Book paths,40-file supporting inventory and exclusions are checked
against the [closing report](../closing-report.md) and actual diff. The executed
legacy Lykn helper matches its preserved tooling source. Scope-as-specified
equals scope-as-delivered for these bounded criteria; later proof/public/open/
library/ABI/human obligations are not silently counted as complete. Arc01,
Project03 and Project11 status/roadmap rollups retain CI-04/05 and parent
composition as open. The independent record stays at its existing artifacts
path, with no duplicate review file.

Only the15 exact authorized planning paths enter the close commit. Concurrent
Project09 contributor commits/edits and canonical release i18n work are preserved.
Source and Book remain clean at their stated local commits; no integration,
push, hosted CI or next opening took place. The planning self-hash is returned
in the handoff after commit. There is no planning Make citation target; source's
real canonical citation gate passed in make, while new planning links and exact
path scope are inspected rather than labelled as a fictional automated pass.
