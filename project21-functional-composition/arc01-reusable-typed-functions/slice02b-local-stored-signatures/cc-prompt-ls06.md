# LS-06 — a runnable lesson for stored exact functions

You are OpenAI gpt-6-luna, high reasoning, CC in Duncan's explicitly selected
Autonomous Mode. Sol 6.1 High CDC directs and independently reviews you; lead
owns all Git, whole/compiler/release gates and higher-scale dispositions.
Implement the teaching increment below, not a compiler change. Proceed after
coherent preflight; report missing contracts before dependent work.

## Authority, homes and hard boundaries

* **Source only:** `/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`,
  branch `codex/p21-a01-callbacks`, clean baseline
  `d1c82ab8bf8f2d17a83a4b333f92df01949434d2`.
* **Book only:** `/Users/oubiwann/lab/lykn/.worktrees/p21-a01-book`,
  branch `codex/p21-a01-book`, baseline `34fc767`. Never edit Book main.
* **Planning:** `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
  planning. Write only this slice's `artifacts/cc-ls06.md`; CDC owns plan,
  prompt, ledger, independent verification, close and retrospective.
* **Native tool:** absolute
  `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn`, accepted SHA-256
  `b1c59ace63c606965ce7f4b9bfffeafad68e216783c6781eb89136964d4eb734`.
  Confirm it before using. Use your own absolute XDG cache under ignored
  source `target/p21-cc/s02b-ls06`. No Cargo, Make, shared bin, builds, staging,
  Git mutations, pushes or publication. Read-only Git state is allowed.
* All helper, orchestration, validator, evidence-processing, JSON and
  command-construction logic authored for research **must be Lykn**. No Python
  execution is permitted; no Ruby, Fennel, handwritten JS/Node, or shell
  scripting substitutes. Direct native CLI commands and simple filesystem
  lifecycle are allowed. Execute only compiler-generated JS in ignored target.
  Do not widen permissions or add dependencies to make a check pass.
* No new syntax, language feature, general return inference, factory-signature
  proof, S03/04 implementation, budget change or acceptance of other projects.
  Current temporary browser limit is 122,880 bytes; compiler source is unchanged.
* Stop and report a material mismatch or prerequisite before expanding scope.
  Preserve failures, attempts and corrected runs. Nothing is accepted merely
  because you report it complete. Human readability review remains explicit.

Exact release d1c82ab8 was pushed and all six GitHub jobs are green in run
51864595664. Lead explicitly opened LS-06 after that gate. The source plan's
earlier checkpoint holds are historical; its LS-06 assignment section is current.

## Required reading and intake

Record text extents, source states and query coverage concisely in
`artifacts/cc-ls06.md`, then give a source-cited contract readback before edits.
Recover truncated reads; a hash or search hit does not count as reading. Your
readback must connect preservation, exact-proof limits, Book ownership and
observable checks. No separate receipt file is needed.

Required text:

1. This prompt, source `AGENTS.md`, Book `AGENTS.md`, this slice's `slice-plan.md`
   and `ledger.md`, all in full. The current arc assignment is in the sibling
   `arc-plan.md` (read Assignment and Increments).
2. Installed collaboration-framework 3.2.0 entrypoint; its
   `knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md`
   sections Required reading/CC intake and return contract, and
   `knowledge/work-verification/guides/05-independent-verification.md`.
   Resolve the installed paths from the session catalog, not a guessed host.
3. Source `docs/philosophy.md`; repo `skills/lykn/SKILL.md` introduction,
   Forms/Bindings/Functions/Types, naming and CLI/no-Node sections; source
   Guide 06 lines 1–220 and 600–815 at baseline. Read any further passage you
   change plus its surrounding section. These ranges cover current generic
   identity, callbacks, closure/capture/factory boundaries, scope and ID-12/13.
4. Source `examples/surface/stored-functions.lykn`, full; its consumer in
   `test/forms/parametric-callables.test.js` lines 60–183; current accepted
   `artifacts/cdc-ls05.md` Final independent disposition plus Retrospective,
   sibling arc `artifacts/offsets-and-scope.md`, full, and
   `artifacts/ls05-composition.md` through Limits and retained attempts.
5. Book `src/part2/chapter7/1-func.md`, `3-fn-lambda.md`, `4-closures.md`,
   `5-higher-order.md`, `8-functions-as-values.md`, full. Read its linked
   relevant source sections before changing claims.

Required queries:

* Confirm branch/status/HEAD in both assigned source homes. Retain any drift
  and report it; do not reset, switch branches or touch unrelated edits.
* Find tracked lesson consumers with direct `rg -n -F 'stored-functions'`
  over source examples/docs/skills/test/config/Makefile. CDC found only the
  eval-based test below; independently check and record actual coverage.
* Search **all Book `src/`** for stored/exact function or callback signatures,
  `:function`, generic identity, and captured-return promises. Read and classify
  relevant hits: changed here, current/consistent, illustrative broad callability,
  or a finding needing its existing owner. Record paths and reason in the same
  report; this is a focused whole-Book topic audit, not an unrelated rewrite.
  Before routing a new defect, read planning `backlog/README.md` and relevant
  discovery rows per Book AGENTS. Send CDC evidence and proposed owner; do not
  silently fix a compiler or assign acceptance to arc16.

## What the reader should gain

An ordinary local closure can be stored with one complete input/result type,
called by its original name or alias, and checked using facts actually proved
by the compiler. The opening runnable example should make that useful action
obvious. A small later explanation marks the boundaries; avoid an oversized
catalog of edge cases.

**Binding:** preserve the lesson's three results `[42, 42, "42 g"]` and its
final array expression value. Its only current test reads the file, compiles
through Public/browser, evaluates the output, and asserts exactly that array.
Add visible output for `lykn run examples/surface/stored-functions.lykn`.
Do not remove the existing consumer or change its expected values to accommodate
the lesson. No test edit is expected or authorized without returning to CDC.

**Recommended shape, natively compiled/run by CDC before issue:**

```lykn
(func stored-results :args () :returns :array :body
  (bind by-two 2)
  (bind (:function (:number) :number) add-two
    (fn (:number value) (+ value by-two)))
  (bind add-two-again add-two)
  (bind (:function (:number) :string) describe
    (fn (:number value) (template value " g")))
  (array (add-two 40) (add-two-again 40) (describe (add-two 40))))
