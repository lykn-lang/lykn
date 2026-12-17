# CC assignment · Arc08 S03

Own only mutation guidance and the surface mutation example in
`/private/tmp/lykn-p03-grouped-forms.OUtn68bP/lang` and the relevant mutation
chapters in the sibling Book task branch. CDC tests the actual Book rendering
in the in-app browser. A separate reviewer independently checks behavior and
composition. Preserve other contributors and upcoming Arc09 binding work.
Read the slice plan, ledger and this prompt in full; read the parent Surface
proposal and accepted compiler/formatter verification before edits. Read
both source and Book AGENTS, the relevant guidance and the exact affected
source/Book sections in full. Earlier Book gate recipes are in Arc07 S03
independent verification.

Add a small runnable `examples/surface/grouped-mutation.lykn` or a comparably
clear existing surface example that executes both forms. Show later writes
observing earlier state and a `multi-swap!` clause using updater arguments.
Teach both group forms in the mutation sections of
`docs/guides/00-lykn-surface-forms.md` and `skills/lykn/SKILL.md`, and reconcile
adjacent mutation guidance where needed. Describe ordered completion,
statement positions, ordinary field and cell targets and failure behavior.
Keep real focused examples and `make check` green.

In Book `src/part8/chapter38/4-render.md`, group the four anchor field writes and
explain why they read together. Preserve element construction, append and
listener sequencing. In `src/part8/chapter36/3-parser.md`, group the append and
cursor swaps and explain why order matters. Repair existing syntax needed for
the selected parser to execute: a named heading marker for the regex capture,
supported method receivers for trimming and fence checks, and the nullary
`Empty` value. Match the parser excerpt's heading, fenced text, and blank-line
output using the actual listing and variant definitions. Its other referenced
parsers are outside those example inputs. Use the Book's existing lisp fences.
Baseline HTML/EPUB built with mdBook and mdbook-epub 0.5.4 and Mermaid 0.17.1
under `/private/tmp/lykn-p12-a01-tools/bin`. The combined build fetches the
existing external badge. Doctests run with the exact accepted candidate CLI
and built language packages. For actual browser verification the CDC already
prepared the baseline renderer and independent fixture case.

Record final commands and counts in scratch and commit the reviewed language
and Book files separately with explicit paths and both AGENTS trailers.
No remote action. Research tooling is authored in Lykn and shell/CLI is used
for direct invocation and simple file lifecycle only. No Python execution,
wrappers or alternative scripting-language research tools are authorized.
