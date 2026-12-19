# Independent CDC verification — generic named-option schema S02

Reviewer: assigned Sol 6.1 High, independent producer-only context, 2026-12-19.
Reviewed clean source `e35321d0bb1eb852ae2c39bf0bc107a073829a39`, tree
`9c4d1b493f500841ac5ca1bb547e18e1459a373a`, branch
`codex/named-options-fs-producer`, worktree
`lang/.worktrees/named-options-fs-producer`. All 19 authored source hashes
match; all 13 CC receipt/archive hashes match. Tracked status and exact
HEAD/tree remained unchanged after review. No source or Git mutation.

**Overall HOLD, limited to the committed documentation citation gate.**
No functional parser or producer regression was found. The CC canonical log
is authentic and green, but it does not establish a green gate at this committed
candidate: the citation checker resolves committed HEAD.

| Row | Disposition | Evidence |
| --- | --- | --- |
| NS-01 | ACCEPT | Actual checked generic Lykn helper, private nominal Required/Choice ADT, schema validation, required raw AST retention, exact spelling, defaults and rejection controls pass. |
| NS-02 | ACCEPT | Two different authored companions consume the actual same helper through accepted S01 production. Relocated native/public positive and negative runs pass. |
| NS-03 | HOLD, repository gate only | Raw identity/order, once-only expression events, contextual errors and absence of helper runtime payload pass. Full canonical `make check` at committed HEAD fails F1 below. |

## F1 — blocking committed citation failure

`docs/guides/18-named-options.md:49` introduces backticked `lib/fs` as a future
example, but no such tracked path exists. Independent
`CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` exits **2** at
`check-cited-paths`, before build/lint/test prerequisites execute. The exact
failure is retained in [cdc-make-check.log](artifacts/cdc-make-check.log).
Use conceptual prose for the future package, retaining actual manifest teaching,
then commit the correction and run the full unmodified canonical gate at that
committed revision. Do not manufacture an empty package or change the checker.

The inspected CC log reports 1809 tests / 117 steps, 491 documentation tests
(17 blocks skipped), zero failures. That is inspected CC evidence, not a
successful independent full gate on `e35321d0`.

## Independently executed checks

