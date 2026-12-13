# S05 — registry capability validation repair

Status: closed3/3; independently accepted and merged to feature parent. 2026-12-13.
[Arc](../arc-plan.md) · [ledger](ledger.md) · [assignment](cc-prompt.md).

Final3627901409018217552adb5d8b664512445f427a/tree5b1755c124f1ac63ddcf00cf4b721371c36a8d23
has the sole fresh PASS and root-observed ff-only merge into the clean parent
feature at that exact head/tree. [Closure](closing-report.md) and
[retrospective](cdc-retrospective.md) preserve the two-commit/gate identities.
No source/release scope beyond the three outcomes; original37 gates remain held.

Deliver the Operator's three requested fixes as one reviewed change, merged
into `codex/cli-plugin-onboarding`, then resume held S04. This is a narrow repair
of the existing installer, its missing regression coverage and shipped metadata
reference. No new schema, command, dependency, framework, refactor or investigation.

## Exact input and authority

Source checkout: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`.
Root isolated branch `codex/cli-plugin-validation-fix` at
`dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18` (tree `81254a23340be1dc9a00edee412b7dbd60c4c57e`),
carrying only the paused, uncommitted changes in:

- `crates/lykn-cli/src/plugins/package.rs`
- `docs/guides/15-lykn-cli.md`

Root's native backup `/private/tmp/lykn-s05-paused.ePOIEJ` has SHA256
`92902220d5f78e8187ddfebe9543428c3aa5ab48c9be5da798dc18ae087d74e0`.
Reuse this work and completed focused tests; do not rewrite it. Parent feature
branch remains at dc121515. Root will switch to the clean parent and merge the
accepted fix **ff-only**. Release `64161801` lacks this installer; integrating
the whole feature there is outside this assignment. All other feature files,
history and release/platform gates are frozen.

The Operator explicitly superseded unfinished [S03 C02](../slice03-provider-installation-metadata/cc-prompt-iteration02.md)
and its [docs addendum](../slice03-provider-installation-metadata/cc-prompt-iteration02-addendum01.md)
with S05. Preserve their issued prompts, two executed S03 correction passes,
pause state and evidence; this is not a reset or a claim C02 completed.
[Fresh F01/F02 report](../artifacts/initial-batch-composition-review.md) remains history.

CDC owns planning/index coordination only. Same OpenAI gpt-6-luna/high CC owns
source/index/build after readback. OpenAI gpt-6.1-sol/high
`/root/arc06_composition_review` is the **sole independent verifier**; it records
its actual attribution in S05 `cdc-verification.md` under the existing Autonomous
reviewer convention. No duplicate CDC full reruns. Root owns integration. No
fallback, release merge, push, publication or remote CI is authorized here.

## Three outcomes and worked recommendation

1. Registry metadata capability arguments pass the existing consumer-FS bounded
   validator before preparation/activation, matching local add. Keep the carried
   call to `onboarding::validate_explicit_runtime_args_for_registry` around the
   selected vector, with the canonical consumer root and current stable merge.
   This reuses the real policy and ordinary error path rather than duplicating
   lexical checks, rewriting stored paths or changing filesystem policy.
2. Keep the two carried native tests: root-symlink read/write × preview/actual
   refusal with no manifest/lock/cache mutation; healthy config/`.`/nonroot-symlink
   acceptance in both modes. They call the production registry-add implementation
   using existing `FixtureRegistry` synthetic inputs. They are component tests,
   not proof of a public v2 registry or runtime access breadth. Do not invoke a
   root-granted provider, add a server, or repeat the completed old-code failure.
3. Finish the carried source reference using the approved metadata contract.
   Explicitly spell out env `[A-Za-z_][A-Za-z0-9_]*`; nonempty ASCII alnum/dot/hyphen
   network host with optional decimal u16 port (no new DNS rules); optional but
   nonnull summary and duplicate-field rejection. Retain all existing bounds,
   source-versus-descriptor shapes, metadata-only limits, selection and installer
   acknowledgment versus runtime permission distinctions.

These outcomes and two paths are binding. The shared-validator approach and
retaining the carried tests are CDC's source-grounded recommendation. CC should
exercise judgment and may improve small mechanics within this contract, explaining
why; a new API, proof framework or scope change must stop and return to CDC.

## Validation, integration and completion

CC reruns the two named tests and unchanged native `make check` (including
strict fmt/Clippy) at the final candidate; inspect actual counts/results. Existing focused
red/green records remain historical evidence, not fresh results. The sole verifier
runs those two tests independently, reads the complete two-file delta and affected
validator/guide contracts, and inspects the exact author full-gate result. Broaden
only for a concrete consequential gap; no automatic second full suite/package run.

Reuse existing logs and records. No routine exports, snapshots, archives or new
validation helper are required. If full-gate output needs a shared durable home
for reviewer access, `artifacts/make-check.log` is permitted for that concrete
need; record concise command/status/source evidence in the closing report.

Close only after all three rows are independently accepted and root records the
ff-only parent merge with matching accepted tree. Then update S04's source/pinned
binary and resume its retained intake. Book stays untouched until that endpoint.
Original 37 child/nine arc/full-feature Linux/human gates remain held; S05 adds
three repair rows, not release acceptance. CDC writes a short closing retrospective.

## Readiness and assignment history

CDC reloaded framework 3.2.0 fully (587 lines), PM README/01/02/03/05/06,
methodology681, prompt-authoring532/template, code-review69/method197,
ledger115/independent147 and testing validation guidance. Earlier full unchanged
Rust/Lykn/domain intake is retained. Both paused diffs were read completely;
root confirmed branch/merge facts. Three explicit outcomes, real existing tests,
one mutation owner and a merge endpoint make this executable without a new inquiry.

Initial `cc-prompt.md`: Operator-directed replacement for unfinished C02;
ready for CC readback on the isolated fix branch. No S05 work yet claimed done.

2026-12-13: source-cited readback accepted at the exact fix-branch input. CC
confirmed full 3.2 entrypoint/PM and required sections, retained domain intake,
complete two-file diff, shared-validator boundary, real component-test limits and
the explicit guide wording. Root's conditional source/index/build lease transferred
to CC. Commit precedes the one final author full gate; then sole fresh review and
root ff-only merge. All three outcome rows remain open; no book work authorized.

Follow-up01 `cc-prompt-iteration01.md`: after committed9c full gate0, fresh
review identified the opening guide sentence still calling source assets required.
Root approved one prose correction; code/tests/fences/links remain unchanged.
Retain9c gate with original identity, subject to sole reviewer applicability;
the corrected head needs affected guide comparison/check, not another full suite.
Same CC owns the source until return; third outcome remains open pending review.

Final disposition: follow-up docs-only head36279014 independently accepted all
three rows; root switched to parent and ff-only merged fixbranch, both native
operations0, source clean at the reviewed tree. S04 resumption gate is met.
S03 C02 remains superseded/history, not retrospectively completed or reset.
