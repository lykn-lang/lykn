# S08 delivery independent review: HOLD

Independent Sol 6.1 High CDC reviewed commit
`2c09b1448e5cc595c50b49862303657eff1a0e9e`, tree
`6de4925f79f9177938008b79da862337602ca3bd`, on
`codex/qualified-adt-core`, against accepted private resolver `ef7e8bea`.
The assigned source worktree was clean at intake and handback. All changed
production modules, affected call paths, tests, mirrors, inventory and four
authorized guide corrections were inspected. No source or planning changes,
network publication, merge or release action were made by this review.

**Disposition: HOLD activation.** Five independently reproduced blockers
remain despite passing repository gates. PI-01–06 are not accepted; the
accepted origin/resolver checkpoints remain intact. This review concerns the
first delivered transport/activation implementation, not a new disposition
of the already accepted dormant core.

## Blocking findings

### C05-1 — shared ordinary atoms are rewritten through aliased source paths (P1)

`source-binding-transport.js:340–366` groups edits only by occurrence path and
then mutates the ordinary source atom object (`operationFor`, including
`:149` and the ordinary root/name cases). `cloneOccurrenceSyntax` intentionally
returns sanctioned kernel forms unchanged. Consequently, distinct occurrence
paths in the owned output can still alias one ordinary atom object even though
the writer snapshot separately assigns their runtime identities.

`identity-replay.lykn` creates a real caller-supplied sanctioned kernel unit
with one ordinary `some-name` atom reused in a module read and a function read.
The module binding is `some-name = 41`; the function has parameters
`someName, some-name` and should return `[7,9]` when called with those values.
The full expected result under exact semantics is `[41,[7,9]]`.
At the candidate the shared object's value becomes `someName__lykn0` and the
module read becomes a reference to that function-local name. Both first and
second expanded/compiled modules fail `ReferenceError: someName__lykn0 is not
defined`. The caller's physical spelling is also changed. The accepted pin
preserves the input spelling; its emitted duplicate parameter is separately
the old physical behavior and is not claimed as an exact-runtime pass.

Keep ordinary occurrence installation independent while preserving genuine
private capability identities. A path grouping alone cannot prevent writes
through shared ordinary objects. The source snapshot's identity field must
not be treated as proof that installation handles those aliases. The new
test's `Set(...snapshotIdentity).size === 1` is also satisfied by one repeated
undefined field; it does not prove a usable identity observation.

Receipts: `logs/identity-baseline-attempt2.ndjson`,
`logs/identity-candidate.ndjson`, `logs/runtime-identity-candidate.ndjson`.
Generated first/second modules are under `observed-candidate/`.

### C05-2 — exact-host source paths are shifted in method defaults and switches (P1)

At `protected-host.js:528`, method parameter default traversal seeds its path
with `paramsIndex + 1` although the actual parameter list is at
`entry.values[paramsIndex]`. At `:547–548`, switch case tests and statements
are assigned indices 1 and `index + 2` although the consumed clause slots are
0 and `index + 1`. These paths are passed into the snapshot exact-root lookup,
so the new validator rejects valid local writes with a missing-observation
error rather than finding their actual lexical binding.

`fixtures/protected-class-default.lykn` defines an uncalled method with an
exact local parameter `Reflect`, then a later default that writes its `apply`
property. `fixtures/protected-switch-local.lykn` defines an uncalled function
with exact parameter `Reflect` and a switch arm writing that object's `apply`.
Both compile in memory and stripped JSON at the accepted pin. Both candidate
routes reject them with `protected-host exact-root observation is missing`.
No method or function containing these writes was invoked.

Correct the original occurrence paths for each grammar rather than reverting
to physical shadowing. In particular, the existing refusal to use physical
fallback for a known free Source root is still required.

Receipts: `logs/protected-positions-baseline.ndjson`,
`logs/protected-positions-candidate.ndjson`.

### C05-3 — strict whole-unit expansion loses admitted bare Cons output (P2)

`writer-origin-projection.js:209` preserves an observation-only Cons only
when the input itself is not an array. `expandWithMacroImports` supplies a
whole-unit array, so `expand(read('(a . b)'))` now reaches `compileExpr` and
throws `Unknown node type: cons` during expansion. The accepted API returns
an array containing the Cons. The fragment API still returns the Cons.

