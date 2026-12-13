# S08 correction 03 independent resolver review

Separate Sol 6.2 High CDC in Autonomous Mode independently replayed
`f99740b606013ccfc4f8cad69cce55b26dfd297f` on `codex/qualified-adt-core`.
Tree `531126dc642d17ed837e154f1f130a81c438223c`, parent
`3d48ab52f9261772918b95a6f01b7aaa281c8eab`. The clean checkout contained
two committed changes, the private resolver and focused tests, with both
co-author trailers. The accepted writer-origin producer, public routes,
manifest, and embedded code were unchanged.

**Disposition: hold the private resolver checkpoint.** No final PI row or
BS-08 disposition changes. The plan clears the exact opening matrix but the
following executable controls expose unresolved allocation and ownership.

| Finding | Candidate source | Independent observation |
| --- | --- | --- |
| Distinct exact escaped labels retain one decoded physical key | `packages/lang/binding-projection.js:987–1005` | `addendum/escaped-label.lyk` produces raw Deno duplicate label `alpha`. Candidate resolves the exact target but selects `alpha` and the escaped form of `alpha` for the overlapping declarations. The decoded keys are equal. The allocator uses raw string equality to test previous overlapping label declarations. |
| A moved catch initialization reports its old physical spelling | `packages/lang/binding-projection.js:605–627,1010–1021` | In inherited `catch-var-coupled.lyk`, distinct catch and hoisted var IDs b2 and b3 correctly share `someName__lykn0`. The write at `[1,3,2,2,1]` targets b2 but reports `someName`. The record is created before allocation and omitted from the final occurrence update. |
| A destructured var initialization into a simple catch is missing | `packages/lang/binding-projection.js:581–588,608–627` | `catch-followup/catch-var-destructure-write.lyk` prints `7` in the catch and `undefined` outside. The initialized var leaf `[0,3,2,2,1,1]` has no write record, since its immediate AST parent is the array pattern. |
| One initialized var site produces a second write to a shadowed outer catch | `packages/lang/binding-projection.js:590–627` | `catch-followup/nested-catches.lyk` prints inner `7`, outer `11`, then var `undefined`. The same leaf `[0,3,2,2,2,2,1]` has writes to b2 and b1, though only the inner catch b2 receives the assignment. |
| A nested default in a rest binding fails to split parameter and body environments | `packages/lang/binding-projection.js:403–416,447–455` | `edges-f99740b/rest-nested-default.lyk` emits `...[value, readValue = () => value]` and prints `[41,7]`. Its default captures parameter leaf `[0,2,0,1,1]` while its body uses var `[0,3,1]`. The plan collapses both to one binding ID because it stops expression detection at `RestElement`. Plain rest and plain destructuring still need the original shared identity control. |

The simple-catch no-initializer control executes with the default
`undefined` value. Candidate renames catch `item-name` to
`itemName__lykn0` despite no write or interfering use. The no-use
destructured-catch control is different: its raw duplicate is a genuine
grammar error and the candidate correctly plans a split.

The required correction is private. Test overlapping decoded label keys,
record initializer writes once per emitted var binding leaf in its syntax
region, locate the declaration's initializer through the pattern structure,
select the nearest exact catch or actual var binding, and finish the write's
physical key with that binding. Keep all name and role coupling constraints
for the actual declarations and preserve the separate syntactic catch checks.
Detect default and computed parameter expressions inside any admitted rest
binding patterns.

## Reproduced passes

- Opening resolver matrix: 109 of 109 path/role/identity/key assertions.
  The preceding resolver had reproduced 35 failures with those same assertions.
- Nine-case independent addendum: 16 of 17. Named expression ownership,
  same-exact invalidity after an allocator move, sibling vars, function
  hoisting, and grandparent labels pass. The escaped-label failure is above.
- Two extra edge cases: three of four assertions, including a passing label
  preferred-key decoy. The rest-pattern identity failure is above.
- Independent physical lookup: 171 opening ordinary value/write occurrences
  and 31 addendum occurrences agree with their reported exact IDs or foreign
  keys. The initializer-write roles have the separate counterexamples above.
- All 31 retained ordinary raw outputs byte-match correction 02. The archived
  pin produces 50 stable opening observations with identical opt-in writer
  output, per-form normal/opt-in ASTs and unmutated caller input. The raw
  runtime rerun has 37 successes and 12 expected status-1 failures across
  49 modules. The single bare fragment is not submitted as a runtime module.
- Both retained strict Source and fragment outputs are byte-equal to the
  accepted pin. The Source modules execute with `[ 7 ]` and `8`.
  All six workspace JSR namespaces byte-match accepted S11, and private
  `binding-projection.js` receives `Unknown export`.
- Scoped Deno lint and cached-only check exit 0. Focused resolver, origin,
  S11 and product checks pass 104 cases and six steps.
- Full `make check` exits 0, with 1,639 corpus cases, 73 steps, 482 docs,
  Rust workspace tests, Clippy, formatting and cited paths.
- Targeted cold M6 exits 0 with one Rust test, 84 strict Deno cases and six
  steps, and 18 canonical/embedded/materialized byte comparison receipts.
  The existing test asserts cold materialization. The dormant resolver is
  outside the shipped embedded module inventory.
- Separate cited-path check exits 0 for 64 documents and 601 historical
  citations. Bundle check exits 0 at 51,519 gzip bytes under 81,920, with
  historical baseline 27,630 and the existing astring/esbuild warning.

## Reproduction and ownership

The source head was clean before and after the run. No source files, tracked
build outputs, planning files, index, or Git refs were written. The workspace
build updated ignored product files using the assigned lease. The lease was
returned after every process was terminal. Full and cold M6 gates used
separately owned dependency caches and temp locations, seeded from local
Deno caches. Cargo and npm were configured offline. The authored harnesses
are Lykn; no Python or handwritten JavaScript research tooling ran.

Use `REPLAY.md` for the observation and assertion commands and select this
exact candidate with `git archive`. The source check commands were:

```sh
deno lint --config project.json packages/lang/binding-projection.js test/expander/binding-projection.test.js
deno check --cached-only --config project.json packages/lang/binding-projection.js test/expander/binding-projection.test.js
deno test --cached-only --config project.json -A test/expander/binding-projection.test.js test/expander/writer-origins.test.js test/forms/try-catch.test.js test/forms/discard-bindings.test.js test/forms/remaining-discard-bindings.test.js test/forms/protected-host-policy.test.js test/forms/public-generated-names.test.js test/forms/browser-host-reference-compile.test.js test/expander/lexical-regions.test.js
make check
LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR=EVIDENCE cargo test -p lykn-cli --test macro_dependencies m6_embedded_compiler_payload_matches_canonical_and_runs_from_cold_cache -- --exact --nocapture
make check-cited-paths
make bundle-size-check
```

`logs/` records each status and counterexample. The candidate NDJSON includes
original Source paths, actual AST paths and plan dispositions.
`m6-f99740b/` includes its two child commands, statuses, output streams and
all 18 file comparison receipts. The addendum and supplementary raw
execution are scratch-only inputs and never activate the private plan.
