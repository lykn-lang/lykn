---
project: project08-maintenance
slice: slice07-live-dist-outputs
status: closed
planned-release: null
depends-on: [slice04-source-module-imports]
---

# Stage JavaScript from current package inputs

This maintenance slice owns the [warm dist finding](../project-plan.md#follow-up-from-source-module-imports).
The Operator asked to address it after publishing issue #11. Work is local
on `codex/lykn-live-dist-outputs` at the integrated source base
`f0504067475ba9772b7a861082e1bab8774624e3`. The source checkout is the
existing managed Lykn task worktree. Issue #11 is closed as completed.
The planning close is public at `d2e60aad`.

## Reproduction and boundary

Using the released merge's real CLI, CDC built a package containing
`nested/removed.lykn`, `nested/stays.js` and a live exported entry. After
deleting only the unreferenced Lykn source, both warm build and dist
succeeded. The old `nested/removed.js` and its declaration remained in
build. Dist copied that old JS and generated a fresh declaration stub.
The preserved input stayed runnable. Scratch witness
`/private/tmp/lykn-orphan-baseline.mmuYnm8a`.

Stage cached JS only when a current source owned by the member produces
that output. Cover runtime and tooling's shared route and the macro
stage that reuses warm output directly. Preserve authored JS and assets,
current Lykn bodies, valid manifests, and declared nested ownership.
Document that staging selects current authored inputs. The local build
cache also hosts explicit compile output, so a staging repair does not
recursively delete existing intermediate files or invent an ownership
manifest. Broad export validation and cache garbage collection remain
separate changes.

Use [ledger checks](ledger.md), real workspace fixtures and final
`make check`. The assignment and independent review use the same
contributor settings selected for #11. Source delivery is a verified
local candidate. Publishing this separate maintenance change has its
own authority.

## Verified local delivery

The implementation at `02070b35` passed independent review. The final
head `bd47c3e9e46823e4e49c9e8ca3050356a859028f` adds a CLI guide copy edit
with the same implementation. The independent reviewer confirmed the
source evidence carries forward. The full gate passed on the final head.
[Closing report](closing-report.md), [verification](cdc-verification.md),
and [reproduction](artifacts/reproduction-and-verification.md).
