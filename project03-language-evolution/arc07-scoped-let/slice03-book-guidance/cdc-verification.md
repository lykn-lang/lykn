# Independent Book verification

The final local Book pin is
`06b96dac3de4cc48ec2a668996551a80e8a20869` on
`codex/scoped-let-book`, based on observed upstream main
`ee850eab204d43ffe431f9813ba1913495b3e214`. The latter includes
the accepted 0.6 edition metadata. The initial April clone had
18 historic doctest failures. The verified upstream baseline passed
429 doctests against both the pinned release compiler and the
accepted scoped-let compiler, with 19 existing skip annotations.

Author and reviewer ran the real Book doctest command
`lykn test --docs src --fence lisp` with the release-composition
compiler and packages. The reviewer independently reproduced
437 passing doctests, with 19 explicitly skipped snippets, and
read the Chapter 2 sidebar, Chapter 4, navigation and companion
edits. The final prose-only correction keeps every example and
the stable sidebar anchor; the reviewer confirmed the separate
mutation heading, narrow diff and parsed trailers.

CDC reproduced all 437 successful doctests from the exact final
Book archive and inspected the generated tests' actual import of
the release-composition `packages/lang/mod.js`. The compiler
packages and native source are byte-identical to the independently
accepted `fc24b42019d4464d5375557662792cb00732340c` composition.
Focused runs exercised both same-name examples, the explicit
cell update, JavaScript object identity and mutation, the typed
destructuring case, module exports, and shadowing.

The normal mdBook HTML and EPUB build passed with mdBook and its
EPUB renderer at 0.5.4 and the Book's pinned Mermaid preprocessor
at 0.17.1. The Book's locked native preprocessor ran normally.
The combined renderer fetched the Book's existing external license
badge. The author reproduced the badge fetch failure on both
baseline and candidate while network access was unavailable.
The network-enabled exact final run passed, and `unzip -tq`
verified the EPUB. Rendered HTML contains the stable sidebar
anchor, the following sibling mutation heading, and the valid
Chapter 4 link to the sidebar.

Both final Book commits are linear and their raw messages parse
both trailers. The initial Book author's message was normalized
from `02179555` to `c26944f`; exact tree
`60c9cfdf0f71d2a2518b81f673f4201d7aadd95d` was identical.
The clean final worktree contains the separate prose correction.
