# S03 correction01 evidence index

## Candidate identity

- Source checkout: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`, branch `codex/cli-plugin-onboarding`.
- Correction01 candidate: `dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18`, tree `81254a23340be1dc9a00edee412b7dbd60c4c57e`.
- The source worktree was clean after commit and after the full gate. The inspected raw message has one trailer paragraph with adjacent `Co-authored-by: Codex` and `Co-authored-by: Billo AI` lines.
- Current evidence and archive were authored in the planning worktree under this artifact directory; these planning artifacts are intentionally uncommitted for CDC review.

## Raw capture and integrity

- `c01-raw/` holds 55 native stdout/stderr receipts, including red baseline discrimination, corrected focused runs, the first ordinary full-gate cleanup denial, the approved unchanged full-gate run, final package inventory, and the public v1 compatibility witnesses.
- `c01-raw-sha256.txt` contains a SHA-256 line for each of the 55 `.raw` files.
- `s03-c01-native-raw.tar.gz` archives the complete `c01-raw/` directory. Archive SHA-256: `13f8535bf55aeba13d2170924d8a472e195fae6fd5be047f22bb6a9a0999f83c`.
- No raw output or count was retained for initial candidate `593a0a1d`; the earlier record remains an attestation only. The counts below are extracted from the correction01 candidate's retained raw gate output.

## Candidate-specific focused proof

- Final focused Rust receipts are `final-config-path.raw`, `final-source-port.raw`, `final-descriptor-port.raw`, `final-grant-render.raw`, `final-legacy-port.raw`, `final-registry-render.raw`, `final-generator-dist.raw`, `final-malformed-add.raw`, `final-literal-runtime.raw`, `final-provider-frontend.raw`, and `final-populations.raw`.
- The final affected populations are `plugins_add` 15, `plugin_create` 11, `plugins_package` 1, and `plugins_package_dist` 9, all passing. The focused same-host provider witness passed 1/1 in `final-provider-frontend.raw`.
- Direct strict Clippy (`clippy-current.raw`), formatting (`fmt-final.raw`), and bundled Lykn `check`/`lint` (`generator-check.raw`, `generator-lint.raw`) passed.
- The emitted-provider test snapshots complete native and JS-emitted `cli.js`/`mod.js` bytes before public add, then checks byte equality after add and invocation/error cases. Native build output and JS compiler output are attributed separately; the JS adapter explicitly copies `deno.json` and the asset. Generated registration uses `buildPolicy: "existing"`.

## Public compatibility and package checks

- The first public v1 add (`public-v1-add.raw`) used a fresh consumer with ambient cache state; it is compatibility evidence only and is not claimed as cold.
- Cold public v1 witness: before the owned consumer's first add, the consumer contained only `.gitignore`, `README`, and `project.json`; its owned `DENO_DIR` and `XDG_CACHE_HOME` were empty. The retained add and invocation outputs are `public-v1-cold-add.raw` and `public-v1-cold-invoke.raw`; both exited 0, and invocation printed `Hello, Ada!`. No shared cache was purged or restored.
- `package-list-final.raw` is the post-commit `cargo package -p lykn-cli --list` output (exit 0), with 101 paths. It includes `bundled/plugin-create/packages/plugin-create/mod.lykn` (line 9), `templates/package-deno.json` (line 16), `src/test-compile.lykn` (line 54), and `src/test-resolve.lykn` (line 55).
- The immutable historical host control remains the separately recorded explicit incompatibility result; it is not treated as a compatibility gate or publication claim.

## Full gate

- First ordinary unchanged `make check` attempt: exit 2, retained as `make-check-ordinary-final.raw`; it reached cleanup and stopped because the host denied removing `bin/lykn` and `bin`.
- The unchanged `make check` was rerun with normal approved native build access at the committed candidate. `make-check-final.raw` records exit 0 and the terminal `All checks passed (build + lint + test)`.
- Rust test summary rows in that raw output all report zero failures. The affected integration populations were `plugin_create` 11, `plugins_add` 15, `plugins_package` 1, and `plugins_package_dist` 9. Full Lykn suite: 1,578 passed across 67 steps; Deno suite: 482 passed; documentation tests: 482 passed. The raw file also retains all other per-target Rust summaries, build, lint, format, and dependency/cited-path output; no grand total across unlike test runners is asserted.
- `make-check-final.raw` line 6211 reports documentation tests passed and line 6213 reports the full check passed. `rg -n 'test result:|ok \\| .*passed|All checks passed|Documentation tests passed'` was used to extract summaries; the raw output is preserved without transforming it.

## Preserved non-qualifying and failed attempts

- Red candidate593 receipts and each corrective rerun remain in `c01-raw/`; they are not overwritten. This includes malformed path/network/grant/generator cases, the wrong `--lib` zero-match selector, an initial build-lock permission denial, a literal-runtime fixture-path `NotFound`, and its corrected pass. The zero-match selector and substrate denial are explicitly not counted as green product proof.
- Initial593 raw gate logs and totals were not retained; this index does not reconstruct them from later output.

## Open acceptance

- Correction01 is a CC implementation/evidence handoff. CDC independent disposition, required Linux witness, multi-slice integration/closure, and human UAT remain open. No remote publication, merge, or Linux success is claimed.
- Correction budget accounting is S03 correction01 executed (1/5); S01 used 3/5 and S02 used 2/5 remain separate.

## Appended invocation and provenance detail (2026-12-13)

The source candidate for every `final-*` receipt below is `dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18` / tree `81254a23340be1dc9a00edee412b7dbd60c4c57e`, unless stated otherwise. The command working directory is the source checkout above; no explicit environment override was recorded for cargo, make, package-list, or helper checks, so their inherited environment is unknown rather than reconstructed. Exit statuses/populations below are from the retained raw output and tool exit receipt.

| Raw receipt | Exact argv | Exit and observed population | Scope and provenance |
| --- | --- | --- | --- |
| `make-check-final.raw` | `make check` | 0; terminal gate pass. Rust summaries all report zero failures; affected populations: `plugin_create` 11, `plugins_add` 15, `plugins_package` 1, `plugins_package_dist` 9; Lykn/JS suite 1,578 passed across 67 steps; documentation suite 482 passed. | Final committed candidate, source checkout cwd. The 482 documentation tests are the same docs runner previously called “Deno”; they are one population, not two. No separate Deno 482 population is claimed. |
| `make-check-ordinary-final.raw` | `make check` | 2; stopped during `make clean` after `rm` was denied for `./bin/lykn` and `./bin`; tests did not run. | Same final candidate and cwd; ordinary permission context. Exact full inherited environment was not captured. |
| `package-list-final.raw` | `cargo package -p lykn-cli --list` | 0; 101 paths (`wc -l` on retained package-list output). | Final candidate, source checkout cwd; post-commit. The raw list contains the named generator, v2 template, `src/test-compile.lykn`, and `src/test-resolve.lykn` paths at lines 9, 16, 54, and 55. |
| `final-provider-frontend.raw` | `cargo test -p lykn-cli --test plugin_create public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host -- --exact --nocapture` | 0; 1 passed, 0 failed, 0 ignored, 9 filtered out. | Final candidate, source checkout cwd. Test source `crates/lykn-cli/tests/plugin_create.rs`; generated registration uses `buildPolicy: "existing"`; complete `cli.js`/`mod.js` bytes are compared from pre-add through add/invoke/inspect/error. Native build emits runtime modules and stages greeting asset; JS public compiler emits its provider modules; adapter explicitly copies metadata and asset. |
| `final-config-path.raw` | `cargo test -p lykn-cli --lib config::tests::plugin_capability_grammar_normalizes_only_one_dot_prefix_and_bounds_resources -- --exact --nocapture` | 0; 1 passed. | Final candidate; source checkout cwd. |
| `final-source-port.raw` | `cargo test -p lykn-cli --lib config::tests::v2_network_capability_ports_require_decimal_u16 -- --exact --nocapture` | 0; 1 passed. | Final candidate; source checkout cwd. |
| `final-descriptor-port.raw` | `cargo test -p lykn-cli --bin lykn plugins::package::tests::registry_descriptor_version_presence_matrix_is_strict -- --exact --nocapture` | 0; 1 passed. | Final candidate; source checkout cwd. |
| `final-grant-render.raw` | `cargo test -p lykn-cli --bin lykn plugins::onboarding::tests::grant_preview_quotes_complete_arguments_as_literal_shell_tokens -- --exact --nocapture` | 0; 1 passed. | Final candidate; source checkout cwd. |
| `final-legacy-port.raw` | `cargo test -p lykn-cli --bin lykn plugins::onboarding::tests::legacy_runtime_net_scope_keeps_its_unbounded_numeric_port_behavior -- --exact --nocapture` | 0; 1 passed. | Final candidate; confirms legacy runtime scope. |
| `final-registry-render.raw` | `cargo test -p lykn-cli --bin lykn plugins::package::tests::registry_runtime_preview_uses_the_shared_whole_argument_renderer -- --exact --nocapture` | 0; 1 passed. | Final candidate; registry successful-preview renderer. |
| `final-generator-dist.raw` | `cargo test -p lykn-cli --test plugin_create bundled_generator_build_and_dist_admit_its_own_v2_metadata -- --exact --nocapture` | 0; 1 passed. | Final candidate; exercises generator build/dist and its own v2 descriptor. |
| `final-malformed-add.raw` | `cargo test -p lykn-cli --test plugins_add malformed_selected_and_unselected_capability_metadata_stops_public_add -- --exact --nocapture` | 0; 1 passed. | Final candidate; malformed selected/unselected public-add behavior. |
| `final-literal-runtime.raw` | `cargo test -p lykn-cli --test plugins_add declared_capability_requires_exact_grant_before_any_registration -- --exact --nocapture` | 0; 1 passed. | Final candidate; exact declared capability grants and denial behavior. |
| `final-populations.raw` | `cargo test -p lykn-cli --test plugins_add --test plugin_create --test plugins_package_dist --test plugins_package` | 0; `plugin_create` 11, `plugins_add` 15, `plugins_package` 1, `plugins_package_dist` 9; all passed. | Final candidate; source checkout cwd. |
| `clippy-current.raw` | `cargo clippy -p lykn-cli --all-targets -- -D warnings` | 0; strict Clippy passed. | Final candidate; source checkout cwd. |
| `fmt-final.raw` | `cargo fmt --all -- --check` | 0; formatting check passed. | Final candidate; source checkout cwd. |
| `generator-check.raw` | `target/debug/lykn check crates/lykn-cli/bundled/plugin-create/packages/plugin-create/mod.lykn` | 0; bundled generator source check passed. | Final candidate; source checkout cwd. |
| `generator-lint.raw` | `target/debug/lykn lint crates/lykn-cli/bundled/plugin-create/packages/plugin-create/mod.lykn` | 0; bundled generator source lint passed. | Final candidate; source checkout cwd. |

### Public v1 commands and environment limits

- Warm/unknown-cache compatibility receipt: `public-v1-add.raw` is the successful public add in consumer `/private/tmp/arc06-s03-public-v1.4KNHnO/consumer`, followed by invocation `plugin-fixture Ada`; both subcommands exited 0 and invocation printed `Hello, Ada!`. The recorded add arguments are `plugin add jsr:@lykn/plugin-fixture@0.1.0`. The executable token/prefix and complete environment are not present in the `.raw` file; the execution record attests use of the current worktree host. The fresh consumer's ambient cache state was not isolated or recorded as empty.
- Owned-cache cold compatibility witness: recorded CLI arguments were `plugin add jsr:@lykn/plugin-fixture@0.1.0` from `/private/tmp/arc06-s03-public-v1-cold.uA196f/consumer`, followed by `plugin-fixture Ada` from that consumer; both subcommands exited 0 and invocation printed `Hello, Ada!`. The invocation environment set `DENO_DIR=/private/tmp/arc06-s03-public-v1-cold.uA196f/deno` and `XDG_CACHE_HOME=/private/tmp/arc06-s03-public-v1-cold.uA196f/xdg`. The exact executable token/prefix is not in the raw output. These process details are retained only as tool-transcript/author attestation, not inside `public-v1-cold-add.raw` or `public-v1-cold-invoke.raw` themselves.
- The owned cold prestate (consumer held only `.gitignore`, `README`, `project.json`; owned Deno and XDG cache directories empty) was directly observed in a tool call before the first add, but that `ls` output was not saved as a raw file and is not among the 55 hashes/archive entries. Thus cold emptiness is attested from the contemporaneous tool observation, not independently replayable from the archive. No rerun or shared-cache mutation was performed for this index update.

### Count correction and raw coverage

- Correction to the earlier wording above: the gate's `ok | 482 passed` line at raw line 6209 is the documentation test runner (also previously described as Deno docs); it is the same population as the documentation summary at line 6211, not an additional Deno test suite. The separately reported primary Lykn/JS run at line 5690 is 1,578 passed across 67 steps. No standalone “Deno suite 482” population should be counted.
- All retained raw receipt files were hashed and packaged before this appended detail; this section does not change their contents. The archive covers the 55 raw receipts only; it excludes this Markdown index and the checksum manifest.

### CDC final readback qualification

CDC verified all55 current raw hashes and independently extracted archive13f8535b
against the manifest (55/55 matched). Canonical retention is this archive plus
manifest/index; redundant owned untracked c01-raw copies were removed after
verification. Extracted readback copies remain in the CDC owned root identified
by cdc-verification.md. Original raw paths describe archive members.
The final-provider-frontend.raw actual summary is1passed/0failed/0ignored/
10filtered, not9filtered stated in the appended row above; create11 agrees.
The nine-filtered number belonged to prior593 and is not applicable to dc.
No source/test rerun or history rewrite was needed for these index corrections.
