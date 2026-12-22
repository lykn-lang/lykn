# Independent ordinary late-alias review

Reviewer: Sol 6.1 High CDC `/root/alias_cdc`, independent of both CC contexts.
Assigned source: detached `lang/.worktrees/p03-s03-alias-cdc` at
`ade5f1bc4934341a5908d7377d5fb80723dd462e`.
Scope: iteration 07 native and subsequently assigned Public/browser review.
Only supplied candidate patches are applied to product sources; reviewer-owned
helpers, generated output and observations stay in ignored `target/alias-review`.
No commits or planning edits were performed.

## Current disposition

Verdict: **accept the bounded iteration 07 native and shared repair** at exact
patch `d7044c1ccc063a64ab4b06999ab72cb943d237f43e1defba0f92de58f2221ed0`.
No blocking finding remains in the final reviewed candidate. The concerns below
describe retained intermediate failures and their corrections; they are not
unresolved findings at this final source state.
The coordinator owns public browser size, the larger retained matrices,
full `make check`, planning, commits, promotion and slice acceptance.

## Reproducible method

All authored research helpers are surface Lykn. The `.mjs` files are native
compiler output. No Python, Node, Ruby or substitute research logic was run.

From this source checkout, before applying the supplied patch:

```sh
cargo build -p lykn-cli
mkdir -p target/alias-review/inputs target/alias-review/emitted
cp target/debug/lykn target/alias-review/before-lykn
target/debug/lykn build
target/debug/lykn compile target/alias-review/replay.lykn -o target/alias-review/replay.mjs
deno run --no-config --cached-only --allow-read=target/alias-review --allow-write=target/alias-review --allow-run target/alias-review/replay.mjs before
target/debug/lykn compile target/alias-review/replay-public.lykn -o target/alias-review/replay-public.mjs
deno run --config project.json --cached-only --allow-read=target/alias-review --allow-write=target/alias-review --allow-run target/alias-review/replay-public.mjs before
```

The copied inputs `direct.lykn` and `direct-pure.lykn` are the coordinator's
exact statement-position call witnesses. `shallow.lykn` is the prior independent
`late-alias-child.lykn`. All other inputs are authored by the portable
`replay.lykn` helper from source strings.

After applying the supplied candidate:

```sh
cargo build -p lykn-cli
cargo test -p lykn-lang analysis::parametric_construction::tests -- --nocapture
deno run --no-config --cached-only --allow-read=target/alias-review --allow-write=target/alias-review --allow-run target/alias-review/replay.mjs after
target/debug/lykn compile target/alias-review/summarize.lykn -o target/alias-review/summarize.mjs
deno run --no-config --cached-only --allow-read=target/alias-review --allow-write=target/alias-review target/alias-review/summarize.mjs after
target/debug/lykn compile target/alias-review/scope-probes.lykn -o target/alias-review/scope-probes.mjs
deno run --no-config --cached-only --allow-read=target/alias-review --allow-write=target/alias-review --allow-run target/alias-review/scope-probes.mjs
git diff --check
```

The main driver reports 20 independent fixtures × two producer selections ×
native check, checked emit and stripped emit = 120 observations per phase.
Every admitted emission executes in its own Deno process. Exact stdout or
expected runtime primitive-boundary error is verified by `summarize.lykn`.
Baseline runs use the retained baseline executable; candidate runs use the
freshly rebuilt executable. The source path and runtime command are preserved
in observations. Public/browser are real freshly built compiler modules,
checked-only APIs, executed under Deno; these are not live DOM/UI observations.

## Baseline

Baseline binary SHA256:
`446ada31e4b481a5d40caa109a488a067de01292c320c2441d5de7d789c0523a`.

Ordinary late numeric, shallow, alias-chain, guard-use, body-prefix and
fresh-name-to-stale-alias paths all admit stale applied `Option<number>` use.
The numeric calls fail their return check in checked output and print
`changed` stripped. The shallow literal reader demonstrates typed-boundary
admission rather than a wrong return value. The nested applied
Envelope→Crate→Option path admits under both producer selections and shows
the same checked-return/stripped-string discrepancy.

No-mutation aliases, seeded direct call, no-mutation chain and pure false
guard accept and print `7`. The genuine host plain tagged object and a copied
outer value take the explicit fallback. Dynamic child reads print `changed`.
Frozen own-scalar reads print `11`; the ordinary unproved primitive control
also stays on its existing dynamic boundary. Whole-wrapper reuse already
rejects under both selections.

