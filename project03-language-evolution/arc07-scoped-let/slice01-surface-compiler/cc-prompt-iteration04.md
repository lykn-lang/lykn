# Preserve the body region with an empty binding list

Read [iteration 03](cc-prompt-iteration03.md) and the
[design](../artifacts/scoped-let-design.md#detailed-spelling-and-diagnostics).
Continue the same correction checkout based on `0065d26f`.
SC-01 and SC-02 require a body scope for zero or more bindings.
The following exact candidate observations are from `15196ca1`.
The test-only follow-up `0065d26f` leaves the affected implementation
paths unchanged.

| Path | Reproduced program | Required observation |
| --- | --- | --- |
| Public JS statement | `(let () (bind own-value 42) (console:log own-value)) (console:log (js:typeof own-value))` | Prints `42` then `undefined`. The candidate printed `number` on the second line. |
| Public JS value | `(console:log (let () (+ 21 21)))` | Prints `42`. The candidate wrapped an array of body nodes as a single AST child and raised `Unknown node type: undefined`. |
| Native direct function tail | `(func read-empty :args () :body (bind x 1) (let () (bind x 42) x)) (console:log (read-empty))` | Prints `42`. The candidate emitted two `const x` declarations in one lexical region and failed in Deno. |

Use a real body block as the base of lowering, with or without
binding stages. A zero-binding body still has statement, returned and
consumed value semantics. Keep the existing direct completion target
and async behavior. Reuse the established kernel block roles and ensure
the public emitter receives individual AST nodes. Own only the relevant
scoped-let emitter paths, required JS mirror and focused real runtime
regressions. Add this repair to the dispatch correction pin and retain
the rest of the acceptance checks.

Use Lykn for authored research helpers, scripts, orchestration,
validation, evidence processing, JSON and command construction.
Shell is for direct invocation and simple filesystem lifecycle. No
Python execution, fake substrate, safety bypass, added permissions,
Git identity change or external action is authorized.
