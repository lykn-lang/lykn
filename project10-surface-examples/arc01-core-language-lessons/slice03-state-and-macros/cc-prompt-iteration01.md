# Correct archive provenance in the reviewed source

Independent review of candidate `48a64b1a9824faeaa1ec039509c61b8f0bcae222`
found a copyright attribution error in the closure example. CDC also
confirmed the need to retain both the original PAIP source copyright
and the pinned distribution notice in each affected derivative.
Carry forward the source branch, prompts, scope and acceptance gates.

Change comments only in these three files:

- In `closure-objects.lykn`, use the locally pinned LFE original's
  `2013-2020 Duncan McGreggor` copyright.
- In `account-transitions.lykn`, use Norvig's 1991 copyright from
  `clos.lisp` for the source lineage and retain the separate
  2018 copyright in the exact MIT notice.
- In `goal-planning.lykn`, retain the 1991 source copyright and
  correct the MIT distribution notice to the 2018 copyright at the
  pinned PAIP license. Label each of the two PAIP notice blocks
  `MIT License (PAIP source)` in the corresponding source file.

Preserve all executable bytes and all other sources. Verify the diff and
the real check/lint/run commands for the affected files. Commit only the
three allowed paths locally, with both co-author trailers and normal
hooks, and report the exact SHA. Independent review rechecks provenance
and behavior. CDC runs the full gate at the exact pin. Operator layout
review remains pending.

Use Lykn for authored helper, validation, evidence-processing,
orchestration, JSON and command-construction logic. Use shell only for
direct invocations and simple lifecycle. No Python execution, mocks,
new infrastructure, Git identity changes, external actions or adoption
as #10 goldens.
