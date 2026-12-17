# D05 paired Book independent reader preflight

2026-12-17. Read-only review of the uncommitted §§10.3–10.4 draft on Book
parent2ed0e4f, before compiler candidate freeze. Read both full pages, their
complete diff, rendered HTML and packaged EPUB chapter text, and actual existing doctest source
semantics. This is reader/preflight feedback, not final candidate acceptance.
No Book/source/planning edits, Python, CUA or fabricated execution evidence.

The new examples/prose correctly teach qualified owner+case selection, a
separately proven native constructor-family subject, an explicitly open :any
subject with a wildcard, wrong-owner/plain-record rejection, typed nested
owner selection, false-clause-guard continuation and repeated reads across
distinct attempted clauses. Named annotation guards are not claimed as
implemented. The matching identity check is correctly described as surviving
stripped assertions. No content finding in those parts is outstanding beyond
their required real candidate execution, including the direct closed producer.

Reported one actionable migration gap: the final two §10.4 fences still used
bare Filling/Fruit case construction/patterns and a consl import. That teaches
the temporary inactive-flat checkpoint path beside the newly qualified lesson.
Root agreed to qualify those within the authorized two-file Book scope, remove
the package dependency from that page and reconcile the real native error/
warning spans. This is pending the revised draft and stable compiler.

## Actual docs-runner evidence boundaries

Read crates/lykn-cli/src/doctest.rs and the native test command, rather than
assuming Markdown fence annotations imply runtime execution:

- Plain lisp plus an adjacent text block compiles with the actual Public lykn
  entry, evaluates emitted JS, captures console.log and asserts trimmed output.
  The initial draft's first three complete examples take this path.
- A plain lisp fence without an output block only asserts compilation returns
  a string. The initial retained Filling negative and Fruit runtime example
  take that compile-only path. A five-fence green count therefore would not
  prove their native diagnostic/warning/runtime claims.
- `lisp,compile-fail` asserts that the Public compiler throws. Public does not
  acquire native coverage analysis under D05, so this cannot verify the native
  non-exhaustiveness example. Use the separate real native check/compile oracle.
- `lisp,run` currently still takes a placeholder compile-only branch in the
  implementation, bypassing even adjacent expected-output evaluation. Keep
  executable examples as plain lisp with text expectations. This pre-existing
  runner limitation is disclosed, not proposed as a D05 compiler change.
- The docs runner is Public compilation, not native checked/stripped or actual
  maintained kernel-writer evidence. Those require the separately issued D05
  matrix. No coverage-policy parity is inferred from a runtime match pass.

Both initial rendered EPUB chapter bodies preserve the shown examples and
explanations. Independent unzip-tq reports no archive errors. These are textual
draft-render checks, not visual layout or final corrected artifact acceptance.

These observations were sent promptly to root. Final review must read the
revised pages and final HTML/EPUB text and join real Book fences, native
coverage/diagnostic checks and checked/stripped runtime to exact candidate
commits. The current render is only the initial draft at
d05-root/book-render; no final artifact or visual layout claim is made here.
