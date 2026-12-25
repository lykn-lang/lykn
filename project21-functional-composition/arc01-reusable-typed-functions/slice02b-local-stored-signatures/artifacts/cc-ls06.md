# LS-06 CC execution

Luna 6 High CC, directed by Sol 6.1 High CDC. Source `codex/p21-a01-callbacks` clean at `d1c82ab8bf8f2d17a83a4b333f92df01949434d2`; Book `codex/p21-a01-book` clean at `34fc767034f0a59c1bb36cd5b9d4f414e4444c8a`. Release CLI SHA-256 `b1c59ace63c606965ce7f4b9bfffeafad68e216783c6781eb89136964d4eb734` matches.

## Intake and contract readback

Read the LS-06 prompt, both AGENTS files, slice plan and ledger, arc Assignment and Increments, collaboration-framework 3.2.0 entrypoint and prompt-authoring and independent-verification guides. Consulted source philosophy, Lykn skill forms/bindings/functions/types/naming/CLI/no-Node, Guide 06 lines 1–220 and 600–815, lesson and its test consumer lines 60–183, LS-05 independent disposition and retrospective, lead LS-05 receipt, finite-offset record, and Book Chapter 7 sections 1/3/4/5/8. Text output truncation in the large skill read was supplemented with the relevant sections. Query results are separate from text reading.

The source lesson has one tracked consumer in the searched examples/docs/skills/test/config/Makefile, `test/forms/parametric-callables.test.js:175`, which evaluates the final array. Retain `[42, 42, "42 g"]` as the final value and print its JSON. Guide 06 ID-12 must retain the TDZ despite immutable bindings. The finite immutable offset 2 supports the number result, whereas an arbitrary numeric capture can be infinite. An exact local signature and its unannotated alias carry fixed proof, and broad/Any erasure cannot recover it. Wrong inputs and contradictory ordinary returns reject, explicit conversion works, and generic named identity still instantiates afresh at direct calls. Broad factory callability and unknown results remain distinct from exact proof. Book Chapter 7 owns the lesson and preserves the generic identity treatment in 1-func. Check actual output, negative diagnostics, targeted fences and original eval consumer. Lead owns Git, full gates and size; CDC independently reviews. No compiler or factory inference changes, no additional dependencies, no publication. Human readability remains open.

## Implementation and Book audit

The source lesson now puts the finite offset and exact callbacks inside
`stored-results`, prints JSON and ends in the original array value. Guide 06
adds the lesson near ID-02 and corrects ID-12 and the ID-13 heading while
preserving IDs. The skill adds a short authoring rule and links. Book Chapter 7
section 8 introduces the same runnable lesson after binding functions;
section 4 links broad factory callability to that lesson. Section 1's generic
identity lesson remains intact.

The all-`src/` case-insensitive search covered `:function`, stored function
and callback, exact signatures, generic identity and captured/returned
functions. Relevant results were read in context. Paths below are relative
to Book `src/`.

| Paths | Disposition |
| --- | --- |
| `part2/chapter7/8-functions-as-values.md`, `4-closures.md` | Changed here. Exact local proof and broad returned callability are distinguished. |
| `part2/chapter7/1-func.md`, `3-fn-lambda.md`, `5-higher-order.md` | Current generic identity specialization, anonymous callback syntax and broad higher-order arguments respectively. Preserve their teaching sequence. |
| `part2/chapter4/3-scope.md`, `1-bind.md` | Broad factory callability and local value identity respectively. Neither promises exact returned signatures. |
| `part3/chapter14/4-interop-spectrum.md`, `part2/chapter10/8-option-result.md` | Current generic callback relationship in map-result, with input and result type variables. |
| `part2/chapter10/2-type.md`, `part2/chapter5/2-type-keywords.md` | Generic identity cross-reference and broad type keyword reference remain consistent. |
| `part5/chapter26/2-traps.md`, `4-patterns.md`, `part3/chapter17/2-promises.md` | Illustrative broad host callability for proxy traps, change callbacks and promise executors. |
| `part1/chapter2/2-the-kernel.md`, `part3/chapter15/3-parameter-destructuring.md` | Kernel function syntax examples, outside exact surface slot claims. |

Other search hits concern unrelated identity, return or function terminology.
No new Book defect requiring routing was identified. The native rejection of
explicitly binding an exact local slot as `:function` differs from Public/browser
acceptance. The prose therefore describes broad callability and loss of proof
without promising that widening operation. The `:any` erasure control rejects
attempted exact recovery on all four routes.

## Focused checks

