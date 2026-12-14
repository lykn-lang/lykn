# Slice01 CC intake and reproduction record

## Intake state

Read before implementation at the live assigned source worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc08-slice01`, branch
`codex/project09-arc08-slice01-consl`, clean baseline
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`. The assigned source branch is
registered as its own worktree. Planning files were read from the planning
worktree; current planning HEAD was `ce10c49557c1d9b7528a63fc1b315ecbc81ce721`.
Installed skill catalog entries resolved under the current session catalog to
`r0/collaboration-framework`, `r0/testing`,
`r0/work-verification`, and `r0/javascript-deno-guidelines`; the matching
personal skill files reported versions 3.2.0, 1.3.0, 2.8.0, and 1.0.0.
The source `skills/lykn/SKILL.md` has no version metadata and was read in full
(868 lines). The collaboration, testing, and work-verification skill entry
points were read in full (587, 35, 51 lines). The JavaScript/Deno skill was
read in full (767 lines). Required testing guides 01/03 and work-verification
guides 01/02/05 were read in full. All reads occurred before edits.

Required source inputs read completely:

- `AGENTS.md` (197 lines), `docs/host-contract.md` (79 lines, v2),
  `skills/lykn/SKILL.md` (868 lines).
- Assignment `cc-prompt.md` (full, 9,023 bytes), sibling `slice-plan.md`
  (full, 9,608 bytes), and `ledger.md` (full, 2,211 bytes) at the live planning
  state.
- Parent `arc-plan.md` sections Public contract, Design and starting evidence,
  Slice breakdown, Slice01 verification, Scheduling and acceptance (lines
  43–245).
- Source guide sections: surface forms Modules, JS Interop, `obj`, `for-of`;
  anti-patterns ID-07–09 and Lykn-specific anti-patterns; core idioms ID-07–09,
  ID-21, ID-25, ID-27–28; API design ID-09–10; function closures ID-18–19;
  project structure ID-08–09; CLI ID-04d; testing DSL ID-01–09, ID-11–16.
- Required data: `project.json`; the complete Makefile recipes for build-release,
  fresh-artifacts, test-rust, test-suite, test-lykn, test-docs, lint, common-checks,
  and check; `packages/testing/deno.json`, `packages/browser/deno.json`, and full
  `test/surface/obj_test.lykn`, `fn-lambda_test.lykn`,
  `js-interop_test.lykn` files.
- Reference-only Arc07 reproduction and Arc01 packaging evidence are pending
  the implementation evidence work where the staging route is needed.

The required current Deno runtime was verified with the specified runtime path:
`deno 2.9.6 (stable, release, aarch64-apple-darwin)`, V8
`15.0.245.2-rusty`, TypeScript `6.0.3`. Source HEAD and branch matched the
assignment and source status was clean. Git author/committer identity was
inspected read-only; no identity values were changed.

## Contract readback and evidence plan

- **CS-01** — `project.json` currently has three workspace members and package
  import keys for lang, browser, testing. Add only `./lib/consl` plus
  `@lykn/consl` mapped to `./target/lykn/build/consl/mod.js`. The package root
  must declare name `@lykn/consl`, version `0.6.0`, exports `./mod.lykn`, and
  `lykn.kind: runtime`. The implementation exposes precisely 19 default
  namespace keys from the slice plan; this default export is an explicit
  assignment exception to source core idiom ID-07's general named-export
  preference. Evidence: source inventory, workspace/import wiring, real build,
  compiled export and staged manifest.
- **CS-02** — Host state remains the only state. A property getter reads the
  current `globalThis:console`, resolves its current native camelCase method,
  and returns `(js:bind member host)`. That preserves the native receiver and
  returns native results/errors while adding no authored invocation wrapper.
  Import/member reads are passive, and only the façade receives its 19
  enumerable getter descriptors. Evidence: actual native host calls and output,
  extracted method call, real return/error observations, before/after native
  descriptor/state comparison, and static inspection of generated output.
- **CS-03** — Native count, group and timer state must be shared, because calls
  go directly to the native receiver/method. Use unique labels, cross direct and
  façade calls for count/reset and timer lifecycle, and balance all opened
  groups/timers. Evidence: real Deno output/state and isolated browser page
  checks, with host-specific default/missing-label behavior recorded rather
  than presumed.
- **CS-04** — Use actual `lykn build` and `lykn dist`, inspect generated output,
  then copy only the staged package to a new `/private/tmp` consumer. Resolve
  `@lykn/consl` by the copied package manifest's import map, compile Lykn
  consumers and run one fresh Deno consumer. Compare staged/copied/served bytes
  by SHA-256 and capture no-import and consl-only real `deno info --json`
  graphs. Keep useful public types/declaration claims limited to what staging
  actually emits.
