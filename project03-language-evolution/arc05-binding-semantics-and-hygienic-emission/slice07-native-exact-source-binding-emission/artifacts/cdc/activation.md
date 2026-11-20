# Independent S07 activation review at 62229a8c

**HOLD.** Sol 6.2 High, independent CDC in Autonomous Mode. Candidate commit
`62229a8c85aaff332dd7249ebf995747f2976082`, tree `cd8cc2da37e4b01d36218e9e1e301c0db789fd05`,
direct parent `44b158c9ef15be65221cd526d986be915156f138`, source baseline `a170be58`.
Source worktree `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`
was clean at handoff and at return. Source evidence is from git show/diff
at the immutable pins. CC attested focused 17 planner, 7 emitter, 18 host,
11 CLI hygiene and 4 CLI host tests. This held-pin trial independently
executed the discriminators below, with no full or materialized run by CDC.
Root reports the initial full gate stopped at seven Clippy findings and
the separate test invocation was interrupted. Those attempts remain CC evidence.

## Reproduction

After exclusive transfer, I copied the checkout’s release CLI from the
completed release stage of CC's held-pin make check to this directory.
SHA-256 for `lykn-62229` is
`ddf714a1b3d982d28c13f15a7d31135879b32f0b09b9cd28aa55fcea0c3ee6df`.
The working directory for the following direct commands was
`/private/tmp/lykn-s07-cdc-62229.nrlJ6m`. Files in this directory retain
the exact source bytes, emitted outputs, and separate process streams.

For each source in the table and its named supporting module, ran
`./lykn-62229 compile NAME.lykn -o NAME.mjs > NAME.compile.stdout 2> NAME.compile.stderr`.
Only `escaped-host-pre` used `--strip-assertions` after the output
argument. Also ran `./lykn-62229 check escaped-host-pre.lykn >
escaped-host-pre.check.stdout 2> escaped-host-pre.check.stderr`.
For each runtime row ran `deno run --no-config --no-remote --cached-only
--no-npm --deny-net --no-prompt NAME.mjs > NAME.run.stdout 2> NAME.run.stderr`.
No shell pipeline substituted a process status. The raw export provider was
recompiled after replacing its first Surface inline export with a true kernel
inline export. The original non-splicing Surface control is retained separately.

| Case source and supporting files | Compiler exit | Runtime exit and observed streams | Required outcome |
| --- | --- | --- | --- |
| plain-index.lykn | 0 | 0, `[1,7]\n`, empty stderr | `[1,41]\n` |
| keyword-index.lykn | 0 | 0, `[1,7,7]\n`, empty stderr | `[1,41,41]\n` for bare and call keyword steps |
| shorthand.lykn | 0 | 0, `99 undefined {"someName__lyknName0":41}\n`, empty stderr | `99 41 {"someName":41}\n` |
| import-shorthand.lykn and provider.lykn | Both 0 | 1, empty stdout, SyntaxError for missing `someName__lyknName0` | `99 41\n`, remote key `someName` |
| export-index-raw-consumer.lykn and export-index-raw.lykn | Both 0 | 1, empty stdout, SyntaxError for missing `otherName` | `41 17\n`, both stable API names |
| for-var.lykn | 0 | 0, `0\n`, empty stderr | `41\n` |
| catch-var.lykn | 0 | 0, `7 41\nnumber\n`, empty stderr | `2 41\nundefined\n` |
| escaped-host-pre.lykn | Check 1, stripped compile 1 | No JS artifact. Check and compile report line 2 column 51, protected slot Reflect.apply | Check accepts and stripped compile emits |
| default-export.lykn | 0 | 1, empty stdout, ReferenceError for unbound `someName` | `41\n` from the named default declaration |
| export-index-consumer.lykn and export-index.lykn | Both 0 | 0, `41 17\n`, empty stderr | Same. Surface bind export is lifted to a declaration and names list before the planner |

## Runtime-confirmed source findings

