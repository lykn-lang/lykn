# Arc10 S01 independent CDC review

2026-12-19. Reviewer: assigned CDC context `/root/evidence_cdc` (Operator-selected
OpenAI Sol 6.1 High role); implementation/investigation belongs to separate
Luna CC contexts. This record assesses S01's evidence-only assignment, not a
compiler implementation or the later arc. The arbiter alone owns canonical
planning integration. Final verdict: **S01 evidence-only work accepted; all four
opening rows reproduced**. Four rows remain accounted for below. The serious native
statement-let defect is recorded as D-2612-QLTM with an explicit stop before
S02 pending Operator discussion. Its repair is not a condition of closing this
evidence-only S01; S02 production remains held by that disposition.

## Source and authority

- Governing open set: `arc10-adt-subject-evidence/arc-plan.md`, arc ledger,
  `slice01-evidence-model-and-census/{slice-plan,cc-prompt,ledger}.md`, committed
  by the arbiter at planning `072aa923`.
- Independent source copy: `/private/tmp/lykn-p03-a10.ibqxv6jL/sol/release`,
  `746202caef35ea18e27a3a20d7bff6b9fd4a3076`, initially and after replay clean.
  Copied from the prior real release snapshot, with separate writable Deno
  cache. This source was rebuilt with the release CLI before Public replay.
- Book reviewed through `git -C /Users/oubiwann/lab/lykn/book show
  33abd069:<path>`; local Book main was not used as truth.
- Native executable: `/private/tmp/lykn-adt-parallel.bwAVnkxA/tools/lykn-release`;
  runtime: sibling `deno`, Deno 2.9.6. No Python, Node, fake services, substitute
  language parser, generated-JS repair, Git identity edits or external action.
- Read the full S01/arc open set, Project11 exhaustiveness contract, PA S01
  close and selected-case control, S25 close, S26 census method, language
  AGENTS and Lykn skill; inspected relevant source paths and exact Book
  §§10.5–10.8, binding/scope/shadowing lessons. Verification, closure, testing,
  Autonomous and retrospective guidance govern this review. Scope of source
  inspection is identified below; this is not an entire repository audit.

## Independent witness replay

`replay.lykn` is independently authored Lykn orchestration over the real native
CLI and built Public compiler. Its baseline creates 42 compact fixtures, preserves every
command, exit, stdout and stderr under `target/`, and executes accepted native
outputs in checked and stripped modes. Public calls are `lykn(source)` with
default strictness and execute emitted ESM with real Deno.

The 20-case core is the Cartesian product of selected fielded case Alpha/Beta,
direct/bind/alias/group/let flow, and complete/missing coverage. Additional
controls distinguish the opposite omitted case, old direct-root behavior,
guarded coverage, direct/aliased `:any`, named annotations, copies, foreign
tags, shadowing, namespace aliases, equal case names in different families,
payload/tag writes, outer-name initialization, a foreign inner parameter,
same-owner join, guarded aliases and legacy products.

| Observation | Native check and both compile modes | Runtime / Public |
| --- | --- | --- |
| Complete direct/bind/alias/group/let, either selected case | Accept | All print 17, both native modes and strict Public |
| Missing Beta, fresh Alpha or Beta subject | Reject missing `(Beta _)` | Public accepts; Alpha prints 17, Beta throws unmatched |
| Missing Alpha, fresh Beta subject | Reject missing `(Alpha _)` | Public accepts and prints 17 |
| Missing Beta, bind/alias/group/let | Accept | Alpha prints 17; Beta throws `Error: match: no matching pattern` in both native modes and strict Public |
| Incomplete direct root over value alias | Reject under retained older root policy | Public accepts and selects Alpha; this statement emits no console output |
| Literal-true guard as only Alpha coverage | Reject Alpha missing | Public accepts and prints 17 |
| Guard plus unguarded Alpha and Beta | Accept | Print 17 |
| Direct ordinary `:any` formal without catchall | Reject explicit-any fallback diagnostic | Public accepts; selected Alpha prints 17 |
| Alias of that formal / named `:Choice` annotation | Accept | Print 17; neither is current closed-membership proof |
| `assoc` copy or foreign matching tag | Accept nested incomplete match | Qualified runtime match rejects copy with unmatched error |
| Fresh `family:Node`, family = Left; only Right arms | Reject wrong owner at actual Right clause | Public accepts then throws unmatched |
| Same source through original + alias | Accept | Both native modes and Public throw unmatched |
| Qualified payload written through alias | Accept | Both native modes print string `new`; tag remains nonwritable/nonconfigurable, payload writable/configurable |
| Qualified tag written through alias | Accept compilation | Both native modes and Public throw TypeError at write, before match |
| Legacy tag written to foreign `Other` through alias, complete Alpha/Beta match | Accept compilation | Tag descriptor is writable/configurable; both native modes and Public throw unmatched at the complete match |

