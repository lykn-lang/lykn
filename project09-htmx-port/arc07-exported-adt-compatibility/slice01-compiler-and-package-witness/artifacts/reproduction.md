# Slice01 reproduction and verification

## Assignment and intake

This evidence is for the Operator-authorized Arc07 Slice01 only. The planning
open set is committed at `planning` HEAD
`4f64124c0d7496b45625ed6a927810a1c89058fd`; its prompt, plan and ledger are
226 lines in total and were read completely. The clean source task worktree is
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc07-slice01`, branch
`codex/project09-arc07-slice01-adt-witness`, exact HEAD
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`. No source implementation change
is planned. All build and disposable fixture output is confined to `target/`
directories; no Python execution, mock, fake service, fake CLI, compiler repair,
Slice02 work or remote action is authorized.

### Required-reading extents and inspection coverage

| Input | Identity and loaded extent | Query / inspection coverage |
| --- | --- | --- |
| `cc-prompt.md`, `slice-plan.md`, `ledger.md` | Planning HEAD above; complete files, 107, 110 and 9 lines | All five ledger criteria and exact gates inspected |
| `cc-prompt-iteration01.md` | Planning HEAD `4f64124c0d7496b45625ed6a927810a1c89058fd`; complete 27-line corrective assignment | Required-full; no acceptance or behavior change, receipt correction and original assignment continuation inspected |
| Current `slice-plan.md`, original `cc-prompt.md`, `ledger.md` | Planning HEAD above; complete files, 110, 107 and 9 lines | Re-read under iteration01; all five ledger criteria and unchanged gates inspected |
| Source `AGENTS.md` | Source HEAD above; complete 197-line file, loaded in contiguous ranges 1–120 and 121–240 (the latter reaches EOF); SHA-256 `fa78f49b3b7bcca6935d942b044e966305f26abb71e1d16794c50559f29de785` | Repository homes, Lykn/Deno command boundaries, no-fake/no-Python rule, allowed Git actions and output ownership inspected |
| `collaboration-framework/SKILL.md` | Installed personal skill catalog, v3.2.0; complete file, 587 lines | Autonomous Mode/CC intake routing and ledger/independent acceptance discipline inspected |
| Testing `SKILL.md` and `guides/03-validation-gates.md` | Installed skill catalog, v1.3.0; complete entrypoint and 132-line gate guide | Real substrate, final consumer boundary, negative control, package/browser gates and exact receipts inspected |
| `engineering-methodology/guides/01-engineering-methodology.md` | Installed collaboration-framework v3.2.0; complete `## Autonomous Mode` section, lines 330–554 | Scope, source/worktree ownership, role separation, stable-input rules, handoffs and closure obligations inspected |
| `engineering-methodology/guides/07-implementation-prompt-authoring.md` | Installed collaboration-framework v3.2.0; complete `### Required reading and CC intake` section, lines 305–406 | Required-full/section/data/conditional distinctions, bounded read recovery, readback and evidence limits inspected |
| `project-management/guides/README.md` | Installed collaboration-framework v3.2.0; complete 232-line wayfinder, loaded in contiguous ranges 1–120 and 121–240 (the latter reaches EOF); SHA-256 `c20dc8842776c81c5948092b7dd9b0309589b8a90a69e6a5d879d0644435d04a` | Planning/close conventions and no-silent-bubble-up rules inspected; CDC owns close/commit actions |
| Repository `skills/lykn/SKILL.md` | Source HEAD above; complete file, 868 lines | Surface/module/export constraints, build/dist lifecycle, generated output rule and Deno boundary inspected |
| `docs/guides/09-anti-patterns.md` | Source HEAD above; complete file, 1,117 lines | All entries and summary inspected; use typed surface Lykn and avoid `:any` except where the issue witness explicitly preserves its historical shape |
| `docs/guides/05-type-discipline.md` | Source HEAD above; complete ADT and match sections (`ID-03`, `ID-04`, `ID-24`, `ID-25`) | Typed constructors, owner-local exhaustive matching inspected |
| `docs/guides/10-project-structure.md` | Source HEAD above; complete package-layout section (`ID-03`), plus workspace/build output sections | Source roots, target build/dist paths and generated declarations boundary inspected |
| `docs/guides/15-lykn-cli.md` | Source HEAD above; complete build/dist sections (`ID-04d`, `ID-06`) | Actual CLI order and staging semantics inspected |
| Arc07 `arc-plan.md` | Planning HEAD above; complete `Starting evidence`, `Recommended module boundary`, `Slice01 verification` sections | Selected verification pin kept distinct from Arc01/Project08 historical evidence |
| Arc01 Slice02 `artifacts/reproduction.md` | Planning HEAD above; entire 124-line file read; required `Toolchain and inputs`, `Build, stage and consume`, `Browser replay` sections included | Actual fixture files also inspected: root, opt-in SSE, helper, consumers, ESM/classic browser and server source; historical recipe only, new outputs must be fresh |
| Project08 Slice03 `artifacts/reproduction-and-verification.md` | Planning HEAD above; entire 112-line file read; required `Original issue witness` and `Discriminating regression` sections included | Original and stronger expected values, getter order and historical discrepancy ownership inspected |
| Project08 paired fixtures | Immutable planning Git commit `1a1cb052`; both complete fixture contents retrieved with `git show` | The two sources differ only in first-line `(export ...)` wrapper; regression body is otherwise byte-for-byte identical |

