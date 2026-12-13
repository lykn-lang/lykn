# S05 initial assignment — finish the three registry repair outcomes

Same OpenAI gpt-6-luna/high CC, no fallback. Operator explicitly requested this
new narrow slice instead of continuing unfinished S03 C02. Preserve all C02
prompts, executed-pass history and paused evidence; do not restart the work.
S04/book remains frozen until independent acceptance and parent-feature merge.

Source: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`,
branch `codex/cli-plugin-validation-fix`, base dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18.
The carried two-file diff is authorized input, not an unknown change to discard.
Only `crates/lykn-cli/src/plugins/package.rs` and `docs/guides/15-lykn-cli.md`
may change. Root saved patch SHA92902220d5f78e8187ddfebe9543428c3aa5ab48c9be5da798dc18ae087d74e0.
Parent `codex/cli-plugin-onboarding` stays dc121515 until root's accepted ff-only
merge. No release integration, other feature edits, rebase, new schema/command/
dependency/framework/refactor, investigation, remote action or book work.

## Required intake

Required-full: S05 plan/ledger/this prompt; framework `SKILL.md`3.2.0 and PM
`guides/README.md`. Skill root is
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/collaboration-framework`;
the PM/engineering paths below are beneath its `knowledge/` directory.
Required-sections: engineering-methods `guides/01-engineering-methodology.md`
roles/shared invariants and Autonomous assignment/review rules; `guides/07-implementation-prompt-authoring.md`
author responsibility, required-reading/intake and correction-review sections;
project-management `guides/02-canonical-planning-worktree.md` existing-record/
supporting-evidence rules; Arc06 current S05 authority; S03 schema-contract
fields/requests/consent; entire paused two-file diff and neighboring shared
validator/admission code. These supply the changed process and exact contract.
Retain reliable full prior unchanged Rust/Lykn intake. New code-review SKILL/
method govern the sole reviewer's work; old prompts/reports are historical,
not active assignments. No structured-data inventory or research is required.

Confirm branch/base/two dirty paths, then return a short source-cited readback
of the three outcomes, state preservation, test scope and ff-only endpoint. Record
intake in the normal closing report; no separate reading-receipt artifact. CDC
then transfers source/index/build. No further permission loop within this scope.

## Implementation spine

**Binding:** finish exactly the three ledger outcomes; preserve good behavior.
**Recommended:** reuse the paused implementation and tests as written. CDC has
read the complete diff: the selected capability vector now goes through existing
`onboarding::validate_explicit_runtime_args_for_registry(&selection.capability_runtime_args, &root)`
before merging arguments and calling preparation. This is the same consumer-FS
policy used locally; the old raw append omitted root refusal. Keep ordinary
fallible error propagation, original argument order/deduplication, exact consent,
defaults, no-write-before-validation and unchanged null-graph handling.

Keep `registry_v2_root_symlink_capabilities_are_rejected_before_preview_or_activation`
and `registry_v2_scoped_paths_remain_admitted_for_preview_and_activation`.
They already exercised the actual product function with existing synthetic
registry inputs: four read/write × mode negatives, twelve scoped positives.
Old-code failure and fixed focused greens are preserved in existing C02 records.
Do not rewrite/replay that experiment or create a fake service/CLI. Never invoke
a root-granted provider; unit coverage does not claim public-v2 integration.

Finish only small missing reference wording in guide15: explicitly give env
`[A-Za-z_][A-Za-z0-9_]*`; host is nonempty ASCII letters/digits/dot/hyphen with
optional ASCII-decimal port0–65535, not new DNS-label rules; optional summary
rejects null, and metadata duplicate JSON fields are rejected. Preserve the
carried complete v1/v2 counts/units/presence/resources/selector reference, source
assets optional[] versus descriptor required[], metadata-only bounds, current
build/dist/public-v1 scopes and installer acknowledgment versus runtime policy.

CC should evaluate this recommendation and may improve contract-preserving
mechanics with source-based reasons; do not redesign or expand the assignment.
Stop if another source path or consequential behavior change is necessary.

## Checks and return

In the source checkout, run each named native test with
`cargo test -p lykn-cli --bin lykn plugins::package::tests::TEST_NAME -- --exact --nocapture`,
substituting each name above; require one executed test per command, zero failures.
Run unchanged `make check` at the final candidate, including its format and
strict Clippy gates; use separate fmt/Clippy commands only if needed to resolve
a failure. Preserve actual failures/zero-match results; inspect selected
counts. Use existing native commands and normal escalation for codehome writes;
do not weaken gates or add tooling. No repeated broad checks after success unless
a changed source or concrete failure warrants them.

Same fresh Sol6.1/high `/root/arc06_composition_review` is the sole independent
verifier. It will run the two tests, inspect complete source/guide contracts and
your exact full-gate result; no duplicate CDC full rerun. Keep evidence concise
in closing-report.md and existing logs. A single `artifacts/make-check.log` may
serve real full-output access if needed; no mandatory per-command exports,
snapshots, hashes/indexes/archives or new validation framework.

All newly authored helper/orchestration/validation/JSON-processing logic for Lykn
must be Lykn; product Rust/native tests and native commands are allowed. No
Python/Node/JS-eval/Ruby/shell-as-logic, cache purge or old-checkout writes.

Commit ONLY the two named source files with `git commit --only --file` and adjacent
`Co-authored-by: Codex <noreply@openai.com>` /
`Co-authored-by: Billo AI <ai-engineering@billo.systems>` trailers. Inspect the
actual body. Return exact commit/tree/clean state, per-three-row results, source
and test limits, self-review and remaining review/merge gate. Explicitly return
source/index/build with no running sessions. No merge by CC: root switches back
and ff-only merges the accepted fix into the feature parent, then book resumes.
