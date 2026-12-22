# Independent native wrapper review

Reviewer: Sol 6.1 High CDC context `/root/wrapper_cdc`, independent of CC.
Assigned source: detached `lang/.worktrees/p03-s03-wrapper-cdc` at `725bccc4`.
Scope: iteration 06 native proof repair only. Product/planning untouched by reviewer.
Verdict: **accept the named frozen-wrapper repair** at the exact candidate below.
No blocking defect was found in the reviewed frozen-wrapper change. This is a
bounded native compiler verdict; combined gates, Book, promotion and slice
closure remain the coordinator's separate obligations. The ordinary writable
gap described below remains open and is not included in this acceptance.

## Method and baseline

`verify.lykn` authors fixtures and runs the actual native CLI for strict `check`,
checked emission and `--strip-assertions` emission, with ordinary and exact
`Crate` selected frozen profiles. Every accepted emission executes independently
with Deno. Public `lykn` strict compilation is a checked control; its API has no
assertion-stripping option. No handwritten JS, Node, Python or substitute
research helper was authored. Native-generated `.mjs` files are generated output.

Commands from this worktree:

```sh
cargo build -p lykn-cli
target/debug/lykn build
target/debug/lykn compile target/wrapper-review/verify.lykn -o target/wrapper-review/verify.mjs
deno run --config project.json --allow-read --allow-write=target/wrapper-review --allow-run target/wrapper-review/verify.mjs before
target/debug/lykn compile target/wrapper-review/summarize.lykn -o target/wrapper-review/summarize.mjs
deno run --no-config --allow-read=target/wrapper-review --allow-write=target/wrapper-review target/wrapper-review/summarize.mjs before
```

Environment: Rust 1.97.0, Deno 2.9.6, V8 15.0.245.2-rusty, aarch64-apple-darwin.
Baseline binary SHA256: `f3e39370495c45be9a4990f925d31f892deeb4880ba576af5ab83e618f5e0fe3`.
A baseline binary copy is saved as `before-lykn` (coordinator may omit the large
binary when archiving).

Fourteen final fixtures cover saved guard, resident child alias, direct and
aliased Reflect child writes, wrapper reuse and wrapper alias reuse after a
failed mutating guard, later-argument effect, no-effect wrapper/argument controls,
unaffected valid nested read, captured nested primitive, frozen own scalar,
ordinary own-scalar read and captured own scalar. This yields 112 observations:
28 native checks, 56 native emissions, and 28 Public compiles.

Baseline native saved-guard accepts only under frozen selection; checked runtime
throws `readNumber: return value expected number, got string`, stripped prints
`changed`. Resident-alias accepts stale evidence under both profiles with the
same checked/stripped mismatch. Both wrapper reuse fixtures accept stale typed
wrapper arguments under both profiles; later-argument accepts only frozen.
Direct and aliased Reflect writes already reject under both profiles.

Every native positive accepts and prints `7` in both emission modes. The ordinary
fresh reread after opaque own-scalar mutation rejects, while its frozen variant
accepts and prints `7`. Captured own and nested primitive cases accept natively
under both profiles. Public saved, resident, direct, alias, wrapper-reuse and
later-effect cases reject; unaffected nested, captured nested primitive,
no-effect scalar and frozen-scalar are valid Public controls. Public shallow
`take-crate` return positives and captured-own-scalar hit existing opaque-return
or evidence restrictions; they are recorded as limitations rather than positive
control evidence.

## Retained harness impediments

- First execution could not resolve `lang/mod.js` because the generated package
  tree was absent; `target/debug/lykn build` supplied the real workspace packages.
- Initial Public runs incorrectly supplied unsupported `stripAssertions` in API
  options, causing frozen profile option rejection. The final driver uses the
  actual checked Public API only. Initial JSON remains as
  `before-initial-harness-observations.json`.
- The first captured nested primitive fixture included an unused `read-number`
  whose applied formal was unproved; removing that irrelevant reader made the
  actual captured primitive control accept. Initial wrapper fixtures declared
  their local typed function after values, discarding facts before the intended
  boundary. The final fixtures declare typed consumers before value creation
  and include no-effect typed-call positives. The intermediate JSON remains
  `before-second-harness-observations.json`.
- Native driver compilation warns that `rows`, `native` and `execute` are unused;
  they execute inside `for-of`, as shown by the complete observation denominator.

## Candidate review

Reviewed base: `725bccc4`. Only changed tracked file:
`crates/lykn-lang/src/analysis/parametric_construction.rs` (318 additions,
53 deletions, including four new focused tests). The reviewer first applied
`stage3.patch` after checking its SHA256
`753fee1e247fbebb66473d48027cf58c3e0dbec1cdc636f4d2035329cf30633d`.
The final source differed from stage3 only by the ten-line pure-guard positive
test addition; that exact final file was copied into this detached worktree.

- Final `candidate.patch` SHA256:
  `97732976879f38f47cef2acd8550a3cac523f077ee44ee172c87fe30a12016d7`.
- Final source file SHA256:
  `e3a0f93ad12d4f0290024a6da0c1b50aaa97322447f3cfbe23674e9ea8d139b9`.