No output remained truncated after contiguous recovery. Rust source editing and
JavaScript/Deno source editing are not applicable: this assignment changes no
compiler source and authored test, driver, fixture and page logic will be in
Lykn. Tool invocations of Cargo and Deno are contributor verification steps,
not substitute user workflows. There are no additional structured-data
selectors in the prompt; the required historical pair query is the two exact
`git show` paths noted above.

The first receipt incorrectly recorded source `AGENTS.md` as 112 lines and the
project-management README as a complete 100-line read. CDC identified those
claims as inaccurate. Source `AGENTS.md` is 197 lines; it was reloaded in
contiguous bounded chunks 1–120 and 121–240 through EOF. The full
project-management README was reloaded in chunks 1–120 and 121–240 through
EOF; it is 232 lines. The corrective assignment
`cc-prompt-iteration01.md` was then read in full, followed by a full reread of
the current slice plan and ledger. This preserves the inaccurate original
receipt as history; the correction changes no task acceptance criterion.

### Contract readback

HW-01 binds every conclusion to the clean `72c7e3e5` source task pin and to the
actual native binary and public API built from those same source bytes; Arc01's
older compiler and Project08's `9e67f980` result are provenance, not the tested
compiler. HW-02 requires both three-line issue programs to emit `42` and the
committed stronger pair to emit exactly
`[42,["getter-text",29],["a","b"],"guard-fallback"]`; the sole source
difference is the export wrapper. A deliberately wrong expected result must
fail through the same real comparator as the passing result. The stronger
oracle catches positional field reads, wrong binding names/order, duplicate
getter reads and lost guard fallback.

HW-03 is a package-delivery proof: retain Arc01's real `lib/htmx` root and
opt-in `./sse` entries and sibling-helper sentinel, add an owner module with
an inline exported typed ADT and local match, expose an ordinary function
through the package root, then build/dist with the pinned CLI and compile/run a
consumer that imports fresh copied stage bytes. Keep generated JavaScript,
package metadata and declarations compiler-owned; inspect their actual paths
and resolved import graphs. The public `lykn(source)` compiler and native
compile both exercise the owner source. This does not prove matching on an
imported constructor or full htmx behavior parity, and it does not claim that
the port already has an ADT-bearing product path. HW-04 needs browser ESM and
classic artifacts compiled from that staged owner witness, served over real
loopback HTTP and observed in the in-app browser; Deno alone cannot satisfy the
browser observation. Record exact URLs, served-byte hashes, values and server
lifecycle for root to inspect. Same-module semantic failures belong to
Project08 with the exact pin and witness; staging/runtime/browser discrepancies
remain delivery findings. HW-05 remains proposed-done only after a five-row
walk and scope comparison; independent reviewer acceptance and CDC closure,
bubble-up, commit and retrospective stay separate.

