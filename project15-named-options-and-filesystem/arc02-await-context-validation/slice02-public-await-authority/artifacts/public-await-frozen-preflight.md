# Public await authority · frozen pre-implementation probes

## Scope and identities

Read-only product source from `ee3ee6e42f984605b121e0e45bed2694ef76b463`,
extracted with `git archive` into `/private/tmp/p15-public-await-probes`.
No task source/build worktree or Git refs were changed. The immutable
`packages/lang` tree is `085460e753c29a141047483bc9d1bb63925cd6ac`
and `packages/browser` is `2f302960172eb289c51ab73a2b5eb838d07b4c7c`.
The native compiler used only to compile the Lykn observers/providers was
`/private/tmp/p15-arc01-book-bin/lykn`, `lykn 0.6.0`, SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Deno was 2.9.6, aarch64-apple-darwin. No packages were installed.

`public-await-frozen-probes.tar.gz` contains the exact Lykn cases,
providers, observer sources, complete generated JS and runtime results
inside the JSON observations, and the historical first observation set.
The archive hash is in the adjacent SHA file. `bounded-observations.json`
has 96 records for 23 sources. `surface-observations.json` has another
8 for two imported surface sources. Four routes were exercised per source,
with three additional fragment calls and one raw writer call. The browser
package's `compileLykn` uses the Deno expander in this source snapshot.
The separate browser-expander route invokes the actual
`packages/lang/expander-browser.js` followed by the public writer.
All worker compiles have a 5 second watchdog. Each emitted program was
run by Deno with `--no-config --no-npm --cached-only`. Each worker
starts a separate process and resets macro state. Browser import rejection
is its existing boundary.

## Discriminating results and intended policy

| Case | Actual public baseline | Required source-policy outcome |
| --- | --- | --- |
| multi-default / iterator-default | Both compile and print 7. The default becomes a const destructuring initializer inside the async clause body. | Reject direct source formal await before emission, even though the lowered JS runs. |
| multi-nested-async / iterator-nested-async | Both print 7. | Preserve independently async callback defaults and runtime value. |
| multi-shadow-async / iterator-shadow-async | Emit an async arrow and print `Promise { <pending> }`. | The same-clause parameter named async is visible in the source default. Its call receives a sync fn containing await, so reject the nested sync body. Do not grant the fn async authority. |
| multi-other-clause-async | Prints 7. | Preserve: the async parameter belongs only to the other clause. The first clause's async wrapper grants authority to its own callback. Do not union clause bindings. |
| multi-parameter-visibility / iterator-parameter-visibility | Each of the four routes exceeded the 5s watchdog during expansion (8 timeouts). The source default closes over a call to the same-clause parameter named async. | Treat it as an ordinary bound call. Preserve closure/parameter visibility, then print 8. This expected result is a source-policy prediction, not an observed baseline result. |
| macro-async-payload | Prints 7 when a macro produces the callable under async. | Preserve targeted async authority for that resulting callable only. |
| macro-formal / surface-macro-formal | Both print 7 after a macro supplies await in a multi-clause formal. | Reject the effective await in the original formal region. |
| surface-macro-isolation | Public and browser-package print 7 with two same-name surface implementations imported under separate aliases. Browser expander rejects import-macros as unavailable. | Preserve alias identity and valid async body; retain the browser import boundary. |
| async-wrapper-descendant | Emits a sync inner arrow containing await; Deno rejects with SyntaxError. | Reject the inner sync callable's await before emission. |
| static-key | Prints `{"await":7}`. | Preserve the static property name as data. |
| computed-key | Emits await in an async formal's computed key; Deno rejects the formal with SyntaxError. | Reject the executable computed key in the formal region. |
| macro-computed-key | Public expansion currently errors `expandExpr: unexpected node type 'undefined'`. | Preserve the source occurrence across macro expansion and diagnose the forbidden await. Do not treat the existing unrelated failure as a successful authority diagnostic. |
| bound-computed-key | Prints 41. Strict and lax emitted spelling differs. | Preserve the bound ordinary call in the computed key, not an async modifier. Native accepted computed-key control is in S01 CDC evidence. |
| fragment-sync / fragment-async / fragment-module | Fragment emits invalid sync-await JS, valid async callable, and valid module await respectively. | Reject only sync-body await at fragment expansion; preserve module-style root and independently async body. |
| lax-sync / lax-async | Lax emits invalid sync-await JS and valid async output printing 7. | Validate admitted explicit kernel callable regions even with strict false; preserve async. |
| kernel-raw | Strict Source rejects bare function; lax emits invalid JS. Direct raw writer emits the same invalid JS. | Preserve strict kernel admission. Lax Source must validate its admitted callable; direct writer remains a lower-level serialization API without Source provenance. |
| scoped-let-try | Prints cleanup then 7. | Preserve source authority through synthetic completion wrappers, and exact cleanup order. |

The native accepted S01 matrix and CDC replay remain the contract oracle.
The predicted results above do not constitute public implementation proof.
The public design review identifies early multi-clause/iterator lowering,
per-clause source binder visibility, source callable facts, and clone and
deferred transport as the relevant hooks. The two bound-async timeout
cases should remain bounded in any baseline replay.

## Replay and historical attempts

Extract the immutable source as above, and create
`target/lykn/build/lang` in the scratch directory as a symlink to
`packages/lang` for the existing project import map. Extract the probe
archive into that directory. Compile the provider `.lykn` files to their
sibling `.js` using the pinned compiler. Compile `worker.lykn`,
`observe-bounded.lykn` and `observe-surface.lykn` to corresponding
`.mjs` files. Run each observer with
`deno run --config project.json --no-prompt --cached-only --allow-read --allow-write --allow-run <observer>.mjs`.
The extracted project warns about omitted workspace members; the public
modules resolve locally. The observer creates generated programs under
`outputs/`. Use the Lykn summarizers for the compact receipts.

The first observer had a method-name import error in the fragment path.
An unbounded run was stopped after the shadowed-async expansion hung.
The first bounded observer returned no value from its conditional branches,
then its timeout branch attempted to collect an already locked stream.
Both observer issues were corrected before the archived bounded run.
The first surface provider emitted an unparenthesized object arrow body
and failed loading; the archived provider uses a local result binding.
The first historical observation set predates the corrected computed-key
and fragment controls and is not the final oracle.
