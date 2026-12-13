# S03 correction01 — strict admission, generator ownership and literal grants

Assigned to the SAME approved OpenAI gpt-6-luna/high CC. Preserve original
242-line prompt5d0e3370, naming addendum85468d74 and accepted schema-contract.
This is the first S03 correction,0/5 pending complete readback, then1/5; no reset
of S01used3/5 or S02used2/5. Initial candidate remains historical proposed-done.
No new Operator choice is pending. Root explicitly approved these bounded
original-contract repairs, including useful whole-argument safe quoting.

Source task home:
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang
branch codex/cli-plugin-onboarding, exact clean baseline
593a0a1d9cf2348ba095ae755403e3ccf6089926,
tree1ffb8921ab4fad08028d4f729468c52e0b13bdd6.
CDC currently owns source/index/build; transfer only after readback accepted.
No old release/book checkout writes or S04 work. Canonical planning belongs CDC;
CC may append ONLY this slice's artifacts/cc-execution.md and closing-report.md.

Read full [review](artifacts/cdc-593a-review.md), current slice/ledger, original
prompt/addendum/contract applicability and changed source below. Retain actual
prior complete guide reading; reread uncertain/changed rules. Do not restart
unchanged full guides or hold edits on proof that can only follow repairs.
Return concise source-cited readback: all four fixes, boundaries, discriminating
tests, raw capture and ownership/commit recipe. No edits before accepted readback.

## Exact repairs

1. Update bundled generator's OWN
   crates/lykn-cli/bundled/plugin-create/packages/plugin-create/deno.json to2,
   retaining its normal exports/assets/permissions. Commands may be absent/empty
   so existing basename fallback applies. Generated child template already2;
   preserve NAME<=128/commands[] above128. Immutable public0.1.0 staysv1.
   Verify actual ordinary generator build/dist admission and emitted own v2
   descriptor, not merely child creation. No new builtin privilege/profile.

2. config.rs::normalized_capability_path currently checks raw get(1)==':' before
   strip_prefix("./"). Check drive shape of normalized path as well. Both
   metadata and grant decoding use this authority. Reject './C:/foo' and drive
   relative forms without rejecting './config/file' or explicit '.'. Preserve
   existing path grammar, FS-root refusal and separate runtime/path ownership.
   Do not promise Windows execution or broader confinement.

3. config.rs::validate_capability_host parses u16 without checking digits;
   onboarding.rs::validate_explicit_runtime_args already checks digit spelling.
   Share narrow lexical predicates for command name, env name and HOST[:PORT]
   through the existing library/binary boundary, as the initial prompt required;
   delegate existing CommandName and bounded-runtime env/net checks to those
   predicates. Keep v2-only length, SDK reserved env and u16 port-range bounds
   in v2 admission. Do not newly bound legacy names/env/net lengths or change
   legacy numeric-port population. No general validator/policy framework.
   All malformed declarations, including unselected ones, must fail admission.
   Cover '+80', '-1', empty/non-digit/multiple-colon and >65535 v2 ports;
   valid0/65535 and ordinary legacy accepted input controls retain exact scope.
   Exercise source AND descriptor admission, plus public add malformed-unselected
   and selected negatives with unchanged consumer/cache/lock state.

4. onboarding.rs::format_registry_grants currently emits resource:? inside a
   copy-looking --grant flag. Add a tiny native whole-argument single-quote
   renderer, escaping apostrophes with the standard close/quoted-apostrophe/open
   sequence. Render the complete `--grant=CATEGORY=RESOURCE` argument, not only
   its value. Use for requested/provided/missing tokens across local/registry
   output. Keep valid spaces, $, $(), apostrophe, backtick and Unicode data
   accepted; do not blacklist them. Existing debug-quoted general diagnostics
   may remain clearly diagnostic data, not falsely labeled executable tokens.
   Exact native string assertions must distinguish safe whole argv for those
   characters; update old preview assertions. Invoke normal installer with
   literal argv carrying such declared paths and invoke a harmless actual
   provider reading/writing the exact literal path. Never execute metadata text
   through a shell, including as a test. No authored processing helper.

## Evidence and regression recipe

First add discriminating targeted regressions for the current failures, then
repair. Record actual commands/status; retain red attempts if run. Existing
native config/descriptor/unit/public-process harnesses suffice. Keep no-provider-
execution oracle and default permissions unchanged. Do not add lint suppressions
or broaden fixtures into a general metadata framework.

Run focused source/descriptor matrices, selection/consent, generated renderer,
public create/build/test/dist/add/invoke, actual generator-own v2 dist check,
existing staged verified-v2 and actual immutable public-v1 compatibility. Retain
tool-lock/override/asset/default denial regressions from original prompt.
The current public frontend witness is plugin_create.rs's
public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host: run it by
name with --exact --nocapture and capture its native output. Attribute native
build, JS public mod.js emission and explicit metadata/assets staging separately;
pre-add/post-invocation runtime bytes and buildPolicy existing remain essential.

At the final named candidate, run unchanged full make check (native escalated
at this authorized spaced task home if normal permission blocks), appropriate
fmt/strict Clippy, git diff --check, normal cargo package -p lykn-cli --list.
Package inventory must include both private src/test-compile.lykn and
src/test-resolve.lykn plus retained generator and updated template metadata.
Record exact package member paths/count from actual output, not an old number.
Do not change gates/selectors or fabricate skipped foreign-host proof. Actual
Linux is still pending; do not claim Mac establishes another platform.

For EACH final full gate, package inventory, named frontend and new targeted
control, redirect native stdout+stderr to an owned named raw file and inspect
the native tool exit status. A direct command `... > owned.raw 2>&1` is enough;
the tool response supplies status. Retain raw files in a compact durable archive
under artifacts/, plus a Markdown index of exact argv/cwd/commit/status/counts
and hashes. No Python/Node/JS-eval/Ruby/shell-as-logic to process evidence.
Do not infer unretained593 totals or relabel593 attestation as captured proof.

All new helper/orchestration/validation/evidence/JSON logic for Lykn MUST be
Lykn. Product Rust and native Rust tests are permitted; native commands/simple
filesystem lifecycle only otherwise. Do not repeat earlier ad hoc JS-eval policy
deviation. No remote/publish/merge authority. Preserve unknown local changes.

Use explicit named file lists, git commit --only --file an exact body file with
adjacent Co-authored-by: Codex <noreply@openai.com> and
Co-authored-by: Billo AI <ai-engineering@billo.systems> trailers. Inspect actual
git show -s --format=%B HEAD before claiming compliance. Return exact full
commit/tree/clean status, delta file list, final gates/raw archive and scoped
results. Append correct artifacts/cc-execution.md, update closing-report.md;
do not rewrite initial593 receipts/history. Return source/index/build/evidence
lease explicitly to CDC with no active processes. CC proposed-done is not
independent acceptance; all37 child/nine arc/platform/human rows remain open.