The easily missed invalidator is confusing a working JavaScript import or
ordinary cross-module function with imported ADT metadata/type matching. The
authorized architecture deliberately keeps pattern matching inside the owner
module. Another invalidator is serving a hand-written/generated-in-parallel
approximation instead of the bytes produced by the exact pinned `lykn build`,
`lykn dist`, browser bundler and fresh consumer path.

The corrected extents do not change this readback: preserve the exported vs.
unexported semantic pair, prove the exact pinned native/public and real staged
consumer routes, keep matching within its owner, distinguish package witness
from htmx behavior, and leave fresh independent acceptance to the assigned
reviewer.

## Execution evidence

### Native toolchain build

The source revision was re-confirmed as clean HEAD
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830` before build. `rustc +1.97.0
--version` returned `rustc 1.97.0 (2d8144b78 2026-07-07)` and Cargo returned
`cargo 1.97.0 (c980f4866 2026-06-30)`. Deno is 2.9.6 stable, V8
15.0.245.2-rusty, TypeScript 6.0.3; its pinned binary at
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` hashes to
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
The seeded native esbuild 0.25.5 binary hashes to
`58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.
The real compiler Deno cache exists at `/private/tmp/lykn-11-deno`.

Command (working directory: the pinned source task worktree):

```sh
CARGO_TARGET_DIR=/private/tmp/lykn-p09-s01-run.0gtAHP/target cargo +1.97.0 build --locked -p lykn-cli --bin lykn
```

Exit 0; elapsed Cargo-reported time 8.39 seconds; no warning or error was
reported. The resulting binary reports `lykn 0.6.0`, SHA-256
`cc6736888c5cf585866e8d036c7aa9eb8d187fdb03bc1ffe4a03549a59185841` at
`/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn`. This is the
successful native-build receipt observed before the iteration01 correction;
after re-reading that corrective assignment and its required sources, the
pin and unchanged assignment were reconfirmed. It does not establish runtime
behavior or package delivery.

### Same-module #9 pair — native CLI

The two stronger fixture files under `fixtures/` were compared byte-for-byte
to the same paths in immutable Git commit `1a1cb052` using
`git show 1a1cb052:<path> | diff -u - <artifact-path>`; both comparisons exited
0. Comparing the committed exported and unexported files with `diff -u` exited
1 as expected and showed exactly one changed line: `(export (type T ...))`
versus `(type T ...)`. The three-line issue pair is also preserved separately
in `fixtures/issue9-{exported,unexported}.lykn`; its source is the exact
three-line witness in Project08's required `Original issue witness` section.

The pinned native binary compiled each source from the fresh scratch copy with
`lykn compile <source>.lykn -o <target-output>.js` (four compile invocations,
each exit 0). The two strong cases emitted the compiler's warning that type
binding `T` is unused; the original forms emitted no warning. Each produced
JavaScript module was executed by real Deno 2.9.6:

```sh
DENO_DIR=/private/tmp/lykn-11-deno /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config --no-remote --no-npm <target-output>.js
```

All four executions exited 0. The exported and unexported original stdout was
`42`; each stronger stdout was exactly
`[42,["getter-text",29],["a","b"],"guard-fallback"]`. The stronger result
therefore records reverse-installed getters read in declaration order exactly
once, renamed binding values, original issue arithmetic and guard fallback.
The generated module SHA-256 values are:

| Module | SHA-256 |
| --- | --- |
| `issue9-exported.js` | `c3ab12882adebc1bdb3c2fca8321d45816f543dd5084b9cf2251265fc218cc7d` |
| `issue9-unexported.js` | `3679d3c818e0f0ca7332cd744e1a610a1eec7efe891d1b92d7f3a745e8792d33` |
| `adt-exported-fields.js` | `6ee0b3a365b1ec148a4d9e3e8eaa48bb341f702a7e8d91c7c0c7f50cd13fdd1c` |
| `adt-unexported-fields.js` | `79c035fbb6546481fc647311445ec176b9fd6baef3e513c0900a8b6abf13e17a` |

One Lykn-authored comparator is preserved at `fixtures/compare-stdout.lykn`,
compiled by the pinned CLI to `compare-stdout.js` (SHA-256
`e4fdb6a87e4c234afd87d13c8b62805eae94e39fd1aa06369388d178e0f3727c`). It
reads the actual output file, applies JavaScript `String.trim()` to remove
surrounding whitespace, and compares the remaining payload exactly with its
expected-value argument. Deno ran this same
compiled comparator against all four positive output files: four `match`
results, each exit 0. It also compared the exported original against deliberate
wrong expected value `43`; Deno exited 1 with
`expected '43', observed '42'`. This checks the comparator's rejection path
through the same predicate. Captured stdout SHA-256 values are
`084c799cd551dd1d8d5c5f9a5d593b2e931f5e36122ee5c793c1d08a19839cc0` for each
original case and
`3fe3539f19f42282f5242ed9767e019dd098817e7b2951bdca4cb06c9e8148bc` for each
strong case.

The first comparator compile attempt exited 1 because its local binding name
`arguments` is forbidden in strict Lykn source. It was renamed to `cli-args`
and recompiled successfully. The successful compile emitted three unused
binding warnings (`expected`, `actual`, `observed`) even though the generated
JavaScript uses those values; the generated module was inspected and its
positive and negative behavior passed. These warnings are retained, not
silenced. No compiler source or test implementation was changed.

### Same-module #9 pair — public API

The Lykn-authored `fixtures/public-compile.lykn` driver was compiled by the
pinned native CLI (exit 0, generated driver SHA-256
`2f0e05d40dab459e99b13181f9d00ae9be8d9df587981da813371779771ae33a`). It
imports `lykn` from
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc07-slice01/packages/lang/mod.js`,
the selected source pin's public API; that module defines
`lykn(source, { strict = true } = {})` and returns the compiled module string.
The driver calls `lykn(source)` and writes that returned string to each
requested `target/` path. It was run with Deno 2.9.6 against the package's
`deno.json`, `--cached-only --no-remote`, exact scratch-input read permission
and output-directory write permission. Each of four calls exited 0. Driver
compilation reported two unused-binding warnings (`compiled`, `output-path`)
although the generated JavaScript uses both; these are preserved as reported.

