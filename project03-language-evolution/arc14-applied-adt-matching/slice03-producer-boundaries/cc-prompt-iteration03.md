# L3.3 iteration 03 · reconstruct from a captured number

The second checkpoint checked the Public/browser origin repair against a
fresh staged expander at `c57040907863f41a64036cb3e9a8bf9492cd4e934db5d43f2834cd236552ca58`.
Retain its positive and negative origin probes during this round.

Use one plain immutable name captured by a module-local Source `bind`.
The admitted guard uses the actual intrinsic operators for JavaScript
type and strict self-equality. It verifies that the same name has type
`"number"` and that it equals itself. NaN fails the second test. Seed
number evidence only for the direct single payload of the qualified
constructor in that successful branch. Keep the typed bind and
constructor's normal type and owner validation.

The checker should require the same binding at the type test, both
operands of self-equality, and the constructor. No proof is obtained for
a shadowed operator, a different name, a second property read, the
fallback branch, or an arbitrary call result. Preserve dynamic `:any`
behavior outside this bounded proof. Verify a surviving alias to the
original case separately from the fresh reconstructed case.

The native CC owns the Rust construction checker. The Public CC owns
the JS construction checker and its existing focused tests. Coordinate
on exact source, normal output, missing-NaN and false-branch diagnostics,
and the lexical identity control without editing the other CC's files.
Use fresh actual native/emitted/build/dist inputs and independent Sol
review. Include a getter that returns a changing value to show the
capture happens once, and run native with and without assertions.

Pair a runnable Lykn Book example with the supported scope. Avoid
changing the release branch, widening the scope into function-result
inference, or merging unrelated native opacity repairs. Read the source
AGENTS, the relevant Lykn guides and domain guidance. All authored
research, runner and evidence helper code is Lykn. No Python execution
is permitted. Keep promotion on hold.