Primitive nested match behavior is recorded separately from applied arguments:
ordinary nested constructor and both separately nested matches admit,
checked execution rejects a string at `useNumber`, stripped prints `changed`.
The selected frozen nested constructor already rejects. These are retained
controls, not claims that this iteration repairs the primitive boundary.

## Native preview candidate

Patch: `native-candidate.patch`, SHA256
`88c195045c0f538bcffd8d58bea97faa423eaf589a83286cbcc3ab030d5457c8`.
Only tracked source file:
`crates/lykn-lang/src/analysis/parametric_construction.rs`, SHA256
`d41a93feb27c99aa560eb4f08e857131588263f17251043d8347466a71b1dac1`.
Rebuilt candidate binary SHA256:
`5a59610df21f4d3004d8044a58595620d3afae33cfe303aa6cedf358ffbd78e9`.

I read the exact diff and followed `infer_match`, `infer_expr`, initializer
checking and direct-call checking. The helper visits unproved arm guards and
bodies without manufacturing an applied subject. It removes pattern-bound
names from incoming proofs, resets each arm's lexical facts and retains only
facts surviving a guard effect. That corrects the old path that either skipped
the actual use or visited a body without respecting its pattern scope.
Direct-call checks retain the existing applied argument proof requirement.
The patch changes analysis only; no syntax or representation changes occur.

The focused Rust suite passed **38/38**, zero failed or ignored.
`git diff --check` passed. The main candidate has 63 admitted observations and
42 actual emitted-program executions. `after-summary.json` identifies exactly
three remaining oracle mismatches, all for ordinary fresh `let` shadowing.
All stale applied-use fixtures now reject with the expected evidence diagnostic;
no-mutation, fallback, dynamic primitive and frozen scalar controls retain
their expected results.

### Scope concern

`inputs/stale-shadowed-fresh.lykn` constructs a fresh checked `Option:Some 23`
after the callback. It matches the stale wrapper, then shadows the pattern's
`child` inside `(let (child fresh) (read-child child))`.

Ordinary baseline strict check and both emissions accept; checked and stripped
executions print `23`. Native preview rejects all three at the argument to
`read-child`, claiming no checked construction evidence for `Option<number>`.
This is a changed ordinary behavior. The frozen baseline already rejects this
same `let` route, so it does not prove a new frozen regression.

The supplemental `scope-probes.lykn` records 36 observations across baseline
and candidate. Replacing the scoped `let` with
`(do (bind child fresh) (read-child child))` accepts under both selections
before and after, printing `23`. A primitive `let` shadow retains ordinary
acceptance and its pre-existing frozen rejection. These results localize the
question to scoped applied aliases; they do not support claiming all shadowing
is broken. The coordinator was notified before any acceptance decision.

## Public/browser baseline

`before-public-observations.json` contains 24 observations: six inputs ×
two producer selections × strict Public/browser. The four primary inputs are:

| Input | Baseline result, all four combinations |
| --- | --- |
| Exact `direct.lykn` | Compiles; runtime numeric return check throws on string |
| Exact `direct-pure.lykn` | Compiles; runtime prints `7` |
| Prior shallow witness | Compiles; runtime prints `7` |
| Host plain tagged dynamic fallback | Compiles; runtime prints `fallback` |

The two supplemental copied and dynamic-read inputs include the shared native
prelude's bound seed call and hit an existing Public opaque-return/evidence
restriction. Their rejected compiles are retained as limitations, not positive
control evidence. They do not weaken the genuine dynamic fallback control.

## Retained harness attempts

`before-initial-observations.json` preserves the first harness run. Its host
fallback included an irrelevant unseeded numeric reader; that declaration was
removed from the final host fallback source. Initial shadow exploration placed
a generic constructor inside a `let` or nested `do` declaration and hit the
existing direct checked-bind restriction. The final scope witness constructs
the fresh value in a top-level checked bind, then aliases that value in `let`.
No product change was made to work around a harness failure.

Native helper compilation reports unused-binding warnings for values used
inside `for-of`; actual observation counts establish their execution. Warnings
are retained in command output and are not counted as compiler failures.

## Final candidate and independent verdict