(bind results (stored-results))
(console:log (JSON:stringify results))
results
```

The native output is exactly `[42,42,"42 g"]`. Keep construction and calls
clear. Reader-friendly comments/names are local discretion; equivalent
contract-preserving structure is allowed with reasons. Do not mix generic
identity into the opening ordinary-callback lesson just to activate checking.

## File-level recipe and teaching claims

1. **`examples/surface/stored-functions.lykn`:** put the ordinary local finite
   capture, exact callback, alias and description together; print the result
   and leave the value available to the existing eval consumer. Add a short
   comment with expected CLI output if it helps. Use surface forms and lisp-case.
2. **`docs/guides/06-functions-closures.md`:** add one compact exact-stored
   callback lesson near the existing function-value material, linking to the
   runnable source. Explain input list/result position, ordinary local capture,
   alias retention and one wrong-input / wrong-result contrast a reader can
   check. Preserve ID-01's named generic identity semantics and separate them
   from ordinary exact slots. Correct **ID-12**: binding immutability does not
   eliminate TDZ; initialization order and invocation order still matter.
   Preserve IDs and cross references. ID-13's misleading header may be aligned
   with its existing define-before-use body if necessary for adjacent consistency.
3. **`skills/lykn/SKILL.md`:** add concise authoring guidance for exact local
   stored callbacks, with a source-guide/example pointer and the proof boundary.
   Avoid copying the Guide's entire explanation or catalog.
4. **Book:** use `src/part2/chapter7/8-functions-as-values.md` as the main exact
   stored-function lesson, a natural extension of binding functions. Keep the
   existing generic identity lesson in `1-func.md` intact unless a directly
   needed clarification emerges. Add concise relevant crosslinks/broad-return
   distinction to `4-closures.md` or another directly related audited section
   as evidence warrants. Retain the Book's `lisp` fence convention; runnable
   new examples must print useful values. Preserve its conversational teaching
   voice and introduction-first order. No Book planning tree.

Binding facts to preserve and explain proportionately:

* `(:function (:number) :number)` describes one fixed signature. It is not
  automatic generalization and a bare `:function` expresses callability without
  that input/result relationship. Unannotated aliases of a proved exact slot
  retain its identity; explicit broad/Any erasure cannot recover exact proof.
* The local offset `2` is a known finite immutable scalar. An arbitrary
  `:number` parameter could be infinity, so it does not establish the same
  arithmetic result proof. Keep mutable/object captures and unsupported
  arithmetic outside that guarantee. Do not claim all numeric addition is safe.
* Calling the exact number slot with a string is a compile-time error, including
  a structurally checked skipped call. A proved stored numeric result cannot
  satisfy an ordinary string return; explicit conversion with `String` can.
  This is bounded stored-result checking, not general ordinary return inference.
* Unknown host results, non-slot ordinary returns and `:any` remain distinct.
  Existing runtime checks may be removed by stripping; exact annotations do
  not fabricate evidence. Returned factory closures with broad `:function`
  are still callable; S03 returned-signature inference is future work.
* Generic named `identity` can instantiate afresh at each direct call. Storing
  it requires one complete signature. Preserve that positive lesson and its
  negative wrong-input meaning; ordinary local callbacks are a different case.
* Do not normalize NE-C05 typed terminal explicit-return emission, ordered
  module JS facts or other recorded compiler boundaries into a new guarantee.
  If relevant, route discoveries rather than quietly hiding the failure.

Applied guidance: source philosophy requires source-only examples and Lykn CLI
instructions, with generated output under target. Source skill requires typed
params, immutable ordinary bindings and `?` for expression conditionals. Book
AGENTS requires `lisp` fences, named source ownership, honest failure routing and
retention of useful generic lessons. LS-05's actual Any/scalar/alias controls
bound prose; the finite-offset record prevents an unsound arbitrary-number
capture claim. No state/lifecycle/public API changes arise in this docs-only
increment; added console output is the explicit reader-facing behavior.

## Checks and evidence

Keep generated files and logs under your own ignored
`target/p21-cc/s02b-ls06`. Do not build source or stage packages. For Public/
browser targeted controls you may read/copy lead's immutable release build at
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-d1c82ab8/export/target/lykn/build`
and use a minimal import map in your own scratch. Its expander SHA-256 is
`d67e1fbdecf897bc923d30e772e862eb87edabe5a5cd3160a6416b151193309f`.