- **CS-05** — A real Lykn-authored loopback server serves an ESM page importing
  the same copied staged root through a browser import map. The page calls all
  19 methods with unique `consl-a08-s01` labels, presents exact status/error
  text in the DOM, and has a repeatable Run checks action. Root owns actual
  in-app browser/native-console observation; this record can only attest the
  server, exact bytes and handoff, not browser acceptance.
- **CS-06** — Run focused real Lykn checks (including the new package/tests,
  because Makefile lint enumerates `packages examples test` and omits `lib`),
  build/dist/consumer/browser checks, then canonical `make check` once on the
  final candidate. The Make target includes `common-checks` and `test`, with
  documentation already included; do not repeat `make test-docs`. Commit only
  the authorized source paths via `git commit --only`, preserve both required
  trailers, and leave acceptance/closure to CDC and independent reviewer.

Binding constraints: no mocks or fake external behavior, no host console
replacement/monkeypatch, no handwritten JS helper/orchestration, no Python
execution, no compiler/Rust or unrelated files, no Git identity mutation, no
remote actions, and no claim of independent acceptance. In this Lykn
repository, contributors may use repository-native Cargo/Make commands even
though ordinary Lykn users use the `lykn` CLI. Runtime commands use the
verified Deno 2.9.6 path. The new `lib/` and external `/private/tmp` work
require scoped sandbox escalation where needed.

## Implementation evidence

Pending. This file is CC intake and reproduction evidence only; ledger status,
close records, and reviewer acceptance remain CDC-owned.

## Iteration01 intake and revised readback

