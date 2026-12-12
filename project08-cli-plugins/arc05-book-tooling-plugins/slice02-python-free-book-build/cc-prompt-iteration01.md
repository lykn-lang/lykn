# CC correction01 — S02 flush output before success

2026-12-12. Execute this correction, return to CDC /root/cdc_arc05. Predecessor
cc-prompt.md is preserved. Current source baseline is book task
`9636d8262c755ee0c277ea498a00594565c37fba`, clean codex/book-cli-plugins in
`/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`. Root owns scoped Git
transport; you own source/build only during this explicit lease. Same requested
OpenAI Luna6/high CC, Sol6.1/high CDC/reviewer, no fallback. Formal correction1/5
for S02; S01 remains separate0/5 with its draft/findings unchanged.

## Governing scope/policy and required intake

Exact Operator choice remains book-local Rust tool and Make targets for these
two product ports/native tests only. All other new helper/evidence/orchestration
logic MUST be Lykn. No Python execution or frozen-program parity exception,
new/edited/copied Python, Node/Ruby/awk helpers, language-core change, badge
source/network workaround, merge/push/remote CI/publication/release. Frozen
language08/bina88fce unchanged. No S01 chapter edit in this correction.

Required-full before edits: this prompt, current slice-plan.md, ledger.md and
cdc-verification.md (R01/P01/current row walk). Required-section: original
cc-prompt.md authority/policy, resolved recipe steps2/6 and proof/return;
slice-plan design step6+stream/error behavior and actual gate/ownership sections.
Required-full source reads: current lib.rs, main.rs, tests/protocol.rs and tool
README at9636. Required-section Rust guidance: previously full Rust11 safety
net, EH01/08, CLI27/55 and PS02/25/29 as applied here. Retain exact stable prior
reads only if reliably available in this same context; if compacted or missing,
reload actual required text. Do not claim a new full read from file existence.
Record coverage and concise readback in the same artifacts/execution.md BEFORE
dependent edits, keeping the initial return/failures identifiable.

S02-01/02/03/05 currently independently done; retain unchanged code/policy/JSON/
original-eight proof at9636. S02-04/06/07/08/09 remain open. Actual14-test Make
gate passed independently; normal render failed existing badge DNS, not accepted.
No scope/architecture/evidence change is authorized by this correction.

## Exact repair and discriminating control

1. In lib.rs run_preprocessor, after `writer.write_all(&output)?`, call
   `writer.flush()?` before returning Ok. The function owns a generic Write;
   accepting bytes can buffer output, so completion must report flush failure.
   Preserve parse/shape/full serialization before first output, and preserve
   truthful partial-write/no-rollback documentation.
2. Extend native stream tests with a focused writer whose write accepts all
   bytes but whose flush returns an I/O error. Before changing implementation,
   run that focused assertion expecting Error::Io and retain the actual failing
   result; old code returns Ok because it never calls flush. Then apply the
   repair and rerun the exact test. Make sure input is valid protocol JSON so
   the failure is flush, not parse/shape rejection. A normal Vec writer or real
   process valid JSON still succeeds; keep existing read/write failure controls.
   Do not add a reusable test harness or a broad mutation suite.
3. Tool README: state actual validated Rust/Cargo1.100.1 and Cargo/rustfmt/Clippy
   prerequisites. Do not invent an earlier minimum or change toolchain/deps.

Allowlist: tools/epub-image-paths/src/lib.rs, tests/protocol.rs, README.md;
plus this slice artifacts/execution.md. Do not edit manifest/lock/Make/book.toml/
workflow, chapter or original-deleted Python. No other accepted work changes.

## Checks, transport and return

After focused failing-before/passing-after evidence, run full `make test-build`:
fmt check, all-target Clippy -Dwarnings and native test population, with actual
counts/zeros/exclusions. Git diff --check and confirm only allowed delta.
Do NOT rerun ordinary mdBook inside the restricted environment merely to repeat
the unchanged DNS failure. Root is ready to execute the same normal
`mdbook build -d book` with the required environment after corrected source is
committed/reviewed; leave render and dependent rows open until that real result.

Return exact changed paths and commit message `Report buffered output errors
from native book preprocessor` to root/CDC for scoped commit with both trailers.
No source acceptance implied by commit. In the existing execution artifact add
iteration01 identity, pre-edit readback/extent, focused red/green result and
full gates, affected rows/retained proof, actual scope and partial-output state.
Preserve original failures/initial9636. Return source/build lease to CDC/root.
This does not close S02 or start S01 correction; no final retrospective until
actual accepted delivery. Further work needs the next preserved prompt, not
edits to either issued assignment.