Required focused evidence:

* Actual lesson run prints exactly `[42,42,"42 g"]`; native checked and
  stripped compilation/execution preserve it. Public/browser compile/run plus
  the existing eval-based consumer still return the original three-element
  array. Use Lykn-generated observer code for any supplemental eval checks.
* Run the release Lykn docs wrapper on each changed Guide/skill/Book file,
  choosing the appropriate `--fence lisp` for Book. Record all file/fence
  denominators, intended skips and errors. Lead owns whole Guide/Book/full
  compiler gates; do not duplicate them. A runtime skip is not successful output.
* Check every new/changed runnable fence's claimed output. A zero compile exit
  alone is insufficient for an output claim. Intentional negative snippets must
  be clearly marked as such and independently checked as required rejections;
  do not hide a positive failure by skipping its fence.
* Minimal source mutation controls: wrong exact argument; incompatible exact
  callback result; stored-result versus ordinary return contradiction; explicit
  String conversion positive; preserved generic identity positive/wrong input;
  broad/Any result limitation. Use accepted control shapes, native checked/
  stripped and copied staged Public/browser where relevant. Do not multiply
  probes into a new research project or repair the compiler.
* Search the final diffs for unsupported claims, bad crosslinks, unrelated
  changes and accidental output/consumer breakage. Record changed paths and
  exact file hashes at freeze. Lead handles Git/cited-paths/full/size/mdbook.

Report actual command/exits/stdout/stderr/warnings, not a passed label. Retain
the 6-row slice ledger and explain which LS-06 obligations you addressed;
LS-01–05 evidence stays pinned. You do not close the ledger or parent.

## Return

Write `artifacts/cc-ls06.md` with intake/readback, implementation choices,
focused whole-Book topic audit coverage/dispositions, actual checks and limits,
artifact inventory, retained failures, exact frozen paths/hashes, and a concise
bubble-up/silent-drop account. State what human/operator review and lead gates
remain. Notify CDC when all product edits are frozen. Do not perform more edits
after freeze without explicitly reopening it. No commits, push or publication.