All commands used the absolute pinned release CLI, the scratch XDG cache
`target/p21-cc/s02b-ls06/cache`, and the normal Deno cache explicitly for
documentation and JS execution. Commands below are relative to the assigned
source unless marked scratch. No compiler build or staging was performed.

* `lykn run examples/surface/stored-functions.lykn` exit 0, stdout
  `[42,42,"42 g"]`, stderr empty. Native `lykn compile` with and without
  `--strip-assertions` to scratch `lesson-checked.js` and
  `lesson-stripped.js` exited 0 with empty diagnostics. Running each via
  `lykn run --cached-only --no-prompt` exited 0 with the same stdout.
* `lykn test test/forms/parametric-callables.test.js --out-dir
  target/p21-cc/s02b-ls06/consumer -- --filter 'stored function surface lesson runs on both compiler routes'`
  exit 0, 1 passed, 0 failed, 14 filtered. Public and browser each printed
  the JSON and the unchanged consumer asserted the original array.
* Targeted `lykn test --docs` on the actual files, using an isolated scratch
  project with the immutable release import map and copied existing
  `fs`/`named-options` macro assets, exited 0. Guide 1 file/41 blocks,
  skill 1 file/13 blocks, Book 2 files/5 blocks with `--fence lisp`,
  59/59 passed, zero skipped. The new Guide and Book fences were extracted
  and evaluated by `observe.lykn` on both Public/browser alongside the
  source lesson, 6/6 array values and printed JSON correct. Exit 0,
  with unused-binding warnings in the Lykn observer.
* `controls.lykn` invoked native checked/stripped and staged Public/browser
  on 11 cases, 44/44 outcomes, exit 0. Argument, callback result, ordinary
  result, skipped host-operand call, generic wrong input and erased recovery
  rejected with intended diagnostics. Conversion, alias, generic identity,
  broad factory call and Any result produced expected values. Observer emitted
  unused-binding warnings. This is focused evidence and does not replace
  independent verification or full gates.

## Retained attempts and limits

The first docs invocation from source cwd exited 1 after 41 blocks were
generated because the new XDG cache lacked JSR manifests. It wrote the CLI's
default ignored `target/lykn/test/doctest` before the isolated approach was
used. A skill run without the FS macro fixture exited 1, 12/13, with
`macro module not found: ../../target/fs/current/fs/mod.lykn`. The
successful isolated replay used existing release assets, with no skipped
positive fence. A first observer failed to compile because a method receiver
was a parenthesized expression. Binding the receiver fixed it.

The first controls run exited 1 with 42/44. A bare top-level skipped
conditional accepted on native checked/stripped and returned 42, while
Public/browser rejected. The corrected host-operand fixture rejects on all
four routes. CDC was notified of the bare-expression boundary for disposition.
No compiler repair is assigned. The first controls failure file was replaced
by the successful run; the observed rows and diagnostic are recorded here.

## Frozen product files

Source paths relative to `lang/.worktrees/p21-a01-callbacks` and SHA-256

| Path | SHA-256 |
| --- | --- |
| `examples/surface/stored-functions.lykn` | `cf6f85ef3c531bf10d60d95d5857641adf917dd81becdc57eb2bb5846cadd65d` |
| `docs/guides/06-functions-closures.md` | `f95c086f694aee974b0c19ef4b17aa845da919b927003074977fbe3f9c7ca222` |
| `skills/lykn/SKILL.md` | `5271c3e0be6046b8631edaf8a55363316fc9188bc4513a11610e78b4f1b9f436` |

Book paths relative to `.worktrees/p21-a01-book`

| Path | SHA-256 |
| --- | --- |
| `src/part2/chapter7/4-closures.md` | `86edbb5e998772de941b6f18c4ae1426791bad7fa0f55e04219df3a4cedebade` |
| `src/part2/chapter7/8-functions-as-values.md` | `7f88cafb249e705aae97ff7d9c88747c6bc3fedcf2af4af684a1dd1a99c55148` |

Both `git diff --check` commands exited 0 with no output. Scratch is under
source `target/p21-cc/s02b-ls06`, including Lykn observers, generated
compiler output and copied release macro assets. Product edits are frozen.

## Bubble-up

LS-06 teaching and focused checks are proposed complete. The original
three-element value and generic identity teaching survive. No compiler,
budget, test or unrelated Book changes were made. LS-01–05 evidence remains
pinned and the six-row ledger remains open for independent review. CDC owns
the independent disposition, lead owns Git, full source/Book, replay,
citations, size and mdBook gates. Human readability/operator review remains
explicit. No parent S02 or arc closure is claimed.
