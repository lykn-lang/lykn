---
slice: slice03-native-test
arc: arc08-developer-command-plugins
project: project08-cli-plugins
status: planned
version: "0.1-draft"
---

# S03 — native test (draft, not issued)

[Arc](../arc-plan.md), [proposed ledger](ledger.md), [draft prompt](cc-prompt.md).
Prepared during S02's old-base gate under root's explicit planning authority.
No execution until S02 acceptance, root's clean rebase/current source receipt,
and root review of the absolute-operand disposition below. Current task source
is S02's uncommitted New candidate atop3c4c; new release target1f538e. Exact
execution commit/tree will replace this draft checkpoint before issue.

Deliver a real returning native Test registration while preserving actual
corpus/docs/compile-only/config/permissions/output/compiler boundaries. Source
inspected: complete old cmd_test and owned helpers, doctest runner and resource
selection, TestCompiler bridge, config's effective services, existing docs-mode
and scaffold controls. New service helpers extend explicit-cwd lookup across
library/binary, preserve old no-argument APIs, and reuse existing merge/writer.
Doctest is binary-owned, so its status-return refactor needs no public-library
compatibility adapter. No compiler/grammar/JS-driver rewrite or new harness.

Nine intended source paths: crates/lykn-cli/src/main.rs,
src/command_host/{mod.rs,native/mod.rs,native/test.rs}, src/config.rs,
src/doctest.rs, tests/native_test.rs, plus README.md and
docs/guides/15-lykn-cli.md (src/tests paths under crates/lykn-cli). TestCompiler
and frozen Lykn driver/resolver files are read-only dependencies.

## Pre-existing absolute staging defect — OPEN disposition proposed to root

Immutable3c4c main.rs::compute_compiled_path strips leading `.` then calls
`out_dir.join(logical_source).with_extension("js")`. An explicitly absolute
source replaces out_dir under PathBuf::join, so output can land beside source.
This is a source-attested pre-existing source-only hygiene defect, not desired
API behavior. No runtime investigation is needed or authorized for this intake.

No user answer/expanded repair authority has been received. Proposed bounded
disposition: preserve actual explicit-absolute routing in this behavior-preserving
conversion; do not lock it in as a desirable golden contract or claim universal
output hygiene. Guard normal relative operands against accidental absolutizing:
compute logical output BEFORE resolving source/output I/O against invocation cwd.

Owner until a destination contains it in Git: CLI plugins project/CDC, OPEN
Arc08 residual. Proposed destination: maintenance Arc03 CLI-03, a finite intake
row carrying this exact witness and a separately authorized staging-repair
decision. Re-entry: explicit repair scope with inside/outside-project absolute
mapping/collision semantics settled, then targeted actual staging controls and
required gates. Do not claim the maintenance row exists until root records it.
Root inspects exact disposition before issue; unanswered optional scope question
does not itself authorize the fix. Relative/default tested output hygiene
remains mandatory and may not regress.

## Readiness and closure

The draft recipe resolves logical/I/O path separation, each child cwd lane,
existing `-A`, docs/corpus order and compile-only interaction, typed return and
failure rules. Source/input pins and residual disposition remain pre-issue
gates; no additional product investigation or user permission loop is proposed.
Proposed8 rows; corrections0/5. Raw/execution/intake live in owning artifacts/
only for actual evidence need; CC close + CDC verification/retro/bubble close.
Current final full local gate belongs to this slice; final Linux/composition/
canonical fresh-artifacts/usable delivery remain arc/root obligations.

## Assignment history

- Draft cc-prompt.md prepared2026-12-14; NOT ISSUED, no CC handoff. Await actual
  accepted/rebased baseline and root's residual disposition review.
