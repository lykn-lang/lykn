# Named reader and saved pipeline · Source review 9

Duncan requested the visual comparison in Chapter 13. Local Book commit
6dc45f2 on codex/p21-a02-book adds “Name a pipeline or write a function?”
in src/part3/chapter13/5b-applied-composition.md. The key distinction
is between composing two functions and sequencing a lookup result with
the next function. Either style of declaration can call a saved pipeline.
This comparison leaves the broader API decision open.

## Checked evidence

[Inputs, outputs and logs](named-reader.tar.gz) use the [observer protocol](typed-boundaries.md).
Release 87359a59, native binary SHA-256
`36f67521d898ecc3e1d17f836e87a6146263d100ceee93851f7540ca47b2a1f3`.
From the compiler worktree the release wrapper ran all 559 Book tests
with --fence lisp. The HTML and EPUB builds passed. The new heading,
compiler limitation and trace appear in both. EPUB archive integrity
passed. No standalone whole-Book rerun or publication.

- Group named-review09final contains the six runnable fences. All 24
  route executions passed. Fence 6 compares an explicitly typed closure
  using `>>=` with a named function calling a saved `>=>` composition.
  Both comparisons print true and the final trace is LVLVLL.
- The separately tested comparison.lykn adds the exact named declaration
  from the illustrative fragment to its prerequisites. Native and
  stripped reject the applied signature. Public and browser lack proof
  for the lookup argument. Group named-review09g, named.lykn, narrows
  the failure to an unchecked selection at native emission with a broad
  return type. Both JS routes run that form. See
  [compiler intake](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md).
- Retain all exploratory variants, including the generic wrapper in
  named-review09b, rejected loop variable in named-review09f and
  explicit literal calls in named-review09g. No compiler repair here.

## Optional annotation assistance · initial discussion

Subsequent decision and implementation are recorded in
[return assistance](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/return-assistance.md).
The initial discussion below predates the returns-only decision.

The proposed tool would derive source edits from checked definitions,
preview them and use the formatter to print them. No flag or implementation
decision. Omitted arguments already mean zero parameters. Never invent
binders from free names. Preserve explicit annotations and distinguish a
function returning a function from a function taking the returned
function's arguments.

In named-review09c bare parameter names fail and zero-argument shorthand
runs. In named-review09f, compare nan.lykn and checked.lykn. The former
returns NaN. The latter adds an empty argument list and a number return
contract. Checked native, public and browser throw, while stripped native
returns NaN. Requiring only a JavaScript type would therefore be unsafe.
Check every return against the actual contract before offering an edit.

Packet SHA-256
`8fd3ffa4c2cd1334bca5f7fac3d8311b83974086432b62744e5cf6120f724e97`.
