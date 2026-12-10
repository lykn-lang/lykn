# S02 correction02 return — local candidate

Source candidate `08a20a1aa6da782d01c17244377a4d8a60f3e698` on
`codex/cli-plugins-scaffolder`, clean at handback. Correction count remains
2/5. This is CC evidence, not CDC acceptance or slice closure.

The candidate changes only `crates/lykn-cli/bundled/plugin-create/packages/
plugin-create/cli.lykn` and `crates/lykn-cli/tests/plugin_create.rs`. `_create`
starts the nine independent fixed template reads in one awaited `Promise:all`
and binds results in array order. Rendering and all destination/file mutations
remain after that barrier; dependent mkdir/createNew writes remain serial. The
new ordinary-built-provider negative removes only built `templates/README.md`
after build, then verifies status1 and a diagnostic naming that path, empty
stdout, no destination, and the unchanged parent sibling.

## Intake chronology

Correction02 packet, fresh-review01, current plan/ledger/CDC verification,
source `AGENTS.md`, `skills/lykn/SKILL.md`, actual guide09 ID18 (345–367), and
guide07 ID13 (221–240) were loaded before the first source edit. The actual09
rule had been read earlier but missed in application; that historical gap is
not recast as an unread-source finding. The first `cli.lykn` edit preceded the
CDC reminder to read guide07 ID14. ID14 (241–264) was then loaded, and the
edited implementation was reviewed against it: all templates are required, so
Promise:all applies; allSettled's partial-success case does not. ID14 is not
claimed as pre-edit intake. Correction02 adds only the prescribed Promise:all
barrier and pre-acquisition missing-template control.

## Focused runs and formatting

The first focused command was
`cargo test -p lykn-cli --test plugin_create -- --nocapture`, with output
captured at the original source
`target/lykn/arc03-s02/focused-c02-original.log`. It exited 101 with 6 passed,
2 failed, 0 ignored, 0 filtered. Both existing fresh-cache tests failed before
their child assertions because Deno could not load
`https://jsr.io/@lykn/lang/meta.json` (`JSR package manifest for '@lykn/lang'
failed to load`; `error compiling test/mod_test.lykn`). This was the initial
sandbox routing miss, not a product defect. The raw log is preserved at
[focused-c02-original.log](evidence/correction02/focused-c02-original.log);
its bytes were compared with the original.

The same focused command was rerun via the authorized narrow network route.
The final formatted-source run at
`target/lykn/arc03-s02/focused-c02-final.log` passed 8/8, 0 failed, ignored or
filtered. The new missing-template case and existing ordinary-public and
core-created staged composition cases all passed. Raw bytes are preserved at
[focused-c02-final.log](evidence/correction02/focused-c02-final.log) and were
compared with the original. The earlier successful network-route run remains
separately at `target/lykn/arc03-s02/focused-c02-network.log`.

`cargo fmt --all -- --check` initially reported one wrapping diff in the new
assertion at `crates/lykn-cli/tests/plugin_create.rs:899`; after formatting,
the workspace format check passed. That first failure was emitted directly by
the tool and was not redirected to a raw file. No `fmt-initial.log` is
represented as original output: the observation is tool-only, attested here.
The affected source filename is `crates/lykn-cli/tests/plugin_create.rs`.
`target/lykn/arc03-s02/fmt-final.log` is the later empty successful check
capture. `target/lykn/arc03-s02/fmt-apply.log` records the formatter command.
Lykn check/lint passed (8 top-level expressions; 1 file); focused Clippy
`cargo clippy -p lykn-cli --all-targets -- -D warnings` passed.

## Committed-candidate gate

`NO_COLOR=1 make check` ran once after commit on candidate 08a20a1, with
original output at
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/lykn/arc03-s02/make-check-c02-original.log`.
The captured log ends with `All checks passed (build + lint + test)` and has no
warning lines. It contains 49 Rust result records totaling 1,891 passed and 0
failed; the `plugin_create` binary is 8 passed, and doctests passed. The gate's
cited-path stage reports 64 documents and 601 historical citations accepted.
The full JS/Lykn suite reports 1,578 passed with 67 steps and 0 failed; docs
report 482 passed and 0 failed. No population was intentionally skipped. The
source worktree is clean. `cargo package -p lykn-cli --list` exited 0 and
includes both changed files, including the bundled `.lykn` provider.

## Row applicability and status

| Row | CC attestation at this candidate | Status pending CDC |
|---|---|---|
| S02-01 | Corrected the required independent-read application and added the pre-acquisition missing-template control; chronology above records ID14 after the first edit. | Open |
| S02-02–06 | Correction02 does not change the previously reviewed local generator, child, staged route, context, or recovery behavior. | Retain prior CDC dispositions |
| S02-07 | New committed-candidate Mac canonical gate and package inclusion are green; actual Linux remains unrun/held. | Open |
| S02-08 | No guidance paths changed in correction02. | Retain prior CDC disposition |
| S02-09 | Independent review of 08a20a1 and final assembly/closure remain outstanding. | Open |

The reopened S01-01/S01-09 applicability and current S02-01 remain for CDC to
reconcile. All prior candidate failures and evidence retain their own source
identities; this return does not close the slice or authorize external action.
