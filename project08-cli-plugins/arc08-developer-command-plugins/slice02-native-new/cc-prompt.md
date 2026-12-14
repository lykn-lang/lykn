# CC implementation — Arc08 S02 native new

Current initial assignment project08-cli-plugins/arc08-developer-command-plugins/
slice02-native-new, same CC `/root/cdc_arc08/cc_arc08`, OpenAI gpt-6-luna/high;
CDC `/root/cdc_arc08` Sol6.1/high, independent slice reviewer. Explicit whole
Arc08 Autonomous/root GO applies; stop at08, no book/Arc09/Bitwig/human UAT.
S01 accepted8/8 at3c4c0922bb5d18845df26d9cfccd061ddf3f0fcf,
treeffdbfbe71dfec3089b8d5ec0941dd9e6aa7d573d. Use same attached protected task
checkout `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`,
branch `codex/cli-developer-commands`; inspect actual status first.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
MUST be Lykn; NO Python execution/parity exception, Node/handwritten JS or
shell-as-logic. Direct native CLI and product Rust/tests proper. No bypass,
assertion weakening, skips, broadened grants, retry/sleep/serialization fixes.
Protected-codehome source/index/Git/build/test/output mutations use native
escalation UPFRONT. Root owns fresh GH/local-release receipt before EACH source
commit, overlap/rebase/transport; no stationary-tip prerequisite or contributor
remote/ref actions. Exact eight-path scope below; preserve concurrent work.

## Bounded intake

Read this prompt and sibling plan/ledger, arc current capability/S02/authority
and ledger; current project AGENTS and source AGENTS. Reuse reliable already
loaded framework/Rust/testing/source guidance and prior receipt coverage; reload
if context lost it, without a broad history/intake loop. Required source:
main.rs complete New Args/dispatch, New-owned section from check_project_name
through find_local_testing_package, and all callers/tests of those symbols;
config.rs write_overlay/remove_from_overlay/write_overlay_file and their tests;
complete scaffold_runway.rs (159 lines at baseline); accepted native/lint.rs and
native/mod.rs registration pattern; native_fmt.rs Fixture copy/env sections;
README Quick Start and CLI guide ID-00. Query whole crates/lykn-cli for New
helper callers, old Commands::New/cmd_new and inventory assertions; inspect all
matches. Plugin create uses its own plugins/scaffold.rs parse_name, not New's
validator. No shared-name refactor. Optional history remains reference-only.

Record concise loaded extents/complete query coverage and source-cited contract
readback in owning artifacts/execution.md, recovering truncated required reads.
After CDC coherent-readback acceptance, execute the exact eight-path lease;
root GO already authorizes this routine handoff. All8 rows proposed,0/5 fixes.

## Settled recipe and source allowlist

1. New `crates/lykn-cli/src/command_host/native/new.rs`: Args `{name:String,
   path:Option<PathBuf>}` with original docs/long path and original about text
   `Create a new lykn project`; command/handle shape mirrors native lint.
   Return CommandOutcome, no process exit hidden in owned helpers. Register in
   `crates/lykn-cli/src/command_host/native/mod.rs`. In
   `crates/lykn-cli/src/command_host/mod.rs` inventory becomes native fmt/lint/new,
   legacy8/core3/help1, total15. In `crates/lykn-cli/src/main.rs` remove New enum,
   dispatch arm, cmd_new; move all exclusively owned validators/templates/
   constants/copy/overlay/search helpers AND existing related unit assertions
   intact into new module. Leave test-wrapper and plugin-create code unchanged.
2. Preserve check_project_name exactly: empty/error text, allowed ASCII lower/
   digits/hyphens and initial-letter rule. Do not tighten trailing/repeated
   hyphens or turn runtime name1 into Clap usage2. Missing positional/unknown
   flags remain typed usage2. Name validation happens before filesystem work.
3. Keep display project path `path.unwrap_or(".").join(name)` unchanged.
   Resolve actual I/O against NativeInvocation.cwd using a separate PathBuf;
   retain original spelling in EVERY diagnostic (including nested overlay
   errors). No global cwd/env mutation or external context JSON. Preserve exact
   create order packages/name, test, bin; templates in current order; install
   current_exe; optional testing overlay; silent best-effort git init; final
   next-step stderr text. First error returns1 and leaves existing partial work;
   no invented rollback/delete/atomic transaction. Existing destination refuses
   before any write; no changes to template contents/dependencies/tasks.
4. Product install remains Rust fs::copy of actual current_exe, same Unix0755
   behavior/errors. New must require no external cp/Deno/git/project to create
   a project. Local testing search checks executable ancestors FIRST, then
   invocation-cwd ancestors; same packages/testing/mod.lykn+macros.js predicates
   and canonicalize fallback. Preserve trailing slash, key order and exact
   project.local.json bytes, or no overlay if no package is found. git Command
   uses resolved destination current_dir and null stdout/stderr; absent git
   remains nonfatal without adding a warning.