1. **NI-04 blocker.** `runtime_names.rs:1682–1714,2228–2244` treats a plain bracket identifier as an opaque observation and only maps its receiver. `plain-index.lykn` passes 0 to `some-name` while free physical `someName` is 1. The emitted bracket remains `box[someName]` and reads the global. Recognized lexical bracket operands need exact lookup and replacement, with contextual foreign writer spelling retained.
2. **NI-04 blocker.** `runtime_names.rs:749–755` omits every atom-valued dot method, including executable bracket indexes reconstructed from keywords. `keyword-index.lykn` discriminates both keyword shapes from the static method property role. Include both and preserve call receiver and argument order.
3. **NI-03 blocker.** `runtime_names.rs:1034–1037,2150–2196` rewrites an object shorthand's sole atom without separating its fixed key from the renamed value. Expand changed shorthand with the original key and renamed local. Preserve own-property semantics for a moved `__proto__` shorthand with the prescribed computed string form.
4. **NI-03 blocker.** `runtime_names.rs:1094–1111,2150–2196` rewrites a named import shorthand as a bare renamed specifier. The real provider exports original `someName`. Emit a remote/local alias when moving a shorthand.
5. **NI-03 blocker.** `runtime_names.rs:154–185,2056–2062,2064–2147` records live export positions in the original tree, splices earlier inline exports, then searches shifted positions by the old indices. The raw provider emits `export {otherName__lyknName0};` and its real named importer fails. Preserve original indexed rewrites before changing module sequence positions. The Surface control passes because `emitter/forms.rs:540–546` lowers inline bind to a declaration and an export-names list.
6. **NI-02 blocker.** `runtime_names.rs:594–595,801–807` leaves a for initializer var outside precollection, even though `codegen/emit.rs:790–808` consumes that declaration as a bare clause. The actual function-local `indexName` captures an exact outer `index-name` reference. Collect initializer var in the surrounding callable or module var region.
7. **NI-02 blocker.** `runtime_names.rs:419–436,258–289` tracks the simple catch parameter and its exact same-named var as independent names. Allocation moves them to different physical names. The catch-shadowed var initializer then writes the hoisted variable rather than the caught parameter. Couple the emitted names and retain distinct lookup and initialization semantics.
8. **NI-04 blocker.** `protected_host.rs:680–727,784–851,1022–1054` keeps escaped function heads outside structural callable recognition. A same-exact protected root local to an escaped function inside the predicate is classified as a global. Both native check and stripped compile reject before stripping. Recognize escaped scopes while keeping the operator dialect local to its selected form.
9. **NI-02 and NI-03 blocker.** `runtime_names.rs:463–468,525–530,1247–1254` fails to predeclare named default functions as module bindings and visits them as expressions. The public default value exists but the following module-local call is emitted as an unbound name. Use the actual emitted declaration/expression distinction, including async and generator variants.

## Source-only carryovers for correction

- NI-02. `runtime_names.rs:419–436` only registers atom catch parameters. A catch array expression binder can capture a supposed foreign variable. `predeclare_vars:612–631` visits superseded catch/finally clauses and skips the first consumed finally statement in its early scan. Both can change runtime resolution before or outside the clause. Check typed and kernel forms against actual writer roles. Label-wrapped var also lacks a precollection route at `:565–635`.
- NI-04. Static bounded interop handling needs physical-position key comparison. Parsing text with `opaque_identifier_runs` and applying standalone normalization misses distinctions between embedded `flag!` and standalone `flag!`. The scoped diagnostics require the witnessed physical binding, not a generic string census.
- NI-05. `classifier/mod.rs:47–57` unconditionally selects exact source root mode. Native compile/check and the JS-backed test preflight all call it. The test command still calls public JS `lykn(source)` after that preflight, with legacy physical behavior. Actual call sites are `crates/lykn-cli/src/compile.rs:86–107,166–184` and `crates/lykn-cli/src/main.rs:985–1046`. A test-file example with a local `Reflect!` and write through physically equivalent `Reflect:apply` exposes mixed-backend policy. This test-route observation is static in this trial.
- NI-05. The safe transport alias loop at `runtime_names.rs:1843–1859` handles resolved callees only. A foreign call already selected as a call despite a form-spelled head has no transport rewrite. Prove a tagged ordinary foreign call and inspect actual consumer behavior, alongside the already attested bound-form JSON execution.
- NI-06. Full delivery proof remains held. No independent aggregate checks were run on this candidate. NI-07 closes later under root coordination.

All owned subprocesses terminated. I changed no source or planning files.
The source and exclusive build returned to root for the correction.


The first mixed raw export attempt used `export-index-raw-first-attempt.lykn`
bytes at the `export-index-raw.lykn` path. Provider and importer compilation
and the importer runtime each exited 0. The emitted provider was inspected and
had `export {otherName__lyknName0 as otherName};`. That attempt's raw output
and streams were replaced by the second attempt at the same paths. The exact
first input is preserved separately, along with the separate Surface control
whose output files were retained untouched.

Root preserved all 14 Source inputs byte-for-byte in
[held-activation-fixtures](held-activation-fixtures/). The original isolated
run directory contains the generated modules and process streams.

### Root follow-through on the same held pin

The copied held CLI also compiles an ordinary bare kernel export with
the following provider.

```lykn
(set-symbol! globalThis "someName" 99)
(bind some-name 41)
(kernel:export some-name)
(console:log someName)
```

A separate Source consumer imports `someName` from `./bare.mjs` and
prints it. Provider and consumer compilation succeed. The writer emits
`export { someName__lyknName0 };` and the consumer exits 1 with a
missing `someName` export. The expected stdout is `99\n41\n`.
The unmodified held compiler and ordinary offline Deno flags were used
in `/private/tmp/lykn-s07-bare-export.xoaPZ0KU`. This is a root
confirmation of a sibling stable-export role in correction03.

The same isolated binary also accepted this protected-host scope
negative in both `check` and `compile --strip-assertions`.

```lykn
(func probe :args () :returns :number
  :pre (do (kernel:function local () (kernel:var Reflect 0))
           (set! Reflect:apply 9)
           true)
  :body 1)
(console:log (probe))
```

The nested function's var erroneously contributes a local root to the
outer contract. The stripped output contains only the function's return
and console call. A correct pre-strip check diagnoses the outer
reference as a write to the protected root. Root ran only compile and
check for this fixture in `/private/tmp/lykn-s07-escaped-scope.ld18Qp6A`.

The held compiler also accepts the static computed target
`:pre (do (kernel:= (kernel:get Reflect "apply") 9) true)` in
`check` and stripped compile. The escaped get head denotes the same
statically known path in the native Source projection. Root declared
that opposite control for the same structural role correction.
