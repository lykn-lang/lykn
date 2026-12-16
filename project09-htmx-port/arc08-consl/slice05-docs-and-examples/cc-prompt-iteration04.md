# Slice05 iteration04: Operator threading layout refinement

Duncan reviewed the examples positively and specifically requested log-lines
for all double log calls in examples/surface/threading.lykn. Root inspected the
exact current file and identified TWO actual consecutive execution pairs. This
preserved refinement applies only to those two bodies, within the same selected
CC/reviewer roles, worktrees and original Slice05 scope.

## Exact edit and preservation

Replace the top-level city/missing pair by:

```lykn
(consl:log-lines
  #a(
    (template "city: " city)
    (template "missing: " missing-city)))
```

Replace the two calls INSIDE the existing when-let Some body by:

```lykn
(consl:log-lines
  #a(
    (template "value present: " v)
    (template "doubled: " (* v 2))))
```

Keep the existing when-let binding/condition, surrounding authored alignment and
comments. These are complete label/value scalar lines; the original values are
known scalar city/missing and numeric42/84. This explicitly requested scalar
rewrite is the bounded exception to the ordinary variadic-call preservation
rule. Do not generalize it to objects, variadic event/error entries or other
native formatting contracts. The visually adjacent if-let calls are mutually
exclusive branches, not double calls in one execution; retain branch behavior.

Preserve the full-file pre-existing `str is not defined` failure, which occurs
before these bodies. No threading/ADT/core fix is authorized. Independently run
the TWO exact edited bodies as real staged package-name excerpts with scalar
inputs, against the old native console two-argument bodies. Include missing
undefined/null rendering as appropriate, and the exact42/84 labels. This proves
the changed body output, not whole-file runnability. Run actual lykn check/lint
on threading.lykn. Use genuine native values and real package output, no fake
console, substitute Some/None implementation or second language interpreter.

## Review record and continuing work

Root reports the other reviewed example layouts approved in substance. The exact
seventeen-file candidate packet remains frozen and is not a #10 golden repin;
threading is a separate legacy specimen outside those seventeen. Record this
specific user-requested refinement and exact final threading hash in the existing
layout-review/reproduction artifacts. Continue all other guides/Book batches now.

Root also supplies all33 real successful native oracles for the language docs'
old paired-output cases: target/root-native-before/doctest-output-sites.out,
paired-output-baseline.out and paired/ under
`/private/tmp/lykn-arc08-doc-baseline.ZiaDZ0pw`. README block1 passes with scoped
managed local build access. Guide00 block96 depends on its immediately preceding
macro-when fence; that exact combined article sequence prints `it works` and
exits0. Preserve its continuation context rather than treating the unbound
standalone when as a migration failure. The Book baseline has ZERO replaced-
console/eval output checks and only one generated JS-pair file; ordinary Book
compile-only batches need not stall on those source-guide-specific33 risks.

Read this full refinement and record the concise supplement in reproduction.md.
The initial prompt and iterations01–03 remain preserved. All four CD rows,
complete native/fence/build/full-source gates, exact final source/Book pins,
independent review and no-repin boundary remain unchanged. No Python execution
or authored JS/Node/Ruby/etc; all helper/orchestration/validator/evidence/JSON/
command logic in Lykn, native shell direct invocation/simple lifecycle only.
No mocks/fake logger/CLI/services/harness, Git identity change, additional
integration, remote action, publication or later arc. You are not alone;
preserve the human-reviewed files and unrelated work.