`cons-replay.lykn` tests both entrances independently at both pins. Root also
observed the same whole-unit regression in the actual in-app browser for both
the rebuilt ESM and actual CLI-built classic browser artifacts. Fourteen other
browser rows pass; the fifteenth fails this admission control. The exemption
must preserve the actual expansion-only boundary without swallowing arbitrary
writer failures or requiring expansion callers to compile their result.

Receipts: `logs/cons-baseline.ndjson`, `logs/cons-candidate.ndjson`,
`browser-iab-baseline.ndjson`, `browser-iab-candidate.ndjson`.

### C05-4 — admitted static dotted chains do not resolve their exact root (P1)

`binding-projection.js:12–20` recognizes only a single-dot suffix. An admitted
atom such as `some-name.child.value` is therefore classified through the
ordinary whole-spelling path rather than its executable root. The plan reserves
the foreign physical root, renames actual bindings, and leaves this emitted
member access unchanged.

`fixtures/dotted-chain.lykn` defines outer `some-name` with child.value41 and
passes a child.value7 object as parameter `someName`. It reads the dotted outer
chain beside the colon spelling of the inner chain. The accepted module runs
with `[7,7]`; exact candidate semantics should produce `[41,7]`. Instead,
candidate in-memory and stripped JSON modules both fail `ReferenceError:
someName is not defined`. The emitted module and parameter are both named
`someName__lykn0`, while the dotted reference still reads `someName.child.value`.
The paired `colon-chain.lykn` candidate control runs with `[41,7]` in both modes.

Resolve every admitted faithful static member chain's root, retaining its actual
fixed segments, or issue the contracted opaque diagnostic where faithful
resolution cannot be established. Silently treating it as an unrelated foreign
identifier is not safe transport.

Receipts: `logs/member-chain-baseline.ndjson`,
`logs/member-chain-candidate.ndjson`, `logs/runtime-member-chain-baseline.ndjson`,
`logs/runtime-additional-candidate.ndjson` and generated modules.

### C05-5 — legacy catch shorthand receives the wrong serialization grammar (P1)

`source-binding-transport.js:146–150` rewrites every declaration+data shorthand
under `object` into `(alias old local)`. That is ordinary pattern grammar.
The actual S11 legacy catch writer uses the object expression family with
two-element `(key value)` entries (`compiler.js:1577–1670`), so the generated
three-element alias is rejected.

`fixtures/catch-shorthand.lykn` defines outer `someName = 41`, throws an object
whose someName property is7, and catches `(object some-name)` before returning
the outer and caught exact names. Baseline in-memory and stripped modules run
with `[7,7]`; exact result should be `[41,7]`. Both candidate modes fail during
compilation with `object: each property must be (key value), got 3 elements`.
The data key and catch binding must be serialized using the grammar of that
actual consumed catch slot, preserving default/nested child rewrites.

Receipts: `logs/catch-shorthand-baseline.ndjson`,
`logs/catch-shorthand-candidate.ndjson`,
`logs/runtime-catch-shorthand-baseline.ndjson`.

## Exact-pin passing evidence