All 42 explicit native acceptance oracles matched (check and both emission
modes). Diagnostics were inspected in retained receipts: fresh missing Beta is
at 2:14; wrong-owner source is at 4:38. Runtime failures were inspected for
their phase and message, not treated as compiler rejection. This driver itself
attracted unused-binding warnings for values referenced inside nested functions;
its compilation succeeded. No declaration-output claim is made.

The stronger `assert-results.lykn` semantic oracle initially found an incorrect
reviewer expectation (the root statement has no log, corrected) and two genuine
native mismatches: `shadow-value` throws `ReferenceError: n is not defined` in
both modes, where the source requires unmatched failure. These two assertions
remain failing and are not relabelled as successful semantic controls. They
triggered the focused nine-case isolation below.

Reproduction from the copied release, with the two real tool paths above:

```sh
lykn-release build
lykn-release compile ../replay.lykn -o ../target/replay.js
deno run --cached-only --config project.json \
  --allow-read=/private/tmp/lykn-p03-a10.ibqxv6jL/sol \
  --allow-write=/private/tmp/lykn-p03-a10.ibqxv6jL/sol/fixtures,/private/tmp/lykn-p03-a10.ibqxv6jL/sol/target \
  --allow-run=/private/tmp/lykn-adt-parallel.bwAVnkxA/tools/lykn-release,/private/tmp/lykn-adt-parallel.bwAVnkxA/tools/deno \
  ../target/replay.js /private/tmp/lykn-p03-a10.ibqxv6jL/sol \
  /private/tmp/lykn-adt-parallel.bwAVnkxA/tools/lykn-release \
  /private/tmp/lykn-adt-parallel.bwAVnkxA/tools/deno
```

Set `DENO_DIR` to the independent `sol/cache/deno`, and put the existing tools
directory on PATH for CLI dependencies. The replay driver carries all fixture
text; copying its generated JS is unnecessary.

## Transfer design review and S02 conditions

Source inspected at the release pin:
`crates/lykn-lang/src/analysis/{match_subject,lexical_owners,local_types,mod}.rs`,
the binding-position walker and generated constructor/property descriptors.

1. `SubjectProof` currently carries owner and producer case; `ProducerScope`
   carries shadowed spellings, direct-any formal names and shared opaque-eval
   / producer-write invalidation. It does **not** already carry local value
   provenance. Its current traversal of bind/group/let evaluates initializers
   before introducing each binding and clones environments for lexical scopes.
2. `LexicalOwners::associate_qualified_pattern_producer` resolves the actual
   target namespace and case independently, then associates that result to
   pattern occurrence IDs. Thus using a pattern ID as storage is not itself
   inference from arm names. S02 needs an equivalent owner/case query for an
   initializer independently of whether its later match contains a qualified
   arm. Namespace alias proof and constructed-value alias proof stay distinct.
3. `OwnerRef` is unit-local and declaration-specific; equal printed case names
   do not identify equal owners. Binding identity must also be lexical, with
   explicit barriers for shadowing, patterns, parameters, catch/loop/class/raw
   bindings and deferred callables. A `HashMap<String, OwnerRef>` without
   scope/identity discipline cannot meet this contract.
4. Preserve S25 provisional observations until whole-unit invalidation ends,
   proof-based suppression only for direct roots, retained old root checking
   for unproved subjects, and S26's separate direct-any-formal fallback rule.
   Existing guards/observable-pattern limits must not silently expand.