Each returned module then executed under the same real Deno runtime, all four
with exit 0 and exact stdout matching the native route: `42` for both original
forms and
`[42,["getter-text",29],["a","b"],"guard-fallback"]` for both stronger
forms. The same Lykn-compiled comparator from the native pair section checked
each public output file (four `match`, exit 0) and checked deliberate expected
value `43` against exported original output (expected exit 1, observed `42`).
Public generated module SHA-256 values:

| Module | SHA-256 |
| --- | --- |
| `issue9-exported.js` | `bc144027a50ffa58becf16fb49fe8f734ab43ddc3d7bf3c428e3cf1313c2a60a` |
| `issue9-unexported.js` | `17aff44d684bc945fa10a635b65a9ec5c0ce5a3d4a1114f14c433d4ff595d3a4` |
| `adt-exported-fields.js` | `853fac71088018292d75ffa8391d0fa8ee72bd3a7791419ecfe6f9796aba8e9c` |
| `adt-unexported-fields.js` | `b9e3b0137d698494f63020ff641ae616e4cf0686864b17f289d18a1a5ea9f28d` |

Public output hashes match their native counterparts exactly: the original
stdout hashes are `084c799cd551dd1d8d5c5f9a5d593b2e931f5e36122ee5c793c1d08a19839cc0`;
the stronger stdout hashes are
`3fe3539f19f42282f5242ed9767e019dd098817e7b2951bdca4cb06c9e8148bc`. These
results establish HW-02 at the selected source pin through both compiler
surfaces; they do not establish package or browser delivery.

