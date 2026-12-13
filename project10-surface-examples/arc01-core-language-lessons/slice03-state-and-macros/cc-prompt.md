# Implement the state and macros examples

Read this assignment, sibling slice plan and ledger and source
`AGENTS.md` in full. Read the relevant Project 10 source-inventory rows
and the checked PAIP provenance. Read all four complete LFE originals
`object-via-closure.lfe`, `internal-state.lfe`, `core-macros.lfe` and
`gps1.lfe` from `~/lab/lfe/lfe/examples/` at LFE
`0aa820e93bb592a821fe0a50b1db7e8926e56b30`. Preserve authorship, origin
paths, pin and applicable notices. The two PAIP-derived files carry both
LFE and PAIP lineage and the applicable MIT notice, based on the pinned
`clos.lisp`, `gps1.lisp` and LICENSE linked in the inventory. Read the
repo Lykn skill and pertinent sections of the surface forms and functions
and closures guides, and anti-patterns for state, scope and native calls.
Use the accepted Goldens for formatting precedent.

Own only the four new files below, in the existing managed task worktree
`lykn-project10-surface-examples/lang`, branch
`codex/project10-surface-examples`, at
`9be05b5fac0b6baf5cfa204ca99512560b3863cc`. Check the current source pin and
clean workspace. Other work exists; do not revert or edit anyone else's
paths or the seven accepted golden sources. No new infrastructure, package,
service, compiler or formatter feature, test harness, compatibility layer
or dependency. Discard and report an example if its portable route actually
needs new infrastructure. Use Lykn for any authored helper, validation,
orchestration, evidence-processing, JSON and command-construction logic.
Shell is for direct commands and simple lifecycle. No Python execution,
mocks, second implementations of substrate behavior, Git identity
changes, integrations or external actions.

## Implement four standalone lessons

- `examples/surface/closure-objects.lykn` uses a fish factory whose methods
  close over species, caller-supplied ID and child IDs. Use native objects
  holding methods and return a new parent and child on reproduction.
  Keep identity and original child state intact. Use fixed IDs instead
  of entropy. A Carp parent with ID `carp-1` moves 12 feet and produces
  child `carp-2`; print one JSON line
  `{"parent":"carp-1","movement":"The Carp swam 12 feet!","originalChildren":0,"updatedChildren":1,"child":"carp-2"}`.
  Derive these values from the factory and returned state. Keep object
  methods, wrapped nested expressions and query methods readable.
- `examples/surface/account-transitions.lykn` ports the closure snapshot
  half of Internal State, using integer cents. Expose the name/balance
  and actions via a small object of closures or a consistent local
  command dispatch. Actions return new snapshots. Interest is a fixed
  600 basis points with cents rounded down. On 10000 cents it yields
  10600. Deposit 2500, withdraw 3000, and reject a withdrawal larger
  than the available funds, retaining the observable post-withdrawal
  snapshot. Print one JSON line
  `{"original":10000,"withInterest":10600,"afterDeposit":13100,"afterWithdrawal":10100,"rejected":true,"balanceAfterRejection":10100}`.
  Use a clear result for rejection. Keep amounts in whole nonnegative
  cents within the small example domain; never treat a negative
  withdrawal as a deposit. The old LFE process half stays out.
- `examples/surface/short-circuit-macro.lykn` adapts the source's
  short-circuit control idea using a same-file macro with quasiquote
  and rest/body splicing. Suggested shape is `(macro when-and (first
  second (rest body)) \`(if (and ,first ,second) (block ,@body)))`.
  Demonstrate both the skipped second operand/body on a false first
  operand and the executed operands/body on true. Use an existing cell
  or another small local effect log. Print exactly
  `["false first","true first","true second","first body","second body"]`.
  This must exercise the actual macro and actual effect order.
- `examples/surface/goal-planning.lykn` adapts GPS into a bounded
  educational precondition/add/delete planner. Use explicit facts,
  operations and trace. Prefer a simplified school fixture with at
  most one producer per fact, backward precondition resolution and
  a local active-goal guard. Use no process dictionary, general
  solver infrastructure, time or external inputs. Simplify the
  source fixture to `telephone-shop`, `shop-installs-battery`, and
  `drive-son-to-school`; the last action adds school and removes home.
  An already-satisfied goal has an empty trace, a well-seeded problem
  records those three actions in order and removes home, an absent
  prerequisite returns null, and an actual two-goal cycle returns null.
  Print one JSON line
  `{"already":[],"solved":["telephone-shop","shop-installs-battery","drive-son-to-school"],"removedHome":true,"unsolved":null,"cycle":null}`.
  Derive every value from the planner. Document the simplification
  and use bounded fixtures instead of expanding this into a search library.
  Prefer one small recursive flow that threads state and returns null
  on failure without publishing any failed partial plan.

Use named typed functions and hand layout consistent with the reviewed
examples. Put the real repo-root `lykn run FILE` command in each header.
A known compiler advisory does not justify inventing an infrastructure
change or suppressing warnings with fake uses. Keep resulting diagnostics
visible. If a source-native equivalent improves portability and preserves
behavior, use it and state the decision.

## Verify and return

Use the real release CLI at
`/private/tmp/lykn-p10-starter.Tzl6i6ac/candidate-clean/target/release/lykn`
(compiled from the unchanged engine), Deno 2.9.6 in
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime` on PATH, and a
private DENO_DIR. Execute check, lint, and run for each file with actual
exit, stdout and stderr observations. Exercise the same-file macro through
the real CLI. Preview format in stdout mode only and check that hashes
stay identical. Do not adopt formatter output. Use `git diff --check` and
commit precisely the four allowed paths locally with both required trailers.
Send exact source SHA promptly, followed by commands, results, layout
comparisons, CM-01–04 dispositions and Arc 01 bubble-up. CDC runs full
`make check` separately. Operator layout acceptance remains pending.
