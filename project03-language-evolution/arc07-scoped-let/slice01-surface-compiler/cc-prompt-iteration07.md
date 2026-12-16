# Restore JS kernel transport and legacy let test coverage

Work from clean `codex/scoped-let` at
`3cc670e35edf0d1c42ddb93477f0af65d1ccd22c`. Read the governing
[design](../artifacts/scoped-let-design.md), [plan](slice-plan.md),
[ledger](ledger.md), and [exact prior gate results](cdc-verification.md).
SC-03 and SC-05 remain open. With fresh package outputs, `make check`
passes build, Clippy, fmt, syntax and Rust. JavaScript corpus had
1,669 passes, 75 steps and these three failures.

| Failing case | Required disposition |
| --- | --- |
| `test/expander/binding-projection.test.js` · transport installs shared occurrences independently and restores real requests | Preserve sanctioned kernel marks and other recognized compiler identities through the scoped-let raw-role prewalk. A new object returned for every list loses WeakMap/WeakSet marks and turns a sanctioned `const` into a strict bare-kernel error. Prefer reusing unchanged nodes and preserving the existing marks/identity contract on any rebuilt node. Keep the existing test and its actual compiled behavior. |
| `test/expander/as-pattern.test.js` · as: whole-and-destructure with let | Preserve whole-and-destructure behavior in the raw kernel context. The old test uses bare legacy kernel `let` under the lax expander. Use the applicable explicit raw dialect or `kernel:let` route, and keep the two generated binding assertions and real semantics. If the supported raw path still fails, repair its preserved operation roles rather than dropping coverage. |
| `test/expander/dd58-strict.test.js` · bare const/let/var diagnostic | Keep the old assertions for `const` and `var`. Give bare `(let x 1)` its own assertion for the already-approved legacy-shape diagnostic with the escape and valid surface spelling. Also retain the existing kernel escape controls. |

Own only the narrow public JS raw-role/mark correction, its byte-identical
tracked mirror, and these affected focused tests. Do not change the
native runtime semantics, scope design, source base or API beyond the
existing correction allowance. Re-run the three real original tests
and focused scoped-let JS cases after rebuilding public artifacts.
Ensure the explicit raw `for`, raw kernel patterns and object-key,
nested defaults and empty-body tests stay green. Report actual exits
and exact Git SHA promptly. Run the full required gate on the final
candidate; independent review verifies changed role transport and any
retained evidence.

Use existing Git identity and hooks, exact-path local commits and two
contiguous co-author trailers, verified by `git interpret-trailers --parse`.
Preserve all previous SHAs and results, with no unauthorized rewrite,
rebase, integration, push or publication. Use Lykn for authored
research helpers, scripts, orchestration, validation, evidence
processing, JSON and command construction. Shell is for direct
invocations and simple filesystem lifecycle. No Python execution,
fake substrate, added permissions, or safety bypass is authorized.