### Real `lib/htmx` build, dist and fresh consumer

The scratch package home
`/private/tmp/lykn-p09-s01-run.0gtAHP/package` began as a fresh copy of
Arc01 Slice02's committed fixture sources under
`project09-htmx-port/arc01-compatibility-baseline/slice02-reference-and-feasibility/artifacts/fixtures/`.
No prior generated output was copied. Only generated bytes beneath the new
scratch home's `target/` were used. `lib/htmx` retained its original root,
`./sse` entry and sibling helper. The new `adt-owner.lykn` contains an inline
exported typed `T`/`E`, owner-local `f` and guarded `inspect` matches, and an
ordinary zero-argument `adt-witness` function. Root exposes that function and
the original root sentinel. The consumer exercises root-only, root+SSE and
no-entrypoint controls; `browser.lykn` imports the staged ordinary root
function.

The first real `lykn build` attempt exited 1 at
`fixture/adt-server.lykn:8:1`, `unterminated list`; the compiler had already
partially emitted `target/lykn/build/htmx-feasibility/`. The nested Lykn route
forms were simplified, and I cleared only the owned scratch `target/lykn`
before retrying. A second issue was found by inspecting the generated server:
its artifact source initially hard-coded the scratch parent instead of the
package root. The authored Lykn server was changed to take that root from
`Deno.args`, followed by another clean build/dist pass. Final fixture commands,
from the scratch package root, both exited 0 with no warnings:

```sh
lykn build
lykn dist
```

Both passes reported `@fixture/htmx-feasibility` and
`@fixture/htmx-fixture` built/staged successfully. The scratch package source
contains no compiler edits. The compiler-generated/staged `lib/htmx` paths are
`mod.js`, `adt-owner.js`, `helper.js`, `sse.js` and same-basename `.d.ts`
files. The generated declarations are small forwarding shims:
`mod.d.ts` re-exports `./mod.js`, `adt-owner.d.ts` re-exports
`./adt-owner.js`, and similarly for helper and SSE. The package's generated
`deno.json` maps `.` to `./mod.js` and `./sse` to `./sse.js`; generated
`package.json` maps `main` to `./mod.js` and has no `types` field. These are
declaration-path observations, not a proof of useful typed signatures or a
declaration typecheck. Runtime consumers use actual staged JavaScript.

The fresh consumer was made at `target/consumer/`: the final staged package
directory was copied there, and its config was copied from Arc01's
`consumer/deno.json`. `diff -qr target/lykn/dist/htmx-feasibility
target/consumer/packages/htmx-feasibility` exited 0. Native compilation of
the three consumer sources used `lykn compile consumer/<case>.lykn -o
target/consumer/out/<case>.js`, each exit 0. Each was then run under Deno
2.9.6 with the fresh consumer config and `--no-npm --no-remote`, each exit 0:

| Consumer | Exact stdout | Resolved graph observation |
| --- | --- | --- |
| `none` | `no-entrypoint-imported` | 1 module total: consumer only; no package import |
| `core` | `core-consumer:root:sibling-helper-retained:[42,["getter-text",29],["a","b"],"guard-fallback"]` | 4 total: consumer plus staged root, helper and ADT owner; excludes SSE |
| `both` | `both-consumer:root:sibling-helper-retained:sse:sibling-helper-retained:[42,["getter-text",29],["a","b"],"guard-fallback"]` | 5 total: consumer plus staged root, helper, ADT owner and opt-in SSE |

The graph receipts are real `deno info --json --config target/consumer/deno.json
--no-npm --no-remote target/consumer/out/<case>.js` output, saved under
`target/consumer/graphs/`; they identify the consumed root module as the copied
staged file at `target/consumer/packages/htmx-feasibility/mod.js`. This proves
the root and opt-in SSE controls remain separately selectable through actual
`lykn dist` bytes. The graph includes owner-local matching only; it makes no
imported-constructor match claim.

