# CC correction01 — native lint process fixtures

Current assignment: project08-cli-plugins / arc08-developer-command-plugins /
slice01-native-lint, correction01; predecessor `cc-prompt.md`. Return to CDC
`/root/cdc_arc08`. Same explicit OpenAI gpt-6-luna/high CC and Sol6.1/high
CDC; finite Arc08 Autonomous scope. Root's fixed-ref review found three known
fixture defects at sourcefbef1d7bf9c466975213b1950680565112849762 /
treeb4a247d1417578bb9d9c3ff3a20e23d93cabc455. S01 remains HELD, no S02 dispatch.
This is one executed corrective pass (1/5 on acknowledgment), no investigation.

Source is the same assigned protected `cli-plugin-onboarding/lang` checkout,
branch `codex/cli-developer-commands`. ONLY source write:
`crates/lykn-cli/tests/native_lint.rs`. Product implementation and other six
accepted source paths remain byte-identical. Planning write lease only owning
`artifacts/execution.md`, necessary original raws and `closing-report.md`;
preserve prior failed/successful observations. CDC owns ledgers/verification.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
MUST be Lykn. NO Python execution/parity exception, Node/handwritten JS or
shell-as-logic. Direct native CLI/product Rust/tests proper. No hidden bypass,
assertion weakening, skips/ignore/UID probe, permission widening, retry/sleep/
serialization fix. Use native escalation UPFRONT for protected codehome source,
index/Git/build/test/output mutations. No remote action or alternate target.

## Bounded intake and concrete repairs

Read this complete prompt, current slice plan/ledger and CDC verification's
current HELD finding section. Reuse still-reliable shared guidance/source
intake from initial assignment; no broad historical/framework reread. Read
complete current tests/native_lint.rs and native_fmt.rs's Fixture::new/run Unix
copy and child-env sections. Brief contract readback in existing execution.md
then proceed under this exact one-file source/index/Git/build/test/output lease.

1. `copied_binary_lints_relative_unicode_paths_without_project_or_path_tools`
   uses in-process fs::copy, which can leave a writable executable descriptor
   inherited by a parallel fork and cause Linux ETXTBSY. Reuse native_fmt's
   exact established pattern: on Unix, `Command::new("cp")` with explicit
   source/target args, null stdin, `.output()` and an asserted successful status
   with captured diagnostics; retain fs::copy only under cfg(not(unix)). No
   retry, test serialization or changed assertions. Keep existing cold-path,
   copied-executable-mode and empty-PATH controls intact.
2. Replace Unix-only `unreadable_file_returns_the_original_read_error` chmod000
   fixture with an all-platform invalid-UTF8 file: write bytes such as `[0xff]`
   to `unreadable.lykn`, invoke actual lint and preserve status2, empty stdout,
   and `error reading unreadable.lykn:` stderr prefix. This exercises the same
   read_to_string error branch without depending on process privilege. Remove
   that test's Unix cfg and mode mutation; do not skip based on UID/platform.
3. Both shared `run` and the copied child's Command builder must set
   `NO_COLOR=1` and remove `FORCE_COLOR`, matching native_fmt. Preserve other
   child environment/current_dir/stdin behavior. This makes inherited force
   colour unable to invalidate exact CLI/help assertions.

## Validation, commit and return

After final edits/format, run actual `cargo test -p lykn-cli --test native_lint`
with inherited `FORCE_COLOR=1` as a discriminating control (fixture children
must override it); all7 tests pass, including the all-platform read-error
case. Run `cargo fmt --all -- --check` and repository clippy command
`cargo clippy --all-features --workspace --all-targets -- -D warnings`.
Capture original whole native exec/poll result before formatting, actual
completed exits/counts and complete direct raws; record actual result/session
fields when received, qualify truncation honestly, no reconstructed fields or
rerun solely printing. Separate transcript exports are not a framework gate.

CDC retains prior independent production/host/fmt/p11/executable proof because
those source/test inputs and product bytes are unchanged. Prior full make
check remains actual fbef dirty-candidate evidence only; do not call it a full
gate at the corrected tree. This test-only correction requires the affected
native-lint7 plus format/clippy above, not a duplicate whole make. Final Arc08
current full gate and actual Linux/composition/delivery remain mandatory.

Before source commit send CDC exact one-path diff and commit intent for root's
fresh GH/local-release receipt. Commit unchanged validated test bytes ONLY via
literal bodyfile, git commit --only exact path, contiguous Codex/Billo AI
trailers, native escalation upfront; no new files/index scope. Return commit/
tree/clean status, actual7/format/clippy results, correction1/5, and source/
index/Git/build/test/output lease. Append correction01 to existing close report
and execution; walk affected rows03/04/05/07/08 and preserve other row evidence.
No product/engine/SDK/dependency/book changes or self-acceptance.