5. `crates/lykn-cli/src/config.rs`: avoid duplicating its overlay JSON writer.
   Add narrow `write_overlay_with_display_root(root:&Path, display_root:&Path,
   entries:&[(String,String)]) -> Result<(),String>` helper. Existing public
   write_overlay delegates with root for BOTH roots, preserving every caller.
   Reuse read_overlay_imports and exact renderer; private write_overlay_file
   delegates to a display-path-aware internal writer with identical path for
   old calls. New passes resolved I/O root and original display root. Failure
   remains `cannot write DISPLAY/project.local.json: OS_ERROR`; New's outer
   original `error writing local testing overlay DISPLAY/project.local.json:`
   prefix remains too. This is additive shared I/O support, no CLI/SDK/schema
   feature or existing API change. Because config is library-owned and native
   providers binary-owned, this callable helper is pub: an additive Rust service
   API. Document `# Errors` and resolved-root versus display-only-root behavior;
   do not claim there is no public Rust API addition. Add one actual write-error test where the
   overlay target is a directory and display root differs from I/O root;
   retain all existing config tests. Include actual literal success bytes and
   old write_overlay wrapper compatibility; no unrelated config/effective-config
   refactor. Normal generated overlay bytes unchanged.
6. New `crates/lykn-cli/tests/native_new.rs`: actual process/registered-return
   controls below. Use established Unix separate cp/non-Unix fs::copy for TEST
   fixture setup only; normalize NO_COLOR1/removeFORCE_COLOR, null stdin. No
   runtime skips/UID probes, retries or serialization. Runtime fs::copy stays.
7. `README.md` and `docs/guides/15-lykn-cli.md`: narrow New shared-native-host /
   bootstrap alignment preserving source-only/local-binary examples. No book.

Exactly these eight source paths govern; no new engine/runtime/dependency/
workspace/plugin-management feature. Rust Args/returning outcome and explicit
display/I/O policies reuse reviewed guidance; source-only philosophy preserves
the generated source/config versus ignored build distinction.

## Discriminating proof and validation

Registered unit test must obtain actual new registration through catalogue and
regain control after success and expected1 errors; invocation cwd differs from
process cwd. Move old New name/template tests intact. Literal expected file
contents for all seven generated templates (project.json, package deno.json,
mod.lykn, mod_test.lykn, README, LICENSE, .gitignore) must come from inspected
baseline bytes, not call production template helpers to compute expectations.
Assert actual copied executable bytes/version and Unix0755, exact success
stderr/empty stdout, directories and no generated JS in source. Preserve names
like `a-` accepted by old validator. Test missing-name/invalid-name/existing-dir
and parent-is-file I/O failures with exact statuses and stable diagnostics;
earlier files remain unchanged on refusal. Partial-work policy stays as code,
without engineering races merely to inject every possible OS error.

Cold copied binary from project-free Unicode/space cwd with empty PATH creates
project (git absent is silent) and installed binary runs --version/help/lint.
Checkout executable creation proves optional overlay points to existing local
testing; existing scaffold_runway proves generated local binary build/test/run
and checkout-local JS compiler special-path compilation. Explicit relative and
absolute --path plus handler cwd prove resolution/display separation. New
overlay library failure control proves nested display error without globalchdir.
Typed help, catalogue inventory/protection/static help and existing controls
remain; no debug CLI or new harness.

Focused commands: `cargo test -p lykn-cli --test native_new --test scaffold_runway`,
binary command_host tests (including moved New unit tests as needed), and
targeted library overlay tests. Run format/clippy as needed through existing
commands; final canonical `make check` after final edits, once, then commit
same gated bytes under fresh root receipt. Normal committed cargo package-list
without dirty bypass confirms native/new.rs and tests/native_new.rs inclusion.
No duplicate docs gate or full rerun merely for committed label. Preserve ALL
failures, original native exec/poll result before formatting, completed numeric
exit, actual selected counts and full direct raws. Record returned result/
session fields when received, qualify raw/tool truncation, never infer exit
from footer or reconstruct. Transcript export is not an additional gate.

Send actual eight-path diff/candidate intent to CDC before EACH source commit
for root fresh receipt; native escalation, literal bodyfile, git commit --only
exact paths and contiguous Codex/Billo AI trailers. No remote action. Return
all source/index/Git/build/test/output leases promptly with immutable commit/
tree/status, CC closing report walking all8 proposed rows, artifact inventory,
budget0/5 and bubble-up. CDC independently accepts/retains affected evidence,
completes retro and opens S03 within the same Arc08 authority.