The owner source itself was compiled both ways. Native
`lykn compile lib/htmx/adt-owner.lykn -o target/native/adt-owner.js` exited 0;
the Lykn public driver called `lykn(source)` on the same owner source and
wrote `target/public/adt-owner.js` (Deno exit 0). Separate native-compiled and
public-API-compiled consumer modules imported those respective outputs and
called `adt-witness`; both Deno runs exited 0 with the exact strong result.
The same real Lykn comparator returned `match`/exit 0 for both owner outputs.
Native, public and final staged owner module hashes respectively are
`d61d3d265dbb63e5256197b3c8732803dc5ef1f60a0c60b36e587ea4a6857ba8`,
`2282282817d3d764520ed3e84a9885a82224844f479cc0e1d50fbb365d60ba58`, and
`d61d3d265dbb63e5256197b3c8732803dc5ef1f60a0c60b36e587ea4a6857ba8`.
Native and public owner-consumer stdout hashes are both
`3fe3539f19f42282f5242ed9767e019dd098817e7b2951bdca4cb06c9e8148bc`.

Selected consumed staged-file SHA-256 values:

| Staged file | SHA-256 |
| --- | --- |
| `mod.js` | `a9c6e9a0f61bbdd9a35264c9f71edabfefd7d6381071f3b039a411666ed54b58` |
| `adt-owner.js` | `d61d3d265dbb63e5256197b3c8732803dc5ef1f60a0c60b36e587ea4a6857ba8` |
| `helper.js` | `ac4d712dccb40cfe855bafc407ee350093004cfd4eeaf57fd835b0c026c11631` |
| `sse.js` | `80ad72fbc3c895c09b26b5d2a85dc346e4a4c024f74eff4e9029aa8c03a5e035` |
| `mod.d.ts` | `755e65991e775b4ff78314c7a977e792a19ee53f4d412c90c6a798825443171d` |
| `adt-owner.d.ts` | `ae2ba0c43846b312e76a9622012d11530eaed542ac4a60b4e24f3020ebe3e0e3` |

### Public API dependency provenance

At the selected source pin, `packages/lang/deno.json` maps `astring` to
`npm:astring@^1.9.0`; its checked-in `deno.lock` resolves `astring` to 1.9.0.
The actual `deno info --json --config packages/lang/deno.json --no-remote
packages/lang/mod.js` graph reports npm package `astring@1.9.0` from
`/private/tmp/lykn-11-deno/npm/registry.npmjs.org/astring/1.9.0`. Public driver
execution used that real cache with `--cached-only --no-remote`; no remote
fetch was needed. The emitted dependency graph was overlarge for full inline
display, so the relevant `npmPackages` projection was inspected separately.

### Browser ESM and classic delivery

The consumer Lykn client was compiled with the native CLI to
`target/consumer/out/adt-witness-browser.js`; its import resolves from the
fresh copied package and calls only `adt-witness`. `deno info --json` for this
entry lists the copied staged root, helper and owner and excludes SSE. The real
Deno 2.9.6 bundler used an isolated `DENO_DIR` seeded with the real Arc01
esbuild 0.25.5 executable (SHA-256
`58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`):

```sh
deno bundle --config target/consumer/deno.json --platform browser --format esm --no-npm --no-remote -o target/consumer/adt-witness.esm.js target/consumer/out/adt-witness-browser.js
deno bundle --config target/consumer/deno.json --platform browser --format iife --no-npm --no-remote -o target/consumer/adt-witness.classic.js target/consumer/out/adt-witness-browser.js
```

Both commands exited 0, each reported `Bundled 4 modules`, and both emitted
Deno's `deno bundle is experimental and subject to changes` warning. ESM
bundle SHA-256 is
`3a400193d8e2c04c1c9c3dda961c4644add01f9a41e764e2fbc9622f4a72a707`; classic
IIFE SHA-256 is
`6e0a9ea2f0f70d9875d9e04d3a7dd700d3af020aa8215712535cbe30b3ae10f8`.

