# CDC verification — Slice01

2026-12-08. Reviewer: CDC `/root/cdc_arc01`, requested OpenAI
gpt-6.1-sol/high. Implementer: `/root/cdc_arc01/cc_arc01`, requested
gpt-6-luna/high. Two-Contributor Autonomous Mode; these are requested settings,
not independent confirmation of unreported backend identity.

## Initial candidate review — not accepted

Assignment: preserved cc-prompt.md, initial pass. Source candidate
`2d8de1b3d5560fb9c5d8bfcd9a9482d94c258b61` on codex/cli-plugins-local,
`.worktrees/0.6.x`; planning return `09d13f6a707cbc2d510d9abf0a6c2aeff2a71a45`.
Both worktrees were clean on handback. CDC now owns mutation/check execution;
no product repair was authored by CDC.

CDC inspected the actual nine-path source diff, module/parser code, all three
Lykn specimens, integration harness, docs and nine-row return. The intake
readback identifies the right contract, but its successful cwd assertion is
stronger than the current live fixture establishes.

Independent execution on this macOS host:

- cargo test --locked --offline -p lykn-cli --bin lykn: 200 passed, zero
  failed/ignored/filtered, exit 0.
- cargo test --locked --offline -p lykn-cli --test plugins_executable:
  4 passed, zero failed/ignored/filtered, exit 0; real Deno ran.
- cargo test --locked --offline -p lykn-cli --test run_permissions:
  16 passed, zero failed/ignored/filtered, exit 0.
- target/debug/lykn test:unit: exit 2, only the custom “not a core command …
  escape separator” diagnostic; no required Clap test suggestion.
- A static JSON consumer at ignored target/lykn/cdc-s01-review/named-invalid
  registers broken-entry with summary:false. Invoking broken-entry exits 2
  with the same custom unknown/escape diagnostic, rather than registration 0's
  validation diagnostic. This fixture contains no executable or helper logic.

The passing tests do not establish the two failing behavioral promises.
CC's make check and post-commit citations remain attested at this candidate;
CDC did not repeat the expensive full gate after establishing these defects.
The corrected candidate requires fresh full-gate reproduction.

## Findings

1. **F01, serious — core-only fallback still captures externals.** main.rs
   parse_core_only only disables the external setting. Pinned Clap builder
   4.6.0 Command::_build re-enables it when external_value_parser is Some,
   which derive installs. Its get_external_subcommand_value_parser confirms
   this interaction. The test assertion contains("test") is satisfied by
   test:unit itself. Reset the parser as well as the setting, preserve original
   argv, and assert an actual Clap suggestion. Remove escape normalization
   introduced to compensate for the wrong parser state.
2. **F02, correctness-grade — invalid named entries lose their diagnostics.**
   plugins.rs discover stores parse_entry failures but never adds their valid
   claimed names to disabled_names. Selection therefore falls into the unknown
   route. Diagnostics also group malformed entries, then sorted duplicate
   names, then reservations rather than stable indexed source order. Preserve
   disabled claims and source indices through one ordered validation pass.
3. **F03, correctness-grade — missing discriminating process controls.** The
   live probe emits supplied context but never actual Deno.cwd(). The supposed
   no-project directory is inside the repository target tree and discovers the
   repository's ancestor project.json. The broken consumer has workspace:[];
   its broken file is not an actual workspace product. Strengthen those exact
   existing witnesses and schema-boundary cases; do not create a broad validator.
4. **F04, correctness-grade — Unix test code is unconditional.** plugins.rs
   test module imports std::os::unix and its encoding test uses from_vec
   without cfg(unix). Gate these OS-specific parts while keeping portable
   catalogue tests portable. Windows was not executed here; this is a direct
   source-level compile hazard, not a cross-platform runtime result.

## Nine-row walk and bubble-up

| Row | Current review disposition |
|---|---|
| S01-01 | Open: nested root and basic validation reproduced; F02/F03 require complete malformed-field/source-order checks. |
| S01-02 | Open: F01 reproduced; passing collision tests do not repair lost suggestions. |
| S01-03 | Open pending final candidate: live static catalogue/sentinel isolation reproduced; affected diagnostic handling must be rerun. |
| S01-04 | Open: native and UTF-8 tail/context reproduced; actual child cwd needs F03's observation. |
| S01-05 | Open: 17/spawn/context checks reproduced; selected invalid registration diagnostic fails F02. |
| S01-06 | Open: specimen language/output homes inspected; F03 requires a genuinely broken workspace consumer control. |
| S01-07 | Open pending corrected behavior and final documentation/full-gate reproduction. |
| S01-08 | Open: focused checks independently passed; canonical gate/citations not yet independently reproduced on an acceptable candidate. |
| S01-09 | Open: scope/identities/intake/return inspected; correction/remaining evidence must be reconciled before final acceptance. |

