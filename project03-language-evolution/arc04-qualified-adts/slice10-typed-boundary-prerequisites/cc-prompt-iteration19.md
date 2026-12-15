# D19, prove live default bindings in one original generator

Can a call-time initializer preserve live default bindings and the separate
body-var seed while retaining the original native generator?
Selected Luna 6 High CC produces the proof, Sol 6.1 High CDC reviews independently.
This is one mechanism proof, with no emitter edits or policy selection.

Baseline release is `c12e0da7373079be16b7f06a6cf45687a486242c`, read-only at
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`. Its sealed CLI is
`/private/tmp/lykn-s10-cdc/target/lykn-void-final-release`, SHA256
`0330f462df5f6cd4a367f386ef3d619158bb2521e019361489291a449571ffe0`.
Actual writer pin is `a1145d8146f3a79a5ba0bbfbfc4eb5bea55329c4`.
Its read-only public export and `proof-import-map.json` are under
`/private/tmp/lykn-s10-live-binding-root/target/writer-a114`.
Native a114 CLI is `/private/tmp/lykn-s10-live-binding-root/target/native-cargo/release/lykn`,
SHA256 `4a9f8d51d4ea672ec80c91472bf7db8f17f97097daf02efe1b56924ddec36aff`.
Use actual Deno 2.9.6 at `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`.

Read Source AGENTS, relevant Lykn function/generator guidance and available
JavaScript/Deno and testing skills. Retain [D02](artifacts/formal-parameter-proof.md),
[D13](artifacts/formal-inventory-acceptance.md) and [D16](cc-prompt-iteration16.md).
The [published bounded checkpoint](https://github.com/lykn-lang/lykn/blob/52fb5b5b27e90e058914d463081876cf387ae637/project03-language-evolution/arc04-qualified-adts/slice10-typed-boundary-prerequisites/artifacts/generator-formal-delivery.md)
copies values and excludes defaults and body conflicts. Do not duplicate it.

First freeze real c12 native compile/run of root's unchanged
`/private/tmp/lykn-s10-live-binding-root/target/source-live-binding-oracle.lykn`.
Reuse its two interleaved shared calls and body-var call. The adjacent
`resume-guard-ownership.lykn` freezes guard identity. Keep borrowed files intact.

Test one worked hypothesis in Lykn through actual a114 APIs and Deno.
Keep original-generator raw slots and arity. A terminal computed rest key
reads its fresh array's own `length` and invokes a lexical initializer.
Capture the selected parent once, then invoke an ordinary lexical arrow with
native leaf destructuring and original reader/writer defaults. Return private
own read/write closures over actual bindings, not snapshots. For the conflict
variant put actual same-name `var leaf` in that arrow. Its native call-time
FunctionDeclarationInstantiation seeds the separate body cell. Original
generator guards and body use the correct body view. Arrows keep original
`this` and `arguments`. Do not wrap or delegate the generator with `yield*`.

Escaped pre-next writes must affect the shared body's first read. The body-var
variant retains the original call seed while its default reader sees later
writes. Check both mutation directions under opposite/interleaved resumes,
actual length 2, exact prototype, receiver, arguments and default closure name.
Match getter/default call order, delayed leaf/parent guards and body, and
unopened cancellation. Use the guard control, not another mechanism.
Keep direct eval, source rest, iterator crossing, wider hoists/TDZ and async
adoption or settlement unproved unless observed. Do not widen this pass.

Own only `/private/tmp/lykn-s10-generator-live-proof/target/` research outputs.
You are not alone. No repository, export, Book or borrowed-evidence edits.
All new helpers, orchestration, JSON and command logic must be Lykn. No Python
execution, handwritten JS/Node, Rust research harness, mocks or dependencies.
Use actual APIs and scoped Deno permissions. Generated files stay in target.
Return exact Lykn inputs/helpers, frozen baseline, exits, equality or a
counterexample, and a short verdict with concrete reentry. Do not commit,
push, activate policy or proceed into implementation.

[ECMAScript FDI](https://tc39.es/ecma262/2026/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation)
steps 28 and 30 provide the parameter/body-var ownership oracle.
