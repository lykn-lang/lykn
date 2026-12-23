# CC · Activate immutable ADT cases

Read the [arc assignment](../arc-plan.md), [criteria](ledger.md),
both AGENTS.md files and relevant listed skills. Preserve attempts
under target/immutable in the assigned compiler worktree. Keep the
current library sources intact unless the actual rebuild demonstrates
a required edit. No Git writes, no publication, no extra dependency,
no Node/npm. Use Lykn for all new tooling, orchestration and validators.
Use shell only for direct commands and simple filesystem operations.
No Python execution or parity exception. No Ruby, Fennel, handwritten
JavaScript research tools or other scripting substitutes. Product
implementation and tests use the repository's existing languages.
Preserve negative controls and inspect every expected-output change.
Do not weaken gates or bless snapshots automatically.

Split at the implementation boundary. Native CC owns Rust source and
Rust tests under crates, excluding embedded packages. Public CC owns
packages/lang and its existing mirrors, plus JS product tests under test.
Check in before touching any other path. Coordinator owns fixture and
documentation updates, combined checks, Git and handoff.

Activate shallow freezing in ordinary compilation for all local ADT
declarations, qualified and bare, including multiple declarations,
aliases, expansions, generic and exported cases. Preserve distinct
nominal identity and flat output conventions. Retain singleton behaviour,
typed construction, assertion stripping and foreign and nested mutation
controls. Route known direct outer writes through the compiler's
diagnostics with lexical identity intact. Keep object operations safe
from local captures. Align runtime, declaration and manifest facts.
For a managed producer with no explicit profile, use frozen defaults
for all local declarations. Preserve explicit profile controls and
validation, including rejection of stale or unsupported inputs. Do not
rewrite incoming values. No new compatibility mechanism.

Test focused positive and negative cases and the relevant existing
suite. Native use Cargo. Public use the current project configuration
and measure DD-37, coordinating staging with the lead. Keep a written
report with commands, failures and outstanding limits in the assigned
scratch directory. Return for independent review.
