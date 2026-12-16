# Full-stack findings → Lykn planning owner

2026-12-16. Prepared by Sofie for Duncan to pass to the GPT working in lang.
Receipt, implementation assignment and independent acceptance are not claimed.

## Start here

Read [the intake and runnable repros](README.md), then the permanent entries in
[the discovery register](../discoveries.md#full-stack-intake--2026-12-16).
There are **seven new IDs and two supplements to existing IDs**:

| Priority | Discovery | Requested next action |
| --- | --- | --- |
| First | D-2609-JSCF (DX04 supplement) | Typed tail `throw` produces invalid JS; consume the reduced source and runtime failure under the existing compiler finding. |
| First | D-2612-TGRD (DX03) | Decide/correct non-tail guard classification inside `try`; native check rejects the retained two-branch behavior example. Related W2HF concerns expression-position rejection and is not automatically this repair. |
| First | D-2612-ADCF (DX01) | Reconcile add's owning project config with Deno discovery; retained negative and positive controls reproduce the difference. |
| First | D-2612-DIST (DX02) | Decide dependency ownership and staging contract for root imports; retain actual relocated execution as acceptance. |
| Then | D-2609-UNUS (DX05 supplement) | Minimal member read warns `person` unused and prints Ada. Reuse the existing diagnostics entry. |
| Then | D-2612-NAPI (DX07) | Consider native dependency setup/doctor diagnostics using actual config and scoped permission paths. Design gap, not a demonstrated native-runtime defect. |
| Then | D-2612-PTST (DX08) | Check generated provider tests against the intended testing version; template pins 0.5.2. No incompatibility claim or automatic version bump. |
| Docs | D-2612-BDIR (DX10), D-2612-HDRS (DX06) | Coordinate with existing Project02 Arc16/book ownership; directory compile fails, keyword header keys change spelling intentionally. |

Please select concrete existing maintenance/compiler/docs destinations and retain
the permanent IDs there before marking new rows routed. Do not create a competing
full-stack project in lang: Mycelium Project07 owns the app and Chapter39 draft.
Return the accepted destination/revision and supported user-facing recipes so
that project's first arc can consume them. A new optional plugin may eventually
package proven repeated work; it should not conceal compiler or config failures.

## Boundaries and evidence

- Native source baseline: `release/0.6.x` at
  `c12e0da7373079be16b7f06a6cf45687a486242c`. See [provenance](provenance.md)
  for binary hashes. Current 0.7.x/0.8.x and public JS backend applicability
  were not tested. Preserve backend parity obligations during any repair.
- New repro checks are author reruns with captured exits, not independent CDC.
  The prior HTTP workflow passed 35 assertions; no browser DOM acceptance.
- User constraint: Lykn sources/helper tooling and real `lykn` commands, no
  npm/Node executables, no Elixir. Deno resolution of npm registry packages and
  native Node-API compatibility are allowed. Write investigation tooling in Lykn.
  No Python execution is permitted. Keep compiler-generated output untouched.
- Project06 GPT owns Mycelium recovery/reactivity. Its packet is
  `project07-full-stack/artifacts/coordination/project06-feedback.md` in the
  sibling Mycelium planning worktree. Do not duplicate its renderer/runtime work.
- This handoff requests backlog intake/triage; it does not grant integration,
  publication, push or release authority. No source repair was made here.

The planning worktree has concurrent Project09 work and diverged from its
remote at intake. Preserve its work and follow the repository's current branch,
worktree and explicit-path commit instructions before implementation.
