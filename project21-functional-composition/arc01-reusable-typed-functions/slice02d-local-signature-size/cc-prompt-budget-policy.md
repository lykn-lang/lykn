# S02d — explicit temporary budget amendment

Issued after lead's frozen-input make check passed and explicit go.
This is an Operator policy amendment, not another refactor. Same roles,
source and initial no-Git constraints. Required-full: this prompt, plan policy
amendment, ledger, scripts/bundle-size.js and docs/bundle-size.md. Record
readback, hashes and both phases in artifacts/cc-execution.md.

Duncan declined the separate split and explicitly approved temporary 120 KiB:
122,880 bytes, not decimal 120,000. Old 112 KiB FAILED: compiler 840,202 /
387,755 / 114,734, exit 2, 46 over. Preserve that failure; do not claim it passed.

Phase A after dispatch: ONLY change script budgetKiB 112→120 and relevant
docs policy. Baseline source/comparison/reporting/tools/lockfile/runtime and
compiler remain unchanged. Docs state temporary Project21 Arc01 scope, prior
112 failure, review at Arc01 closing/before another increase, no automatic
reversion promise. Retain historical numbers. Run pinned DD-37 and preserve
full log/hashes; compiler raw/minified/gzip must be unchanged. Capture
`git diff --binary -- scripts/bundle-size.js docs/bundle-size.md` in scratch
as the exact policy-only diff BEFORE phase B.

Use scratch receipts target/p21-cc/s02d/policy-only.patch,
policy-only-size.log, policy-only.sha256, restored-classifier-size.log and
restored-classifier.sha256. Capture full stdout/stderr and actual exits.

Phase B only after phase A receipt: lead explicitly authorizes restoring
packages/lang/classifier.js and embedded mirror VERBATIM from 4d6dcb27 to
remove the 2-byte discard tradeoff. No optimization/other compiler edit.
Refresh mirrors, compare all paths, independently measure again and retain
a distinct receipt. Verify historical byte identity and focused discard/
default/generator behavior. Lead repeats full suite/parity on final snapshot.

Freeze exact final identities and return log/diff locations. No further compiler
work. CDC verifies precise diff, pinned gate/restoration; lead owns Git, full
gates and integration. Task-branch acceptance remains pending all required gates.

All helper/script/orchestration/validator/evidence/JSON/command logic is Lykn.
No Python execution, Ruby, Fennel, handwritten JS/Node tooling or shell logic.
Existing JS budget constant is the authorized product edit; native CLI/simple
lifecycle/product tests allowed. No Git mutation/make clean/bin replacement,
baseline/comparator/tooling change, dependency/other module/Book/worktree edits,
delegation/model change, merge/push/publish or external action. Preserve history.
