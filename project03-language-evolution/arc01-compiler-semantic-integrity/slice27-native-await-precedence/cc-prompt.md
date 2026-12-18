# Bounded native await precedence assignment

Luna 6 High CC. Source home `.worktrees/contract-predicate-lowering`,
branch `codex/native-await-precedence`, exact green
`16b2ff53f7bb21c3d9dd1aae8e786387df022c19`, tree
`1eed8efac6c5791f185a7716e715b21213bc385c`. Sol 6.1 High reviews
independently after source and build leases return. Root owns Git
commits and remotes. Read AGENTS.md, Rust guidelines (anti-patterns
and applicable core idioms), testing validation, JavaScript/Deno
guidelines for public test work, and skills/lykn/SKILL.md and
the relevant Source guide. No Python execution is permitted.
Research helpers, orchestration, validators and evidence processing
must be Lykn. Use shell only for direct invocation and file
lifecycle. Generated output is ignored under target/.

## Contract and recommended writer change

`crates/lykn-lang/src/codegen/emit.rs` dispatches await while
dropping parent_prec. emit_await invokes emit_expr with zero.
emit_ternary uses precedence 3; emit_binary uses the existing
precedence table and passes its level + 1; computed member and
method receiver pass 20. The exponentiation entry is 15.
Public compiler emits an ESTree AwaitExpression. The raw kernel
tree already contains the intended operand.

Make await honor both sides of precedence. Use a unary precedence
context for its operand, stronger than binary/exponentiation, and
group the entire await when used in a tighter context or as an
exponentiation operand. JavaScript disallows a bare unary await
on the left of exponentiation; grouping both exponentiation
operands as needed is sound. Existing ternary and binary emitters
already honor their context. Explicitly handle lower-precedence
assignment (including compound), arrow/async arrow and yield/yield*
operand forms whose writers currently ignore parent precedence.
Use semantic form heads, including the A6 binding-role distinction.
Reuse the existing writer grouping rather than generated-text
rewrites. Preserve ordinary `await fetch(url)`. For construction,
pass an appropriate constructor context so `new (await candidate)(...)`
uses the resolved constructor. Avoid broad unrelated precedence,
validation, grammar or expression-lowering rewrites. CC may choose
a more cohesive private implementation within this contract.

## Verified baseline and discriminating tests

Root's exact released red captures are under
`target/s27-await-baseline/`. Inspect all six valid families and
the prior S14 original precedence.lykn. The first consumer probe
used an unsupported kernel method syntax; retain it as historical
and use consumer-corrected/consumer.lykn. Public, browser and
native kernel JSON through public writer establish the intended
values. Reproduce the frozen Sources before dependent changes.

- operand.lykn selects both conditional outcomes and lazy logical
  or, and and nullish outputs. Expected ["left","right",3,4,5].
  Add a bounded branch effect/rejection identity and plain await
  control that demonstrates the selected promise is awaited.
- consumer-corrected/consumer.lykn uses awaited object member,
  receiver-preserving computed member call and computed callable.
  Expected [41,"1-2",9]. Test kernel method receiver too where
  supported by writer unit tests.
- power.lykn awaits exponentiation and consumes await as both
  exponentiation operands. Expected [8,9,16].
- low-operand.lykn awaits an assignment, a normal arrow and an
  async arrow. Expected [5,5,7,8]. Include a compound-assignment
  case using supported kernel syntax; keep assignment result and
  stored promise identity/values observable.
- constructor.lykn constructs the awaited Date, expected 0.
- yield-operand/yield-operand.lykn awaits the resumed yield value
  in an async generator. Expected ready and 7, both done:false.
  Add yield* coverage where the exact generator shape is supported.

Reuse existing async-expression-values fixture/tests
(`crates/lykn-cli/tests/async_expression_values.rs`,
`test/forms/async-expression-values.test.js`). Maintain all five
previous fixture oracles and real invocation flags. Add focused
native writer unit tests for precedence and readability.
New Source fixtures go under test/fixtures/async-expression-values.
No new packages, runtime dependencies, public API or Book change.
If another existing unrelated writer defect appears, retain exact
evidence and tell root. Do not patch generated JavaScript or weaken
an oracle. The user authorized repair of await's precedence, not a
full compiler rewrite.

Run focused native and public regression tests plus canonical
make check with a unique precreated absolute M6 receipt directory.
Preserve raw failures and corrected results. Reproduce checked and
stripped native, public/browser, kernel JSON through public writer,
fresh embedded where applicable. Include actual S14 transport and
bundle checks in independent gate. Report exact changed paths,
counts, observations and source/build lease return. No remotes.