Pinned compiler `/private/tmp/p15-arc01-book-bin/lykn`, accepted Arc01 source
`ee3ee6e42f984605b121e0e45bed2694ef76b463`, SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Pinned native esbuild
`/Users/oubiwann/lab/lykn/lang/.worktrees/native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild`,
source provenance `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
Binary hashes were checked independently; source provenance is supplied, not
attested by the binaries. Public compiler is this candidate's ordinary built
`target/lykn/build/lang` modules under `project.json`; host is Darwin ARM64.

- Pinned ordinary `lykn build`: exit 0.
- Real `tools/named-options-test.lykn`: exit 0. Fresh workspace
  `target/named-options-tests/374f80c6-3898-46dd-8f8b-7886cb73ad8d`.
  Two relocated consumers, five positive invocations, four successful
  native/public compilation-and-runtime paths. All 25 negatives on each
  backend pass: 9 file, 7 palette, 9 schema. Native outputs remain absent on
  failure; public expansion throws before emission.
- Real accepted `tools/companion-producer-test.lykn`: exit 0. Workspace
  `target/companion producer tests/02e89cfd-36b2-406e-a8c9-59fc7db35d83`.
  Four freshness productions plus manifest-race production, six native/public
  relocated compilation-and-runtime pairs, 23 failure controls. Helper change
  invalidates both bundles; source removal and manifest snapshot checks pass.
- Independently authored [Lykn discriminator](artifacts/cdc-independent-probe.lykn):
  final exit 0, **28 assertions**. Six basic identity/order/default/spelling
  assertions, empty schema, six direct rejection controls, five reader
  punctuation spellings, and two independently authored staged consumers on
  both native/public backends (ten compile/no-payload/runtime assertions).
  Nested list/array/object, boolean and null expressions survive unchanged;
  `foo_bar`, `foo-bar`, `MixedCase`, `Screen` remain distinct. Direct helper
  checks import the compiler-produced real helper module, not a copy of its
  implementation. Staged tests use the real bundled companions.
- `lykn fmt --check` on six implementation/consumer/harness sources: exit 0.
  `lykn lint lib/named-options test/fixtures/named-options tools/named-options-test.lykn`:
  exit 0, no findings in nine files. `lykn check` on helper, both companions
  and harness: exit 0 (10, 10, 7 and 13 top-level forms). Native callback
  transport requires staged sources, so ordinary check of raw unstaged
  consumer imports is not substituted for the actual integration proof.
- `git diff --check HEAD^ HEAD`: exit 0. All source/receipt hashes match;
  raw verification logs are retained under `artifacts/cdc-*`.

## Source assessment and limits

The parser contains no filesystem vocabulary; schema choices are consumer data.
Its keyword-name delimiter list agrees with both actual readers' atom scanning
delimiters, preserving case and punctuation rather than identifier-normalizing
names. Private branded ADT construction/matching stays within the helper;
ordinary exported functions avoid imported nominal-owner assumptions. Map keys
avoid object-property collisions. Required values are returned by identity,
never evaluated or modified, while the order array records supplied keys only.
The two companions check order and identity at actual callback transport, and
consumer event traces demonstrate once-only caller-order evaluation.

Malformed-schema controls exercise duplicate/empty/delimited names, empty,
duplicate, nonliteral and damaged choice arrays, bad defaults and invalid
roles. Independent controls also damage an authentic Required role. Typed
constructors reject wrong field types before parse; valid typed declarations
with malformed contents receive operation-labelled parser diagnostics.
This parser expects actual reader AST, not arbitrary adversarial fabricated
objects or effectful accessors. It is not an AST verifier or security boundary.

Native callback errors retain operation/option but report `0:0`; public errors
name the macro without a precise span. This known source locator limitation
matches the selected preflight and CC disclosure. No filesystem operations,
await behavior, host permissions, source composition with Arc02, publication,
or Book acceptance is claimed by S02.

## Failed attempts and retrospective

Initial independently replayed fixture run failed at native compilation with
`Operation not permitted`; identical authorized replay outside the sandbox
passes. Original log and complete failed workspace are retained separately.
Independent probe attempt01 used unsupported parenthesized method receivers;
attempt02 used unsupported value-form try. Both failed probe receipts remain;
attempt03 corrects only those authored probe forms and passes. These failures
are not parser defects. Probe compiler warnings about names used by top-level
loops remain in receipts; no generated output was edited. CC's earlier failed
attempts and archives are untouched.

The functional evidence supports NS-01/02 and the behavior portion of NS-03.
The substantive lesson is to rerun committed-HEAD gates after committing:
a valid-looking future path example passes an earlier working-tree review yet
breaks citation validation once that document enters HEAD. Close only after
the minimal documentation correction has a green committed full gate.

Replays use the exact command forms in CC evidence, the two absolute tool paths
and hashes above, and explicit `--no-prompt --cached-only --allow-read
--allow-write --allow-run`. Independent probe first compiles
`lib/named-options/mod.lykn -o target/cdc-s02/helper.js`, then runs
`target/cdc-s02/probe.lykn` with those permissions. The retained probe embeds
the successful relocated workspace path. [Functional archive](artifacts/cdc-functional-proof.tar.gz)
preserves its source, generated helper, actual fixture snapshot/bundles and
command/runtime receipts. [Failed sandbox archive](artifacts/cdc-sandbox-failed-proof.tar.gz)
preserves the initial fixture run. No review claim depends on a mock compiler,
hand-written JavaScript, Python, Node/npm additions or network acquisition.

## Correction01 independent final disposition

Reviewed exact clean correction commit
`5af89fb9c8992387bec22dce57b3f70981d519ea`, tree
`8494919c565857d0aecac9c05b8d0f04c1605399`, in the same exclusively leased
producer worktree. **NS-01, NS-02 and NS-03 ACCEPT at this checkpoint.**
F1 is resolved. The earlier HOLD and all failed receipts above remain historical
evidence, not the final disposition. S02 acceptance does not imply composition
with the separate Arc02 compiler work, filesystem operations, or release.

The complete diff from the original reviewed candidate changes only three
replacement lines in `docs/guides/18-named-options.md`, removing the uncreated
filesystem path example while retaining the manifest/package-selection teaching.
No parser, fixture, harness, compiler or producer source changed. All 19
correction source hashes and all five correction CC receipt hashes verify.
Thus the 28-assertion independent discriminator and accepted producer regression
above remain applicable to byte-identical functional source. No changes to the
citation checker or historical census were made.

Independent checks executed at the **committed correction HEAD**:

| Check | Actual result |
| --- | --- |
| `CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check-cited-paths` | Exit 0; 65 documents, 601 historical citations admitted by the unchanged census. |
| `CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` | Exit 0; release build, lint and native Rust suites pass; 1809 Lykn/Deno tests, 117 steps, zero failures; 491 documentation tests, zero failures (17 skipped blocks). |
| Exact pinned `tools/named-options-test.lykn` replay | Exit 0; two real relocated consumers, five positive invocations, four backend compile/runtime paths, all 25 rejection controls on each backend. |
| Source identity and whitespace | All 19 source hashes match; `git diff --check HEAD^ HEAD` passes; final tracked status clean and HEAD/tree unchanged. |

The replay uses exactly the compiler/esbuild binaries, absolute paths and hashes
specified above; public compiler comes from this checkout's canonical build.
Successful fresh workspace:
`target/named-options-tests/7a1363f5-333f-442c-a72a-a993b8be0dcb`.
Raw canonical, cited-path, harness and hash verification logs are
`artifacts/cdc-correction01-*.log`; the complete targeted proof is archived as
`artifacts/cdc-correction01-functional-proof.tar.gz`. The correction receipt
inventory is `artifacts/cdc-correction01-receipts-sha256.txt`. Known callback
locator and unused-binding warning limitations remain as disclosed above.

Closing retrospective: the correction is deliberately documentation-only.
Committed-HEAD validation now independently proves the previously missing bar,
and the unchanged implementation retains the broader independent functional
evidence. No further functional change or speculative HOLD is warranted.
Producer read/build/runtime lease released to root after these checks.
