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