5. The safe first increment is **qualified local fielded constructors only**,
   through simple immutable bind, sequential bind groups and surface let,
   including transitive aliases. The arbiter agreed this boundary. Unsupported
   joins, singleton values, imports/helpers, raw mutable declarations, extracted
   payloads, copies, annotations and assertions provide no new proof. The
   arbiter's accepted `evidence-model.md` (aacebbb2) explicitly declines
   unmodeled calls/escapes and deferred captures pending S05, while proven
   payload-only writes preserve protected qualified owner/tag facts. No mutable
   field fact is established. This is a sound conservative first contract;
   implementation and exact enforcement delta remain S02 obligations.
6. Preserve four distinct axes: owner membership, discriminant stability,
   payload facts and static instantiation. Qualified constructors emit stable
   owner/tag metadata, but their payload is writable and configurable. A
   mutable payload must never acquire an immutable payload-type claim simply
   because its surrounding binding is immutable. Legacy products have a
   different representation and require separate proof, not an annotation.

S02 independent acceptance must rerun the core matrix at call arguments,
returns and initializers, plus wrong owner with equal case spelling, owner
namespace aliases, transitive aliases, sequential outer-name initializers,
scope exit, shadowed parameters/patterns, guard-only coverage, writes, captures
and opaque eval. Every would-change retained occurrence must join to its exact
baseline CLI acceptance and changed diagnostic before enabling enforcement.
No source migration may add a catchall solely to silence the new diagnostic.

## Serious finding: statement-let loses qualified ADT lowering

The release pin has a defect beyond missing coverage. Reproduce with the same
driver plus the final positional filter `let-emission`; results are written
to `target/let-emission.json`, leaving the 42-row baseline intact.

```lisp
(type Choice (Alpha :number value) (Beta :number value))
(bind x (Choice:Alpha 17))
(let (v (Choice:Beta 29))
  (console:log
    (match v
      ((Choice:Alpha n) n)
      (_ 99))))
```

Native check and both compile modes accept. Both emitted programs throw
`ReferenceError: n is not defined`; strict Public emits correct code and prints
99. The native condition only checks that the subject is an object and emits
`return n` without binding n. This is not a missing-case match and a source
fallback does not repair it.

| Focused fixture suffix | Native checked / stripped | Strict Public |
| --- | --- | --- |
| unshadowed: statement let, incomplete Alpha-only | Choice namespace absent; ReferenceError Choice undefined | Unmatched defensive throw |
| complete: statement let, Alpha + Beta | Choice namespace absent; ReferenceError Choice undefined | Prints 29 |
| keepalive-complete: preceding qualified construction, complete match | ReferenceError n undefined | Prints 29 |
| fallback: preceding qualified construction, Alpha + `_` | ReferenceError n undefined | Prints 99 |
| fallback-only: preceding qualified construction, `_` only | Prints 99 | Prints 99 |
| expression: let itself inside console argument, complete | Prints 29 | Prints 29 |
| block: ordinary block/bind, complete | Prints 29 | Prints 29 |
| silent-complete: same complete match, literal arm bodies | **Prints alpha, exit 0** | Prints beta, exit 0 |
| silent-fallback: Alpha arm plus `_`, literal arm bodies | **Prints alpha, exit 0** | Prints fallback, exit 0 |

The two literal-body controls were suggested by the arbiter and independently
reproduced here, after the payload-binding error was isolated. They show silent
wrong-arm selection, not only an exception. Therefore checking exit codes alone
would incorrectly accept these complete and fallback-safe consumers.

These observations isolate manifestations of missing qualified-use capture
inside statement-position surface let: missing namespace activation and missing
qualified pattern lowering. They do not yet prove the precise source repair.
The original shadowing control independently encountered the second form because
its outer qualified constructor activated the owner namespace.

Recommendation sent promptly to the arbiter: route the serious existing defect
explicitly and hold S02 production until remediation/deferral policy is decided.
Keep it separate in the census: CLI acceptance does not imply runnable input,
and a statement-let site cannot be advertised as a successful S02 consumer
without a real runtime check. No enforcement, emitter repair, scope reduction
or catchall workaround was made during S01.

## Census review