| Area | Independently observed result |
| --- | --- |
| Source and JSON runtime | Lexical `[41,7]`, bound writer-head42, live export41→42, explicit/generated undefined `[undefined,7]`, actual private invocation ordering and receiver `['get','arg1','arg2',['method',30,41,7]]`, prototype-named callees `[41,7]`, and computed own `__proto__` property `[41,true,7]` all pass in-memory and stripped JSON. |
| Fragment, async and recovery | Fixed external fragment `[41,7]`; raw/expanded/stripped boxed async controls `[undefined,undefined]`; nested successful and failed compiles followed by inner/outer/recovery `[41,7]`; ordinary caller Source JSON unchanged and one nested macro invocation. |
| Source exact versus raw physical | Uncalled foreign Reflect:apply writes beside local Reflect! diagnose in both Source entrances, with/without generated host references. Exact local Reflect!:apply remains admitted. Raw local physical collision remains admitted and unshadowed raw write remains rejected. No protected write was executed. |
| Actual browser | Root operated ChatGPT IAB at both pins. Rebuilt ESM and the real CLI-built minified IIFE both complete15 rows. Candidate fourteen expected rows pass, with the same Cons admission failure in the fifteenth. DOM results are saved as browser-iab-*.ndjson. |
| Retained writer | All68 cases retain input, per-form AST parity, ordinary/opt-in output agreement, stable origins and stable plan.66/68 raw byte comparisons match; the only differences are defended `undefined`→`void 0` fallthroughs in async-origin and async-if-test-var.67 raw modules run:50 succeed and17 preserve intended syntax/TDZ failures. |
| Retained private plan | Original108/109, addendum17, prior edges4, encoded-label4, nested-rest4 and supplemental-label10 pass. The one original failed assertion requires an unattributed generated undefined Identifier that is intentionally now UnaryExpression void0; actual generated/explicit-value controls pass. Physical lookup238, catch initializer53 and label occurrence/target66 pass. |
| Package boundary | All six declared namespace lists match the accepted pin byte-for-byte. Five private projection/transport subpaths report Unknown export. Seven changed source/embedded mirror pairs compare byte-identically. |
| Focused static/tests | Eight-file cached check exits0. Eight-file lint with the repository's project.json exits0. Focused five-file suite93 passes. |
| Full repository | Explicit inherited DENO_DIR plus scratch npm cache: make check exits0,1655 corpus cases/73steps,482 documentation cases, Rust workspace tests, Clippy, formatting and cited paths. |
| Cold M6 | Isolated cargo test exits0; materialized strict public suite84/6steps; all20 canonical/embedded/materialized comparison triplets pass. |
| Persistent standalone | Copied freshly built native CLI in a standalone cwd with new owned XDG cache materializes its embedded compiler and executes the trigger42. Its actual materialized public package then passes12 Source/stripped runtime modules for lexical, head, export, undefined, invocation and proto witnesses; protected policy is compiled only. |
| Cited paths and size |64 documents/601 retained historical citations pass. Current gzip62237bytes under81920; historical baseline27630. Existing astring/esbuild condition warning retained. |

PI-01 and PI-02 remain blocked by shared identity and dotted-root transport;
PI-03 by catch grammar; PI-04 by protected path placement; PI-05 by shared
installation; PI-06 by Cons admission and the preceding cross-route failures.
PI-07/root retrospective and BS-08/BS-09 remain with root and the owning ledgers.

## Attempts, provenance and handback

All new evidence tooling is authored in Lykn; no Python or handwritten
JavaScript research helper was used. The unchanged CLI itself contains and
executes its established browser esbuild program. Candidate archives and
browser outputs were generated in independent scratch. Full/targeted repository
gates used the granted source/build lease. Public/private package inventory
checks used actual Deno package resolution, not a file-presence proxy.

The first full make check reached Rust tests but four isolated macro tests tried
an uncached astring download under their temporary XDG cache and failed DNS.
That failure remains in `logs/make-check-candidate.*`. The second run explicitly
sets the already established `/Users/oubiwann/Library/Caches/deno` dependency
cache, as required by those tests, and passes. The first scoped lint auto-selected
the nested package config and reported five pre-existing no-slow-types entries;
the repository-config run passes and both receipts remain. Initial scratch
identity-helper code used an if where an expression was required; its generated
syntax failure was corrected before any identity claim. No product finding is
based on these helper/environment failures.

Browser ESM SHA256:
`5dc20d38bc8343be186c3fcf2231c12b520ccbfc3146923b109de63fb074f106`.
Actual native classic minified SHA256:
`8d4133ba5d1d2a7a35636a3e1313b1f418969abfd888249674accda58e52c828`.
Actual native classic development SHA256:
`bc8e0a115c7e5733ebf54d7246437aeac2e6883b27dea33ce610e2d43acc07e6`.

The source/build lease returns at clean exact candidate HEAD/tree. All commands
are terminal, including the local-only browser server, stopped after root saved
both browser results. `handback-pin.txt` and empty `handback-status.txt` retain
the final check. Root owns the counted-refinement decision and any further
assignment; this review does not dispatch a repair.
