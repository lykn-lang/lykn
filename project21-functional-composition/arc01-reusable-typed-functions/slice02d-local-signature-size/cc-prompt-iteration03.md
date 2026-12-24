# S02d — remove unreachable label search

Same roles/source/initial constraints. Required-full: this prompt, initial
prompt, plan and ledger. Required-section: binding-projection.js all label
creation sites (visitIdentifier, visitLabel, visitLabelUse), resolveLabels,
allocateLabels, pathContains/overlap and walk dispatch; writer-origin-projection.js
collectWriterOrigins and writerChildRole. Read complete bodies and record
proof/readback before edits in artifacts/cc-execution.md.
Required-data: target/p21-lead/label-equivalence.lykn's full 30 snapshots, both
options and every field. Baseline release/functional digest is 8ff02b09.

Lead explicitly authorizes this same-module change ahead of surface-helpers.
Condition met: catch bda18a35 is frozen at 114,829 gzip, 141 over; focused 89
tests / 14 steps and 48 full catch projections pass. CDC independently matched
all 48 catch snapshots. Preserve that input and measured output first.

Source-grounded proof to recheck: every labels.push site copies origin.astPath;
collectWriterOrigins assigns that path at the actual Identifier/PrivateIdentifier
leaf. No subsequent code mutates it. A declaration leaf [...ownerPath,'label']
cannot be an ancestor of a different break/continue label Identifier path.
visitLabelUse already resolves in-scope exact labels with activeLabelStack and
callable boundaries. Thus resolveLabels' postwalk declaration containment SEARCH
cannot find a candidate. Do not substitute ownerPath and change semantics.

Remove only that unreachable search. Preserve unbound-use normalization to
bindingId null, physical emittedName and foreign true: generic visitIdentifier
can create label-use records without those fields. Keep bound-use early skip,
duplicateExact computation, declaration/use order, all foreign/physical/path/
region fields, constraints and allocation. Update misleading comments as needed.
No API, grammar, public result, name generation or runtime label behavior change.

Compare all 30 label and 48 catch snapshots byte for byte with functional input,
run projection and real valid-label/catch/formal behavior regressions, refresh
mirrors/stage and measure pinned DD-37. Structural invalid-label controls do not
claim runtime success. Keep only a positive readable result. If under, recheck
without the 2-byte classifier trial and prefer its original clear branches.
If still over, freeze/report; surface-helper work remains unissued.

All helper/script/orchestration/validator/evidence/JSON/command logic is Lykn.
No Python execution, Ruby, Fennel, handwritten JS/Node tooling or shell logic.
JS product/tests allowed. No Git/make clean/bin replacement, metric/manifest/cap/
API/syntax/dependency changes, other module/Book/worktree edits, role/model or
delegation change, merge/push/publish or external action. Initial limits,
coordination, preservation and acceptance gates remain.