The following records the initial review and its correction history; final
acceptance and fresh full-population replay follow below. A material inherited
seam issue was caught before census: the S25 test request classifies `.lykn`
strictly but collects analysis inputs and analyzes through lax paths. The
native CLI uses strict analysis. The approved test-only correction must use
the same input-kind strictness consistently for classification, collection and
analysis, with qualified and `.lyk` controls compared against the sealed CLI.
Original-vs-corrected observations must remain distinguishable.

The independent 59-unit request was run through the real corrected test binary,
with a separate cache and separately authored inputs. At the first review
cutoff it produced 75 unique retained occurrence IDs and agreed with all 58
actual CLI acceptance decisions (the 59th unit is the real region-suite
builtin). The subject-origin positives did not pass: simple bind, transitive
alias, grouped bind, same-spelled owner and function-local namespace alias
facts were lost after insertion. The known qualified `let` expression was
retained. This was traced to the existing root/sequence final declaration
shadow steps and returned to CC; a zero-candidate conclusion from that observer
would be invalid. `observer-review-before-repair.txt` and the Lykn oracle retain
the five failed positive expectations. Namespace parameter/let and value
pattern/deferred shadow controls did not manufacture qualified membership.

Independent CLI baseline reproduction is complete. The same real S26 source
baseline tool enumerated **430 tracked .lykn/.lyk** files in the independent
release copy, including lib/htmx: **387 accepted, 43 rejected**. The arbiter's
real extractor inputs (409 documents, 1,021 blocks) were reused without changing
source text, with only document context roots remapped to this release copy
and a Book archive exported directly from `33abd069`. Every one of **975**
compiler inputs was replayed through the sealed CLI. This independently
reproduces compilation of the extracted inputs; it is not independent
extraction. Counts are:

| Population / annotation | Accepted | Rejected |
| --- | ---: | ---: |
| Source docs compile | 473 | 8 |
| Source docs compile-fail | 1 | 9 |
| Book compile | 467 | 6 |
| Book compile-fail | 1 | 8 |
| Book continue | 2 | 0 |

The independently generated portable rejection/compile-fail list is byte-for-byte
equal to the arbiter's `baseline/rejections.json` (`cmp` exit 0). Thus the
944 successes and 31 rejections, including two accepted compile-fail annotations,
are reproduced. This is compilation evidence, not execution or a passed docs
test suite. The 43 skips and three fragments supply no compiler input.

An initial baseline run used the default embedded compiler cache and hit
sandbox write failures (261 source accepts/169 rejects). That attempt is kept
as `source-cli-before-xdg.json` and `base-docs-before-xdg/`; it is not classified
as a language regression. Inspecting the real embedded cache implementation
identified its supported `XDG_CACHE_HOME`. Setting it to the independently
owned `sol/cache` fixed the real macro check and allowed the full baseline to
be repeated. No identity, HOME variable, approval bypass or fake CLI was used.

Required denominators: tracked source units (including `lib/htmx` and test
fixtures), real extractor-recognized source docs and Book inputs; retained
match occurrences; unproved direct identifiers; proposed safe immutables;
unsupported/legacy/effectful cases; baseline CLI accepts/rejects; errors and
exclusions. A risk list is not the precise future enforcement delta. Input IDs
plus root ordinal/structural paths identify occurrences; source spans alone
cannot, since macro expansions can share spans.

## Row walk and bubble-up

| Row | Current review disposition | Evidence strength / remainder |
| --- | --- | --- |
| EM-01 | Reproduced | 42 independent fixtures, both native emissions and strict Public/runtime; includes both fielded cases and opposite omitted-case direction |
| EM-02 | Reproduced for evidence-model.md at aacebbb2 | Existing source and adversarial controls inspected; qualified-only conservative rule, protected owner/tag versus mutable payload, conservative unmodeled-effect boundary and D-2612-QLTM stop are explicit |
| EM-03 | Reproduced and reconciled | Final native observer, 144 exact site joins, full CLI baseline, tables and adversarial controls reproduced; see final census receipt |
| EM-04 | Reproduced at S01 scope | Book/guide handoff, PT-04/07, PA-03/06, PG-07 and Arc06 LI-01 ownership, independent review and retrospective complete; preserve QLTM stop |

The core finding supports the arc's split: binding flow needs its own proof;
Public parity remains S06; payload/generic and imported-helper proof remains
with PA-03/06, PG-07 and Project03 Arc06 LI-01. No compiler behavior, Book text,
production branch, release or public route has changed. This evidence supports
S01 close. The arbiter owns canonical integration of the close set, retaining
the explicit Operator stop before S02. No production advancement is authorized
while that stop remains unresolved.