No row or artifact was silently dropped. The assigned executable increment is
not yet accepted; later source/lifecycle slices remain unstarted. These are
repairs within the adopted contract, so no structural arc/architecture change
is needed. Current assignment becomes cc-prompt-iteration01.md; first
correction of the five-pass allowance. Preserve initial report and observations.

## Correction iteration01 review — accepted

2026-12-08. Source `3d3a9febf46183f832befccb15eb12db610a0407`; CC planning
return `d40bf9b9d2549dfdcd9a03e6a599bb9344d6ad31`. Worktrees were clean before
review; release/0.6.x was independently checked unchanged at release82. CDC
reviewed all four repair paths and the full baseline-to-candidate documentation
diff. Clarification of the initial review's broad scope sentence: the complete
new README/CLI-guide/skill diffs were loaded in this correction review before
acceptance; the initial source findings and observations above remain valid.

Independent focused suites: 203 binary, 4 executable-plugin and 16 permission
tests passed, each zero failed/ignored/filtered, exit0. The same original
test:unit command now exits2 with Clap's actual quoted test suggestion. The
same static malformed-registration fixture now exits2 with registration0's
summary validation diagnostic. F01/F02 are directly repaired, not merely hidden
by a changed assertion. F03's actual Deno.cwd, true no-project ancestor check
and positively failing declared consumer workspace were independently executed.
F04's Unix import/test gating was inspected; no Windows runtime claim is made.

CDC independently ran unchanged make check with narrow network permission for
existing isolated macro-cache fetches. It exited0 with All checks passed:

- Rust workspace passed, including 1,217 language-library, 99 CLI-library and
  203 binary tests; every emitted Rust result had zero failed/ignored. The
  component/integration result lines remain in the gate log, without inventing
  a flattened total across distinct test binaries.
- JS/Lykn corpus: 1,578 passed (67 steps), zero failed.
- Documentation: 482 passed, zero failed.
- Dependency/build/Clippy/format/source syntax/lint passed. Dependency output
  lists newer upstream versions but the repository compatible-update gate is
  green. Committed-HEAD citations passed:64 documents/601 historical refs.
- Raw independent gate output is retained in this task worktree's ignored
  target/lykn/cdc-s01-review/make-check.log; the exact committed source and
  commands above are the reproducible witness. No gate or flag was weakened.

CDC followed the README's exact relative program registration in an isolated
consumer using a native /bin/echo symlink as the supplied executable: list,
test-command tail, forwarded --help and static root help all exited0 with the
expected output. The guide's configured prefix shape is covered by the real
Lykn child integration. An initial copied /bin/echo fixture terminated without
numeric status and host returned its named1 diagnostic; running that copied
binary directly also exited137. The original-executable symlink control worked.
This is an underlying fixture observation, not a plugin success or inferred
cause; no broader executable-copy/platform claim is made.

| Row | Final disposition and reproduced evidence |
|---|---|
| S01-01 | done: schema/ordered-claim unit tests and nested consumer live invocation; core typed config unchanged. |
| S01-02 | done: actual Clap suggestion, typed disabled-parser state, core/help/compile/escape/duplicate controls and inspected alias census. |
| S01-03 | done: positive sentinel followed by static sorted help/list, indexed diagnostics and unrelated-provider isolation. |
| S01-04 | done: real child actual cwd, unchanged native UTF-8 tail, five-field context/current host and Unix non-UTF-8 structural control. |
| S01-05 | done: real17, missing program1, context encoding before spawn, selected-invalid2, typed named spawn/wait/non-numeric paths. |
| S01-06 | done: real consumer build fails on declared bad source; independently compiled Lykn provider/help/list still work; source/output homes inspected. |
| S01-07 | done: three documentation diffs inspected, relative registration recipe executed, live Lykn integration and full docs/core regressions passed. |
| S01-08 | done: independent203/4/16, canonical make check and current committed-HEAD citations all passed. |
| S01-09 | done: exact nine-path initial/four-path repair candidates, complete nine-row returns/intake, preserved prompts/failures and source/planning ownership inspected. |

F01–F04 are closed. All nine rows are reproduced; no deferral/no-op or silent
drop. The increment is accepted on the dedicated local task branch, unmerged
and unpushed. No provider source auto-build/package/scaffold/lifecycle claim is
imported into this slice. Arc structure need not change; update its status and
proceed to the prepared S02 within existing authority. Closing retrospective:
[cdc-retrospective.md](cdc-retrospective.md).