- Rebuilt candidate binary SHA256:
  `de58990a7fe8e197d7092a52615b0fdc9f007020fa3d6a84b482fc1fc9244e7a`.

I read the full diff and followed all uses of the old stable-frozen predicate,
fact clearing, alias-origin copying, direct-call argument ordering, match guard
fallthrough and nested projection. `frozen_reference_paths` now instantiates
declared field types, rather than treating primitive type arguments as proof
that all fields are primitive. Its field index follows the ordered generic
field collection in `analysis/local_types.rs`. It conservatively combines
reference positions across cases; projection separately recognizes a selected
frozen own scalar slot even when another case has a reference at that position.

The updated guard continuation retains only facts surviving the guard effect,
which closes ordinary as well as frozen earlier-alias/wrapper reuse in the
proved-match route. Frozen outer identity remains available for case selection
and own scalar projection, while stale child paths prevent whole application
reuse. Plain aliases copy the same stale referent paths; an alias created after
an effect does not refresh child evidence. Later-argument trust now uses the
instantiated field shape. These changes stay in the analysis boundary and do
not change source syntax, constructor representation or Public compiler code.

Independent final executions:

```sh
cargo build -p lykn-cli
cargo test -p lykn-lang analysis::parametric_construction::tests -- --nocapture > target/wrapper-review/candidate-parametric-tests.log 2>&1
deno run --config project.json --allow-read --allow-write=target/wrapper-review --allow-run target/wrapper-review/verify.mjs after > target/wrapper-review/after-matrix.log 2>&1
deno run --no-config --allow-read=target/wrapper-review --allow-write=target/wrapper-review target/wrapper-review/summarize.mjs after
target/debug/lykn compile target/wrapper-review/verify-edges.lykn -o target/wrapper-review/verify-edges.mjs
deno run --no-config --allow-read=target/wrapper-review --allow-write=target/wrapper-review --allow-run target/wrapper-review/verify-edges.mjs > target/wrapper-review/edges-matrix.log 2>&1
git diff --check
```

The exact-final focused Rust run passed **37/37**, with zero failed or ignored.
The earlier stage3-focused run also passed 37/37; the retained log identifies
the final run. No broad gate is claimed here.

The unchanged main driver produced **112/112 matching final oracles**:
28 native strict checks, 56 checked/stripped native emissions and 28 Public
checked compiles. Final totals were 46 accepted and 66 rejected. All 24 baseline
stale-evidence acceptances now reject. All 39 native positive check/emission
observations remain accepted, and every accepted positive emission executes
with the exact output `7\n`. There were 33 final runtime executions: 26 native
and seven Public. `before-summary.json` records 24 baseline oracle mismatches;
`after-summary.json` records zero. Public results are unchanged.

The supplemental `verify-edges.lykn` executed six fixture pairs across both
profiles and all three native modes: **72 observations**, 36 per source state.
It uses the retained baseline binary and rebuilt candidate directly. Earlier
and later wrapper aliases preserve the unaffected count read and print `7` in
both modes. A false pure guard preserves ordinary and frozen wrapper arguments.
An earlier alias of a scalar-only frozen owner keeps its scalar evidence and
prints `7`, while the corresponding ordinary fresh reread still rejects.
The frozen late-alias child case changes from baseline acceptance to candidate
rejection. The `:accept` labels in this exploratory driver are initial
hypotheses, not an automated oracle; settled dispositions are recorded here.

`git diff --check` passed. Final hashes were rechecked after execution and the
only tracked modification is the reviewed candidate file. The coordinator
owns archiving and detached-worktree cleanup.

## Remaining ordinary writable difference

`inputs/late-alias-child.lykn` demonstrates a distinct unchanged ordinary route:
after a standalone opaque mutation removes the outer construction proof, a
new untyped alias and its subsequent unproved match can still pass the child
to a shallow `Option<number>` formal. Both baseline and candidate accept that
ordinary fixture in strict check and both emission modes. In that fixture the
callee returns a literal `7`; this independently establishes the typed-boundary
acceptance, not a wrong-value return from that callee. The same frozen fixture
is rejected by the candidate in all three native modes.

The coordinator separately reported a stronger witness,
`/private/tmp/lykn-s03-wrapper.GhOin5wo/late-alias-return.lykn`: a valid earlier
direct call seeds the applied reader, then the ordinary unproved-match route
prints `changed` when stripped at both baseline and candidate; the frozen
candidate rejects. That stronger wrong-value execution is coordinator-reproduced
evidence, not an execution performed by this reviewer. No claim that the repair
closes every ordinary unproved-match route is made. The coordinator explicitly
dispositioned this as a separate unchanged ordinary gap and asked for acceptance
on the named frozen-wrapper repair only.

The primary resident-alias and wrapper-alias failed-guard cases are different:
they start with an available proved-match subject. Those ordinary and frozen
stale reuses all reject after this repair, as independently reproduced in the
main matrix. This distinction is why the final verdict accepts the frozen
repair while retaining the ordinary unproved-match limitation explicitly.