## Final census receipt

Reviewed binary SHA-256:
`554ffa549d6cb7f2a79d1d22743916044ba8c1ee9ddfa715188b4f5370f3e097`.
Reviewed test-only diff SHA-256:
`276cde91ddda38714d45526f981e993d86053ca56918c241ab5d24bdfe19e998`.
Both modified Rust files were inspected. The accidental conditional attribute
on a production visitor path was removed. The strictness correction is confined
to the test seam; remaining instrumentation is test-only. No observer change
belongs on the release branch.

The same independent 59-unit / 75-occurrence oracle now passes all positive
bind/alias/group/let/namespace-alias and negative shadow controls, and agrees
with all 58 actual CLI decisions (one additional unit is the real region-suite
builtin). A further adversarial macro input exposed a false owner from a
shared synthetic span after the first repair. The final observer declines zero
coordinates; independent replay now reports `unresolved-qualified-binding`
for that shadowed number-producing call. Duplicate captured spans also remain
unknown. This helper is an inventory heuristic, not S02's lexical-resolution
strategy. The real macro source and request builder are retained.

Both complete source and documentation observation requests were independently
rerun using that final binary and the independently owned cache. I read and
executed the arbiter's `census.lykn` exact-ID join over these fresh reports.
The generated occurrence and unit-exception TSV files compare byte-for-byte
equal with the canonical `artifacts/census/` copies (`cmp` exit 0 each).
All 26 real `analysis::match_subject` tests also pass independently.
The combined working-tree closing-report draft based on planning `1767536b` was read against
these results and the four opening rows. Its scope and handoff are accurate;
the arbiter applies the accepted dispositions at canonical close.

| Population | Complete | Other stages | Sites in units | Root / nested | Fallback / no fallback |
| --- | ---: | --- | --- | --- | --- |
| 430 source inputs | 412 | 1 classify, 17 expand | 85 in 35 | 9 / 76 | 74 / 11 |
| 975 doc inputs | 968 | 1 read, 5 classify, 1 expand | 59 in 51 | 26 / 33 | 37 / 22 |

All 144 structural occurrence keys reconcile without duplicates, reordering or
unmatched IDs. The completed observer analysis differs from later CLI phases
on 25 source and 18 doc inputs; none contains a retained match. These remain
in the exception table. The CLI accepts inputs containing 142 sites; two Book
sites already reject.

Direct readback confirms four qualified fielded binding occurrences in two
accepted inputs: three payload-getter tests with wildcards/effects in
`adt-pattern-correctness.lykn`, and the complete Some/None match over
`a = Option:Some(42)` in Guide 00 block 46. The adjacent `b` is a singleton
outside S02. Three additional constructor-binding sites in Book §10.4 are
legacy, one already rejected. Book §14.3's JSON:parse result is unresolved
foreign data. The unproved-binding atom buckets include eight members; the
census README separately identifies them and the 73 plain identifiers.
No arm spelling establishes membership. None of the four qualified sites shows
an obvious omission, but that is not the future exact diagnostic count.

I reviewed the final census README, `evidence-model.md` at aacebbb2 and route
handoff. They preserve corpus failures, heuristic limits and unsupported
flows. The protected owner/tag versus mutable payload rule is sound. S02 must
repeat the population after the QLTM prerequisite and compare actual new
diagnostics, including warnings and already rejected files, before enforcement.

Retain the replay and semantic-oracle Lykn sources; observer request/check/review
helpers; macro-shadow source and request builder; this record and retrospective;
and the requested typed-arrow related note plus minimal source for existing
D-2612-AROB. Existing baseline/census tables and patch already have canonical
homes. Bulk generated JS/JSON, copies, caches and binaries remain scratch.
The arbiter owns path alignment and committed artifact placement.

No full `make check`, rendered Book/EPUB, browser/staged parity, human Book
acceptance or compiler implementation acceptance is claimed. Reuse of the real
extractor output and reviewed instrumented binary is disclosed; independent
inputs, cache, replay, comparison and judgment were supplied by this context.
