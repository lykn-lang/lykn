---
project: project08-maintenance
arc: arc03-cli-cleanup
status: planned
version: "0.1"
planned-release: null
depends-on: []
related: [project08-cli-plugins, project02-language-toolchain-alignment]
---

# CLI cleanup from book review

## Capability and authority

Record and resolve the concrete CLI usability findings from Duncan's
2026-12-14 review, without losing them inside the larger architectural change.
This is a finite initial review batch: the two findings below and their affected
guidance. It is not an indefinitely open implementation arc. New findings may
amend the batch explicitly or receive a later finite slice/arc.

Duncan first requested this maintenance arc, then explicitly expanded the CLI
plugins project to convert Lykn's commands, subsequently allowing a retained
compiler/binary-bound subset. [Project08 CLI plugins](../../project08-cli-plugins/project-plan.md)
therefore owns the conversion, its mechanisms and chapter rewrite. This arc
keeps intake and cross-project delivery reconciliation; it does not duplicate
their implementation or start an independent CLI redesign. Planning only; no
source/book mutation, CC prompt, remote update or independent acceptance here.

## Initial findings and primary delivery owners

| ID | Reported / desired behavior | Primary owner and verification |
|---|---|---|
| CLI-01 | Replace `lykn run mdify.lykn input.md` and its `-o output.html` form with `lykn mdify input.md` and `lykn mdify input.md -o output.html` | CLI plugins P08-20/proposed Arc11 owns actual generated setup, own-project support and scoped file access; P08-21/Arc12 aligns the book. Run both invocations and assert stdout/file bytes after the documented setup |
| CLI-02 | Root help currently lists native commands in declaration order; all commands must be alphabetical | CLI plugins P08-17/proposed Arc07 owns the common alphabetic core/shipped/project catalogue and nested shipped help. Compare actual complete displayed command order, including help and a registered plugin |

The [source-grounded assessment](../../project08-cli-plugins/artifacts/research/cli-core-and-shipped-plugins.md)
pins release1435a806/bookc76ab71 and distinguishes observed limitations from
proposals. Today's installer and launcher explicitly refuse a provider in its
own consuming project. CLI-01 is consequently not a two-line prose correction.
The mdify lines are in Chapter36's `1-the-project.md`; its `7-together.md` also
teaches the old invocation. Chapter30's full CLI rewrite and related Chapter31
deployment wording must agree with the selected interface.

## Delivery sequence and non-duplication

1. Parent CLI project agrees the core boundary and provider contract; no choice
   is silently delegated to an implementation context.
2. Its Arc07 delivers alphabetical discovery with the first shipped plugin.
   Reconcile CLI-02 with that actual accepted source and guidance.
3. Its Arc11 delivers ordinary project-owned commands and the mdify workflow;
   Arc12 delivers coherent book/system composition. Reconcile CLI-01 and both
   chapters against the actual accepted entrypoints, not proposed spellings.
4. Perform this batch's own row walk and cross-project composition check,
   retaining any remaining user decisions and explicit residual owners.

No local implementation slice is opened for these already-owned findings.
Prepare one only if new cleanup has a distinct deliverable not owned by the CLI
project; otherwise consume and check the owning slices' delivered results.
Do not duplicate their source edits or manufacture a maintenance acceptance
from a planning link. Detailed implementation/slice sizing belongs to the
primary owner once the design is agreed.

## Acceptance and re-entry

[Ledger](ledger.md) rows remain OPEN. Verify actual integrated source/help,
generated setup without nested JSON editing, both mdify outputs, permission and
argv/cwd behavior, and affected rendered documentation using the owning
project's applicable evidence. No implicit `-A`, shell fallback, assertion
weakening or replacement of a tooling fix with prose. Preserve historical
plugin/book acceptance and reported failures with their original inputs.

Duncan holds hands-on UAT until conversion and rewritten guidance are ready;
this intake does not resume it. Further review can add concrete findings while
that hold remains. CDC owns routing/design reconciliation with Duncan; a new
implementation assignment or external GitHub action needs its own applicable
authority. All authored helpers remain Lykn; no Python execution is permitted.

## Version history

- v0.1 — 2026-12-14: Duncan requested CLI-cleanup intake during book review.
  Recorded CLI-01/02 with real primary owners in the explicitly expanded CLI
  project; no competing refactor, implementation assignment or acceptance.
