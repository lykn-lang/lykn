# Arc06 S01 — local plugin onboarding

Status: planned, unassigned; 2026-12-12. [Arc](../arc-plan.md), [ledger](ledger.md).
First implementation candidate, not an issued assignment. Planning baseline is
language `08a20a1a`; confirm exact source lineage and current guides before opening
the implementation prompt. No implementation authorization is implied here.
Artifacts: implementation/review logs and retained failure evidence in this
slice's `artifacts/`, created when produced; shipped guides stay in source.

## User outcome

From an ordinary consumer, `lykn plugin add ../greeter` inspects a separate
provider, writes a valid explicit registration and reports how to invoke it.
After the author's ordinary provider build, `lykn greeter Ada` works. The user
does not hand-write the nested provider structure or calculate asset directories.
Existing v1 providers work; S03's future metadata is not a prerequisite.

## Proposed public contract

- Introduce core `plugin add SOURCE`; this slice accepts a local project path.
  A JSR source reports that route is not yet supported until S02, without edits.
- Proposed selectors: `--package PACKAGE`, `--entrypoint EXPORT`, `--as COMMAND`.
  Infer the sole eligible plugin package and sole advertised CLI export; a
  package basename supplies a valid default command when unambiguous. Never
  derive an unstable name from a checkout directory. Otherwise require the
  explicit selector with available choices. Invalid/core/alias/occupied names
  fail; no silent overwrite or automatic suffixing.
- `--dry-run` reports selections, manifest diff and capabilities without writes,
  source evaluation, build or execution. Exact wording/flag grammar is proposed
  for review at handoff; retain its behavioral obligations if naming changes.
- Resolve SOURCE from invocation cwd, discover consumer root normally, persist
  a project-root-relative path where representable, and preserve space/Unicode
  paths. Workspaces with no eligible package, multiple choices, missing files or
  self-reference get actionable diagnostics and unchanged configuration.
- Static inspection reuses dist's validated source-export/asset admission.
  Reject missing/invalid metadata; do not import CLI code or run provider hooks.
  Add may inspect unbuilt source, but explains that the author must build before
  invocation. It never disguises an unbuilt provider as runnable.
- Generate the existing lykn-project registration, summary fallback and exact
  host-managed asset/context grants. Use no-prompt and env limited to LYKN and
  LYKN_PLUGIN_CONTEXT. No net/write/run grant by default. An explicit bounded
  runtime-grant option must use existing argument validation; policy expansion
  is visible in preview and never inferred from source code.
- An identical repeated add is a byte no-op; a different provider or policy under
  an occupied name fails unchanged. Existing manual registrations continue to
  work. This slice does not add remove/prune/update or change link/unlink meaning;
  show the edited command entry so rollback remains inspectable.

## Implementation seams and edit contract

Add the native command parser in `main.rs`, with a small private onboarding
module rather than more dispatch logic in main. Reuse validated command names,
catalogue/core ownership and static local admission. Keep inspect/plan/write
separate so S02 can reuse the manifest editor without invoking current cmd_add.
Use typed selections and ordinary error propagation, not permissive JSON guesses.

Read project.json once as bytes; parse/validate expected root and plugin schema,
including duplicate keys instead of silently accepting a lossy last value.
Build a proposed complete manifest in memory. Preserve all unrelated values,
registrations and imports; retain existing indentation/order where practical,
and show any necessary formatting change. Do not reuse add.rs's first-text-match
splice without proving it selects the actual root member (nested/string decoys
and an absent imports/plugins key are controls). An identical desired state must
not rewrite bytes. No new dependencies unless justified by the actual editor.

Before writing, compare the original snapshot and reject a changed file. Write
a same-directory temporary regular file and atomically replace only the owned
manifest; handle symlinks/read-only destinations consistently with repo policy.
If final rename succeeded but parent durability sync failed, report committed
state accurately. Failure before activation leaves original bytes and existing
commands intact; don't claim OS-level race guarantees beyond the implementation.
No new tool lock or dependency pin is needed for this local provider kind.

## Verification and acceptance recipe

1. Use the actual installed/test binary to create an ordinary plugin in an
   independent temp project, build/test/dist via public wrappers, then enter a
   separately initialized consumer. Invoke only public `plugin add`, list/help
   and the new root command. Assert distinctive output, context root/cwd/native
   argv, asset access and original child exit behavior. No private JSON seeding
   for the happy path; normal `lykn new` creates the consumer.
2. Repeat from nested consumer cwd and provider path with spaces/Unicode. Test
   unbuilt-source add followed by truthful invocation failure and author build
   recovery. Retain known comma-path limitation with no wider permission grant.
3. Cover multi-package/export selectors, missing/malformed/unsupported metadata,
   invalid/core/alias/duplicate names and wrong source. A harmless provider
   top-level marker must remain absent after inspect/add/preview; do not use
   arbitrary third-party code for the nonexecution control.
4. Assert unchanged bytes on dry run, identical add and rejected edits; preserve
   unrelated config including existing plugin kinds. Exercise malformed and
   duplicate JSON keys, decoy text, missing blocks, observed concurrent edit,
   read-only/temp/rename failures with meaningful native unit/process checks.
5. Verify exact resource/env grants and deny undeclared read/env/write/net;
   preserve consumer-build independence and existing command/link behavior.
   Run focused onboarding/dispatch tests and unchanged applicable full gate.
   Record actual platform/version denominators; obtain new Linux witness before
   claiming parity, without reusing prior CI permissions.

Update `docs/guides/15-lykn-cli.md` and the maintained
local consumer example with the new command, overrides, inspectable result and
build/permission boundaries. Existing manual JSON stays supported. Independent
review must reproduce the public workflow, not just accept parser/unit tests.

## Completion and next slice

All nine ledger criteria require exact candidate evidence and independent
disposition, close and retrospective. S02 starts from this accepted commit;
unresolved edit correctness or policy findings cannot be postponed into it.
