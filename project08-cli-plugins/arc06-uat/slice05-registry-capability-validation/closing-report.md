# S05 closing report

Status: CLOSED3/3 after the final independent acceptance and root ff-only merge
recorded below. The original CC candidate/gate observations retain their exact
identities; this does not close the parent feature or release gates.

## Intake and assignment

I read the complete S05 `cc-prompt.md` (99 lines), `slice-plan.md` (105 lines),
and `ledger.md` (14 lines), including the three outcome rows and the explicit
replacement of unfinished S03 C02. The source checkout was
`codex/cli-plugin-validation-fix` at `dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18`,
with only the carried `package.rs` and guide15 diff dirty. I read the entire
carried diff before editing and retained its previously captured old-code red
and focused post-fix green receipts without replaying them.

I reloaded collaboration-framework 3.2.0 (`SKILL.md`, 587 lines) and its
project-management guides README (232 lines). I read the required methodology
roles/shared invariants and Autonomous assignment/review rules, prompt-authoring
responsibility, required-reading/intake and correction-review sections, and
canonical existing-record/supporting-evidence rules. The previous complete
Rust/Lykn/domain intake and approved S03 schema contract remain applicable.
Readback confirmed that S05 is limited to the shared filesystem validation,
retained staged regression tests, and three precise guide details; public-v2
runtime proof, release integration, book work and branch merge remain outside
CC authority.

## Outcomes

| Ledger row | CC result | Evidence and limit |
|---|---|---|
| A06-S05-01 | Proposed complete | In `package.rs`, selected registry capability arguments now pass through `onboarding::validate_explicit_runtime_args_for_registry` with canonical consumer root before preparation or manifest activation. This reuses local add's root/path policy and preserves merge order/deduplication and ordinary error propagation. |
| A06-S05-02 | Proposed complete | Exact root-symlink selector: 1 passed, 0 failed; all four read/write × dry-run/actual cases are exercised. Exact scoped-path selector: 1 passed, 0 failed; config, `.`, and non-root symlink each cover preview and activation for both read and write. Raw outputs: `/private/tmp/arc06-s05-root-symlink-test.raw` and `/private/tmp/arc06-s05-scoped-paths-test.raw`. These are staged `FixtureRegistry` tests calling the production add path, not public registry-v2 or provider-runtime evidence. The retained pre-fix red from C02 records all four root cases admitted by the old code; actual add changed the manifest and created lock/cache. |
| A06-S05-03 | Pending sole reviewer | Guide15 states env grammar `[A-Za-z_][A-Za-z0-9_]*`, the nonempty ASCII alnum/dot/hyphen host plus optional decimal u16 port (without DNS-label semantics), `summary:null` rejection, and strict duplicate-field rejection. The follow-up also corrects the opening v2 sentence to describe preserved identity/entrypoint/asset representations without saying source assets are required. Reviewer must compare the final guide against the approved contract and run the affected guide check. |

## Candidate and gates

Source candidate `9c569237bff73a1c7c8c06948a057d4c754061be`, tree
`b46be08300fbbc2b1c67d97c8fe2b40b60f15982`, changes only
`crates/lykn-cli/src/plugins/package.rs` and `docs/guides/15-lykn-cli.md`.
The actual commit body was inspected and contains the required adjacent
`Co-authored-by: Codex` and `Co-authored-by: Billo AI` trailers.

At exact HEAD `9c569237bff73a1c7c8c06948a057d4c754061be`, the unchanged
`make check` exited 0. Strict Clippy and Rust
format checks passed; Lykn syntax and lint checks passed (195 files, no
findings); Rust tests reported zero failures; the main Lykn/JS suite reported
1,578 passed across 67 steps; one documentation runner reported 482 passed and
zero failed. `make check` ended with “All checks passed (build + lint + test)”.
The complete output is preserved at `artifacts/make-check.log`.

The post-gate source checkout is tracked-clean at the candidate HEAD. No public
registry-v2 runtime/provider claim is made. The original C02 failed attempt,
corrected focused results and historical intake remain preserved separately.

## Follow-up01 disposition

The first sole-review read found that the opening v2 lead still called identity,
entrypoint and asset fields required, contradicting the source-assets-optional /
descriptor-assets-required table. Follow-up01 changes only that sentence to
describe preserved package identity and entrypoint/asset representations. The
code, tests, fences and links are unchanged. The 9c full-gate receipt remains
attached to 9c only; no gate is claimed at the follow-up head. The affected
guide check and final outcome-row disposition remain with the sole reviewer.
The one-file follow-up is commit `3627901409018217552adb5d8b664512445f427a`,
tree `5b1755c124f1ac63ddcf00cf4b721371c36a8d23`; its only changed path is
`docs/guides/15-lykn-cli.md`. The source checkout is tracked-clean at this head.

## Remaining gates

The sole fresh reviewer must independently accept all three rows against the
candidate and full-gate output. Root then owns the authorized ff-only merge into
the unchanged parent feature branch. S04/book remains frozen until that merge.

## Final independent acceptance and integration

CDC closure update2026-12-13: the sole fresh reviewer accepted all three rows at
3627901409018217552adb5d8b664512445f427a/tree5b1755c124f1ac63ddcf00cf4b721371c36a8d23,
with independent two-test reproduction, complete change/reference review and
explicit9c gate retention. [Actual review](cdc-verification.md) identifies the
reviewer/context and limits. CDC performed no duplicate source validation.

Root then ran `git switch codex/cli-plugin-onboarding` and
`git merge --ff-only codex/cli-plugin-validation-fix`, both exit0, in the
authoritative source checkout. Parent is clean at the EXACT reviewed head/tree;
fixbranch retained. This root-observed native receipt discharges the slice merge
gate. No release or remote change occurred. All three ledger rows are done.

Supporting artifact inventory: `artifacts/make-check.log` (author9c full gate),
`reviewer-root-test.log`, `reviewer-scoped-test.log` and
`retained-c02-old-red.log` under that same artifact directory. The latter is the
unchanged historical discriminator copied for shared access; it is not a new
execution. No new validator, archive or replay protocol was introduced.

### Bubble-up to the arc

Delivered exactly the three requested outcomes in the two permitted source paths,
reviewed and merged to the feature parent. The nearby guide sentence required
one docs-only follow-up; no schema or behavior expansion resulted. Scope-as-
specified equals scope-as-delivered, with no silent drop or deferral in S05.
The original37 feature rows, nine arc/Linux/human gates stay held; they are not
waived by this repair. Arc sequencing now resumes S04 using the accepted merged
source while retaining its completed intake. See [CDC retrospective](cdc-retrospective.md).