Before dependent correction/staging/consumer work, I read the preserved
`cc-prompt.md` again in full and read the complete
`cc-prompt-iteration01.md`, updated `slice-plan.md` v1.1, and current `ledger.md`
from the live planning worktree. The Arc07 reproduction artifact was re-read in
full (424 lines), including its real browser ESM/classic delivery route; Arc01
accepted packaging references were consulted for the staged package-root route.
The required source `skills/lykn/SKILL.md`, `AGENTS.md`, host contract, and
source guide15 ID-04d had already been fully loaded at the same assigned source
pin and remain applicable. The iteration's assigned source is still branch
`codex/project09-arc08-slice01-consl`, HEAD
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`, now with only owned initial edits
in `project.json`, `lib/`, and `test/lib/`.

The actual first dist output was inspected completely: it contains `mod.js`,
`mod.d.ts`, metadata, LICENSE and README, but no `mod.lykn`. Its generated
`deno.json` still declared `exports: "./mod.lykn"`, so the actual root target
was absent. The generated `package.json` separately declared `".": "./mod.js"`.
This is a real CS-01/CS-04 failure, not something a hand-written consumer map
may bypass. Iteration01 supersedes the initial source recipe: set the source
`lib/consl/deno.json` `exports` to `{ ".": "./mod.js" }`, rebuild and restage,
then derive both Deno and browser import-map targets from the generated root
export and verify each target exists before importing. Generated manifests stay
compiler-owned.

The first focused Lykn test run reached real Deno 2.9.6 and exposed that the
initial façade descriptors were keyed by lisp-case literal strings while
surface calls compile to camelCase property keys; inventory and multiword calls
failed. The correction uses one native camelCase key as the descriptor key and
current host lookup key, which matches Lykn's source spelling normalization
and removes the unused parallel label column. A proposed real-error witness
using a throwing label coercion was also falsified by the native Deno host:
`console.count` accepted the object and produced no thrown error, so that test
cannot establish an error identity contract without changing the host. The
current test suite is being revised to retain genuine host calls and their real
return values; the no-authored-wrapper/no-catch forwarding path will be shown
by generated-code inspection, and this host's lack of a naturally triggered
standard-method throw will be stated as an observation limit.

Iteration01 leaves every ledger row open and the initial full scope/gates in
force. CS-01/04 will be checked against the regenerated actual export. CS-02
will be supported by real Deno calls, extraction, rendered output/return values,
passive-access inspection and emitted getter code; exact native thrown-error
identity remains unobserved on this Deno console. CS-03 uses one shared count
label with native 1 → façade 2 → façade reset → native 1, plus balanced
cross-boundary timer/group operations and omitted-label behavior. CS-04 maps
consumer imports from the regenerated manifest's root export and records actual
fresh Deno graphs and byte hashes. CS-05 will use that same copied staged root
in a real loopback-served ESM page; root retains actual in-app browser
observation. CS-06 still requires focused `lib/` checks and final `make check`,
then distinct reviewer replay. The earlier failed staging/tests are preserved
here as history; no acceptance claim is made.

## Candidate `fa6441ea` implementation and replay evidence

The stable source candidate is commit `fa6441ea9fb2ed74549586e1f4fd9b0825837b33`
(tree `0d202b2bdd288302671e194cd6f4fd94239b7cfa`) on
`codex/project09-arc08-slice01-consl`. The worktree was clean after the
commit. Its four owned paths are `project.json`, `lib/consl/deno.json`,
`lib/consl/mod.lykn`, and `test/lib/consl_test.lykn`. The commit message has
the required two physical contiguous trailers in order; `git
interpret-trailers --parse` returned both exact lines. Git author/committer
identity remained the existing Duncan McGreggor identity; no Git config or
identity environment was changed. The first metadata attempt contained a
literal backslash-n separator and was amended by CDC-authorized metadata-only
amend; source tree stayed byte-identical.

The façade contains exactly 19 native camelCase descriptor keys. Every getter
looks up the current `globalThis.console`, reads that member, and returns the
native member bound to that host. The façade adds no call wrapper. The test
suite is real Deno/Lykn source and invokes every method in actual colon-call
form, checks inventory and `undefined` return values, extracts a method,
checks variadic arguments, crosses native/façade count and timer state, and
checks omitted-label host behavior. Final focused
`PATH=/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:$PATH ./bin/lykn test test/lib/consl_test.lykn`
exited 0: 6 passed, 0 failed. Output showed count 1, 2, reset then 1, and
cross-boundary timer rows. Native severity, formatting, group, trace, dir,
table and inventory output appeared in the same run. An earlier attempted
throwing-property getter and invalid table argument inside `Deno.test` did not
cause that test runner's console to throw; those expectations were removed.

The initial build invocation had incomplete output and no known definitive
exit; it is retained as incomplete/unknown, without inferring why no binary
was present. The definitive `make build-release` rerun exited 0. Initial
`lykn dist` exposed the real export defect: staged `deno.json` said
`./mod.lykn`, which did not exist in dist (actual runtime file was `mod.js`).
The source package manifest was corrected to `exports: {".": "./mod.js"}`
and actual `./bin/lykn build` and `./bin/lykn dist` reruns exited 0. Both
staged Deno and npm manifests now declare root target `./mod.js`, and that
file exists. No generated manifest/compiler source was edited. A prior
focused test also caught kebab-case descriptor keys despite Lykn colon calls
compiling to camelCase; the committed test and façade now use and exercise
camelCase keys.

For a fresh external consumer, the package was copied from actual
`target/lykn/dist/consl` to
`/private/tmp/lykn-p09-consl-a08-s01/target/consumer/package`. The Lykn
`prepare-consumer.lykn` fixture reads the copied `deno.json` root export,
requires `./mod.js`, verifies the file exists, and derives both Deno config and
browser import-map targets from that export. It generated the import target
`./target/consumer/package/mod.js` for Deno and
`/target/consumer/package/mod.js` for the served browser. Both no-import and
consl-only Lykn consumers compiled and ran with Deno 2.9.6 using
`--no-npm --no-remote`; both exits were 0. Actual `deno info --json` graphs
were saved at `target/consumer/graphs/no-import.json` (one module, the consumer
only) and `consl-only.json` (consumer plus copied `mod.js`, with no lang/htmx/
sse/runtime import). The staged/copied/served `mod.js` SHA-256 matched exactly:
`507051bd207f379debf80a25142429a216785b52bb19ef41f515b03e40987312`.
The copied staged `deno.json` hash was
`e163ef61af2e8f79d2f82490376fdee9dc345c0f1b87b29025d82dc9ddbd143e`; staged
`package.json` hash was
`329c44dc72464c3bbaedb4de64814fa0f3710d70893c4f82c60232b07988779f`.

Real native error witness: Deno's direct `console.table({x:1}, 42)` outside
its test runner exits 1 with `Error: The 'properties' argument must be of
type Array: received type number`. Root then ran the retained Lykn fixture
`artifacts/fixtures/table-error.lykn` against the actual staged/browser module.
Both direct native and façade calls were caught and serialized as
`[true,"Error","The 'properties' argument must be of type Array: received
type number"]`; exact name/message comparison passed and the Lykn process
exited 0. No claim is made that separately allocated thrown errors have the
same identity. The fixture source SHA-256 is
`5f8f94159bf79d43ca0f25e271c4cc132a79c1e25a5875bcf53ab048e7835190`;
root also recorded its compiled JS SHA-256 as
`2cde6ddb9f13a0c7eae7ed2e72ed3745fc532edc39cb179e809e89af8fcd47a6`.

The browser replay sources are preserved as real Lykn fixtures in
`artifacts/fixtures/`: `prepare-consumer.lykn`, `no-import.lykn`,
`consl-consumer.lykn`, `browser-client.lykn`, `prepare-browser.lykn`,
`server.lykn`, and `table-error.lykn`. Their source hashes are recorded by
`shasum -a 256 artifacts/fixtures/*.lykn`. To regenerate consumer/page bytes,
rebuild and dist the source package, copy only the resulting `dist/consl`
package to a fresh external consumer, compile/run `prepare-consumer.lykn` so
its import target comes from the copied manifest, compile/run the no-import
and consl consumers, compile `browser-client.lykn` to
`target/consumer/browser-client.js`, then run `prepare-browser.lykn` to write
`index.html` from the generated browser import map. Compile/run `server.lykn`
from the external consumer root; it reads and serves those exact copied and
generated files. No JavaScript helper or bundler is involved.

The local Lykn HTTP server is running on `127.0.0.1:8128`, URL
`http://127.0.0.1:8128/`, in Deno exec session 63525. Successful curl smoke
observations: `/health` 200 `text/plain;charset=UTF-8`; `/` 200
`text/html; charset=utf-8`; `/target/consumer/browser-client.js` 200
`text/javascript; charset=utf-8`; `/target/consumer/package/mod.js` 200
`text/javascript; charset=utf-8`; `/no-such-route` 404. `cmp` confirmed staged,
copied and served module bytes are identical; browser client served hash is
`3d9da45a392cfe08bd6fd349c6e16098663fe5e5ed27a40fa716c9b92d0bece4`, page
hash is `cf6b2dc952625b2b4bc879a36b2583413e27567d49696d1593dcd13de4806a48`.
Failed server attempts are retained as history: first, the route expression
attempted to access `pathname` from the URL string and returned 500; after
binding `new URL` and its pathname, a response header shape issue still
produced 500; the asynchronous handler's `:returns :promise` annotation also
checked the resolved `Response` as a Promise. The final fixture binds parsed
URL/path, uses actual header objects, and has a synchronous response handler;
the root/client/module 200 and missing-route 404 smokes then passed. These
observations do not establish the cause of every earlier 500 independently.

Root reports actual in-app browser observation at 2026-12-14 00:50:18 CST:
a fresh tab initially showed `Ready: no calls have run.` and no filtered
native calls. Root clicked the accessible `Run checks` button once; the DOM
showed the exact expected PASS text. Captured native calls included shared
count 1/2/1, formatting `left 42 true`, requested severity levels, group
markers, inventory/shared/reverse timer pairs and trace attributed to
`browser-client.js`; no fixture failure or timer warning appeared. Root owns
this browser observation. It does not establish silent-method visibility,
stack/internal call identity, or native group indentation.

The required final command
`PATH=/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:$PATH make check`
exited 0 on source tree `0d202b2...` (the later commit amend changed only
metadata). It passed dependency and cited-path checks, release build, clippy,
rustfmt, Lykn syntax checks, Lykn lint (201 files; the Makefile lint traversal
covers `packages`, `examples`, and `test` and omits `lib`, so the new `lib/`
package was checked with focused commands), fresh artifacts including
`@lykn/consl`, all Rust suites, and documentation tests (482 passed, 0 failed).
The command ended `All checks passed (build + lint + test)`. Focused package
checks and the 6-test real package suite supplement that traversal. Acceptance
and closure remain with the distinct reviewer and CDC; this record is not an
acceptance claim.

Correction to the iteration01 intake sentence above: the complete Arc01
Slice02 reproduction artifact was read after the iteration receipt (and before
consumer implementation), not before it. The Arc07 reproduction artifact and
required source/skill readings were read as stated. This correction preserves
chronology rather than silently rewriting the earlier note.

Focused committed-file checks: `PATH=/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:$PATH ./bin/lykn check lib/consl/mod.lykn test/lib/consl_test.lykn` exited 0 (`mod.lykn`: 4 top-level expressions; test: 8). `./bin/lykn lint lib/consl test/lib` exited 0 with no findings (2 files), and `./bin/lykn fmt --check lib/consl/mod.lykn test/lib/consl_test.lykn` exited 0. An initial `./bin/lykn check lib/consl` directory-form invocation exited 1 (`Is a directory`); rerunning with the two actual source paths passed. The final `make check` and six real Deno tests are recorded above.

Declaration and gate-log limits: staged `mod.d.ts` contains only
`export * from "./mod.js";`; it does not describe a useful default façade
shape. The staged `package.json` has no `types` field. No type-surface claim is
made from these generated declarations, and no compiler/type work was part of
this slice. The final `make check` command returned exit 0 and its final
captured lines reported `All checks passed (build + lint + test)`, but the
tool-output capture was truncated because the gate emitted thousands of lines;
this record does not claim a complete preserved stdout log.