Exact applied patch: `audit-final.patch`, SHA256
`d7044c1ccc063a64ab4b06999ab72cb943d237f43e1defba0f92de58f2221ed0`.
`git diff` saved as `audit-actual.patch` hashes identically, establishing the
reviewed working diff matches the supplied patch exactly. Five tracked files
are changed: native parametric analysis, shared expander, its embedded mirror,
and the two focused parametric callable/construction test files.

Final source SHA256:

- Native analysis: `889dd71c505f4c5944c6b2b4ee5e78f2364122a9e792206ee46c8f1869d0adcc`.
- Shared expander and byte-identical embedded mirror:
  `a51a411403ff599cd4ece58e8e111c55c7c294bf3facdd15f11e0667941bc106`.
- Rebuilt native executable:
  `b5e8358724a62c0b85228bae73a976f0add1f34265ef7d26aaff05192797bc42`.

Environment: Rust 1.97.0, Deno 2.9.6, V8 15.0.245.2-rusty,
aarch64-apple-darwin. The final native executable was rebuilt after the embedded
expander changed. The real workspace packages were rebuilt with this executable
before the final Public/browser executions and product tests.

The final Rust change parses scoped and grouped bindings through the native
classifier, removes shadowed proofs after evaluating each initializer in its
incoming scope, and restores surrounding facts on leaving `let`. It checks
uses inside `let` without introducing proof for the whole `let` result; the
existing bounded result-construction contract therefore remains intact.
The unproved-arm helper checks guards and ordered bodies while withholding
applied payload evidence. Nested and grouped aliases cannot inherit a proof
merely because a runtime binding reuses a previously checked name.

The shared change records names whose applied proofs were lost at a clearing
effect. A later ordinary alias carries that lost origin; both an earlier alias
and the original subject are checked too. Per-environment unproved binding
provenance is copied with fact environments, propagated through local aliases
and cleared on a valid shadow. This makes separately nested matches check their
actual applied uses without treating every genuinely dynamic match as a proved
applied match. The new classifier-backed local-binding parser handles grouped,
typed and sequential bindings instead of assuming fixed untyped pairs.

The shadowed `Reflect` test now requires the unproved applied argument to
reject statically. Its separate dynamic read still executes and prints
`changed`. That strengthens the typed-use assertion and preserves the dynamic
control; it does not count a return-assertion failure as static soundness.
Source syntax, producer representation and the primitive dynamic boundary are
unchanged.

Final executions and machine-checked results:

| Evidence | Result |
| --- | --- |
| `audit-final-native-focused-tests.log` | 39 native parametric tests passed, zero failed or ignored |
| `audit-final-js-focused-tests.log` | 27 focused Public/browser tests passed, zero failed |
| `audit-final-native-matrix.log`, `after-observations.json`, `after-summary.json` | 120/120 oracles; 69 admissions, 51 rejections, 46 actual emitted-program executions |
| `audit-final-binding-shape-matrix.log`, `binding-shape-observations.json` | 100/100 oracles; 36 admissions, 64 rejections, 28 actual emitted-program executions |
| `audit-final-alias-order-matrix.log`, `alias-order-observations.json` | 16/16 stale early/direct/re-alias cases reject at the typed argument |
| `audit-final-public-matrix.log`, `after-public-observations.json` | 24/24 expected dispositions; eight actual positive runtime executions |
| `audit-final-exact-and-scope-matrix.log`, `scope-observations.json`, `scope-summary.json` | 48/48 baseline/final exact numeric and scope observations |
| `git diff --check` | Pass |

The 260 primary final observations include 82 actual runtime executions. The
48-row exact/scope comparison is a separate baseline/final supplement and is
not used to inflate that primary denominator. `summarize.lykn`,
`summarize-extra.lykn` and `summarize-scope.lykn` enforce denominators, positive
runtime outputs and expected rejection dispositions. The core baseline fails
the final repair oracles in exactly 24 rows, demonstrating that the validator
distinguishes the original gap from the repaired result.

The exact original `late-alias-return.lykn` is copied unchanged to
`inputs/original-late-alias-return.lykn`. Its ordinary baseline admits all
three native modes, throws on the numeric return when checked and prints
`changed` stripped. The exact final candidate rejects it in check and both
emission modes under both producer selections. This is independently executed
evidence, not reliance on the coordinator's original report.