The Lykn-authored `fixture/adt-server.lykn` was compiled by the real `lykn
build` to `target/lykn/build/htmx-fixture/adt-server.js`. Its Deno server is
limited to loopback `127.0.0.1:8115` and reads only the two generated bundle
files. The first sandboxed server start exited 1 with `PermissionDenied` while
binding loopback despite Deno's narrow `--allow-net=127.0.0.1:8115`; the task
explicitly authorizes this temporary local browser witness, so the same command
was retried through the managed escalation and started successfully. This
server is not an external service. It reports PID 12082 and exec session
84638. Health returned `ready`; both served JavaScript endpoints returned
HTTP 200 with `text/javascript; charset=utf-8`. Curl hashes of the exact
served bytes equal the generated bundle hashes above.

The independent root browser receipt reports fresh ChatGPT in-app browser
navigation to `http://127.0.0.1:8115/adt-esm` and
`http://127.0.0.1:8115/adt-classic`. The ESM page showed heading `Lykn ADT ESM
witness` and `#adt-result` text
`[42,["getter-text",29],["a","b"],"guard-fallback"]`; the classic page
showed heading `Lykn ADT classic witness` and the same exact result. Root
reports actual tab navigations without script injection or alternate-browser
substitution, and independently curl-hashed both served bundles to the exact
values above. This is the independent in-app observation required by HW-04;
the evidence is attributed to root's browser context, not the CC's Deno run.

The browser witness proves only that actual ESM and classic bundles from the
staged package execute the owner-local ADT operation and render its result. It
does not establish complete htmx implementation parity, imported ADT matching,
or a product-path ADT decision. The server remains running for the fresh slice
reviewer until CDC releases it.

## Remaining gates and handoff

The source worktree remains at the pinned clean source commit; no compiler or
test source was changed, so source `make check` was not run. HW-01 through HW-04
have evidence for proposed review (HW-04 includes root's independent browser
receipt). HW-05, the full-slice independent evidence replay, discrepancy and
scope walk, ledger disposition, and CDC close/bubble-up remain pending. Package
declaration *paths* were observed, but their shim contents do not prove useful
type declarations. Generated outputs and intermediate stdout/graph receipts
remain in `/private/tmp/lykn-p09-s01-run.0gtAHP/target/` and the package's
`/private/tmp/lykn-p09-s01-run.0gtAHP/package/target/`; authored source
fixtures and the durable record are in this `artifacts/` directory.

## CDC metadata reconciliation after CC handoff

CDC independently ran `shasum -a 256` against the actual staged `mod.d.ts`,
`adt-owner.d.ts`, `adt-owner.js` and `helper.js` in the scratch package root.
Exit 0 confirmed three rows and found a transcription error in the fourth:
the original `adt-owner.d.ts` row incorrectly ended with the owner JavaScript
hash's suffix, recording
`ae2ba0c43846b312e76a9622012d11530eaed542ac4a60b36e587ea4a6857ba8`.
Its actual observed hash is
`ae2ba0c43846b312e76a9622012d11530eaed542ac4a60b4e24f3020ebe3e0e3`,
now corrected above. No source or generated artifact was changed. The fresh
reviewer must independently check this metadata correction. The output-home
summary now also names the package's own `target/`; the detailed package
commands already identified that home. These corrections do not upgrade the
CC's attestation to independent whole-slice acceptance.

Direct inspection also distinguishes build output from dist output:
`target/lykn/build/htmx-feasibility/adt-owner.d.ts` declares `T` with named
`a: string` and `b: number` fields, constructor `E(a, b): T`, and
`adtWitness(): string`. The corresponding staged declaration is the forwarding
shim described above. Presence of the substantive build declaration does not
establish that a typed staged consumer works. The independent reviewer observed
the same build/dist distinction.

After independently recreating byte-identical ESM/classic bundles and checking
their actual HTTP responses, the reviewer released the live server. CDC
confirmed PID 12082 was the exact Deno command recorded above, then ran
`kill 12082` (exit 0). A subsequent scoped `curl` of `/health` exited 7 with
connection refused, confirming the temporary listener had stopped. Earlier
"server remains running" statements describe the CC handoff state; it is now
stopped. No generated artifacts were removed.