Final binding-shape coverage includes typed aliases, a stale alias in the second
grouped-bind pair, the valid reversed binding, nested local scope boundaries,
and separately nested applied matches. A stale nested applied argument rejects
on native check, checked and stripped emission, Public and browser under both
producer selections. Its no-mutation counterpart accepts and prints `7`; its
actual dynamic field read accepts and prints `changed` across those same routes.

The four Public/browser `typed-let-fresh` rows retain the existing unsupported
nested applied-annotation diagnostic, `bind grouped form has an incomplete
name/value pair`. I independently verified the exact same input against a
baseline build tree with only the changed expander restored byte for byte from
`ade5f1bc`; `typed-let-baseline-observations.json` records the same four
rejections. No support expansion is required or claimed. Native typed scoped
aliases accept and execute `23`. All supported fresh grouped forms execute
`23` on native, Public and browser. The genuinely dynamic fallback and the
separate primitive-boundary controls retain their established behavior.

### Intermediate findings retained

- Native preview `88c19504` closed the stale use but introduced the ordinary
  fresh `let` regression. `native-preview-observations.json` and the first
  scope logs retain it. The classifier-backed scoped correction restores the
  valid ordinary form and also fixes its previously rejected frozen counterpart.
- The scoped draft missed later grouped-bind pairs. The stale second pair
  compiled on native/Public/browser and failed its numeric return at runtime;
  ordinary native stripped output printed `changed`. The valid reversed pair
  was rejected. Initial binding-shape logs and observations retain this failure.
  A first frozen stripped direct invocation used unsupported `-o`; its CLI
  refusal is preserved in `grouped-stripped-frozen-compile.log`, not counted as
  a proof of language rejection. The portable final driver uses supported
  stdout compilation and confirms both frozen emission modes now reject the
  actual stale typed use.
- The second JS draft gated checking on a *new* post-effect alias and missed
  an early alias and direct stale subject. `alias-order-draft-matrix.log`
  records eight admitted Public/browser/profile combinations, all with runtime
  return failures. The lost-name gate fixes both while retaining re-alias checks.
- Draft `82d3387d` missed a separate nested match because the inner unproved
  binder was present in the environment with a null fact. All four shared
  route/profile combinations admitted the stale applied argument and threw at
  runtime. `draft-82d3387-binding-observations.json` and its extra-summary log
  retain exactly these four negative-control failures. Explicit per-environment
  unproved binding provenance and copied environments fix the nested route;
  the final extended validator has zero failures.

All these findings were sent promptly to the coordinator, repaired by the
assigned CCs and independently re-executed here. The reviewer did not implement
product fixes. No broad slice closure, Book, promotion, publication, full
`make check` or browser-size verdict is claimed by this bounded acceptance.

### Archive and replay

Archive all `.lykn`, `.md`, `.json`, `.log` and `.patch` files in this directory,
plus `inputs/`. The large `before-lykn`, generated `.mjs`/`emitted/` files and
baseline package copy may be omitted if the archive documents rebuilding from
the pinned baseline and candidate. Their source identities and raw runtime
observations are retained above. Every helper assumes invocation from the
source checkout root and writes only below `target/alias-review`.

The final extra replay uses the earlier commands with the final patch applied,
plus:

```sh
target/debug/lykn compile target/alias-review/binding-shape-probes.lykn -o target/alias-review/binding-shape-probes.mjs
target/debug/lykn compile target/alias-review/alias-order-probes.lykn -o target/alias-review/alias-order-probes.mjs
target/debug/lykn compile target/alias-review/summarize-extra.lykn -o target/alias-review/summarize-extra.mjs
target/debug/lykn compile target/alias-review/summarize-scope.lykn -o target/alias-review/summarize-scope.mjs
deno run --config project.json --cached-only --allow-read=target/alias-review --allow-write=target/alias-review --allow-run target/alias-review/binding-shape-probes.mjs
deno run --config project.json --cached-only --allow-read=target/alias-review --allow-write=target/alias-review --allow-run target/alias-review/alias-order-probes.mjs
deno run --no-config --cached-only --allow-read=target/alias-review --allow-write=target/alias-review target/alias-review/summarize-extra.mjs
deno run --no-config --cached-only --allow-read=target/alias-review --allow-write=target/alias-review target/alias-review/summarize-scope.mjs
deno test --config project.json -A test/forms/parametric-type-callable.test.js test/forms/parametric-type-construction.test.js
```
