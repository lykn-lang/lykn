# Slice03 — local lifecycle and composition

Status: accepted2026-12-09 at productdacb3a79, all nine rows done. Independent
macOS gates/both PTYs, fresh composition/workflow review and actual Ubuntu
run48240604239 canonical gate/final tracked diff pass. Historical checkpoints
and failed jobs remain in cdc-verification.md and owning evidence artifacts.
Issued after independently accepted S02 correction01.
Parent: [Arc01](../arc-plan.md). Acceptance: [ledger](ledger.md).
Source implementation is independently accepted. Assignment baseline was
c8251a68d1cec21aa2d99bf375db35a0e5437252, independently accepted S02;
source/planning status and ownership revalidated at issue.
Current [CC packet](cc-prompt.md).
Current source candidate dacb3a7968c367995a6ed15f0cfff75694019cb8 and actual
local evidence are recorded in cdc-verification.md. Source/index/planning
ownership returned to CDC; no product authoring remains active.

## Outcome and authority

A developer can use both local adapters with live stdin/stdout/stderr, finish
normally or interrupt a foreground long-running provider, and understand the
actual process boundary. A separate source provider and consumer example
demonstrate the public workflow without consumer compilation. The three slices
compose on the task branch; platform witnesses retain their real populations.

Duncan authorized the whole Arc01 in Autonomous Mode on2026-12-08: CDC
gpt-6.1-sol/high, CC gpt-6-luna/high, no fallback. Source remains exclusively
codex/cli-plugins-local in /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x,
lineage release82 unchanged. Planning stays in .worktrees/planning. Local
commits are authorized. No Arc02, merge, push, remote CI, publication, release
or propagation. At issue CC owns source/index and allowed slice evidence;
planning handoffs stay serial. CDC independently reviews and writes its own
verification/retrospective. Fresh approved CDC-model context reviews the arc
composition after stable source; it does not inherit child acceptance.

## Binding lifecycle boundary

Keep the current synchronous process boundary, inherited I/O and foreground
process group. Do not add an async runtime, signal-handler dependency, custom
supervisor, automatic timeout, retry, watcher implementation or descendant-tree
ownership promise. A provider may implement its own long-running/watch loop.
Normal terminal Ctrl-C reaches the foreground group; a cooperative provider
can observe SIGINT and perform its cleanup before exiting. Host exit on a
foreground interrupt follows the actual OS/process behavior and is documented
from evidence; do not promise one numeric code across operating systems.

Numeric selected-child exits propagate exactly. A selected child killed alone
without a numeric exit produces the existing command-identified host error1.
This is distinct from terminating the entire foreground group, where the host
can itself receive SIGINT. Killing only the host is not a supported guarantee
of arbitrary descendant cleanup. Do not silently upgrade that boundary in docs.

Source preparation remains a synchronous actual-host build in the provider
root, then direct runtime execution. Earlier source changes, failed builds,
owning imports/locks and permission rules remain intact. Inherited foreground
interrupts apply to those ordinary children; this slice does not invent build
cancellation transactions or claim all compiler descendants are supervised.

## Source-grounded implementation

Add crates/lykn-cli/tests/plugins_lifecycle.rs and tracked Lykn fixtures under
crates/lykn-cli/tests/fixtures/plugins/. The native Rust integration harness
owns process orchestration; all authored provider programs are .lykn, compiled
by actual CARGO_BIN_EXE_lykn. Generated JS/output lives only in unique ignored
target/lykn fixture homes. No authored JS/shell/Python helpers, new dependencies,
compiler/build-system changes or public SDK. Production plugins.rs/main.rs
should need no new lifecycle behavior; if a real defect appears, return its
actual reproduction to CDC before expanding beyond the tests/docs/example
allowlist. Repairs remain CC-authored and separately reviewed.

Reuse accepted harness discipline: Option<TempDir>, preserve/report its owned
directory on panic, clean successful owned fixtures, preserve unknown output.
Child/resource guards must reap or terminate only their own known processes
on failure. Never repurpose HOME or another system variable. Test deadlines
bound evidence collection and cannot become product timeouts or waived checks.
Use readiness/output events rather than fixed sleep as a success oracle.

For both adapter kinds, start the actual CLI from a nested consumer cwd and
read stdout/stderr concurrently. The provider prints a distinct ready marker,
waits for stdin, echoes distinctive input and exits with a known numeric code.
Observe ready before sending input, observe both streams while the child is
still alive, then assert payload/status. A whole-output assertion after exit
alone does not prove streaming. The source kind prepares its own independent
workspace; the consumer's declared product remains deliberately broken.

Unix-only signal checks use a dedicated process group created by Rust's safe
CommandExt::process_group(0). A Lykn provider installs a SIGINT listener before
printing PID/ready, keeps an event loop alive, prints a cleanup marker on
SIGINT and exits. Resolve an installed runtime to an explicit absolute program
path in test setup for the executable adapter, compiling its fixture with
actual Lykn. Its selected direct child is then the same runtime process as the
source adapter; signalling an inner Deno under an extra Lykn-run wrapper would
test the wrapper's numeric translation rather than the host's abnormal-child
path. Runtime PATH setup is not ambient plugin discovery.

After ready, send SIGINT only to the known owned negative process-group ID
using the native kill CLI; validate installed CLI arguments before use. Assert
cleanup output and bounded termination of host/provider, with no live fixture
process left. Separately send SIGTERM only to the known selected-child PID;
the waiting host must diagnose the command and return1. Do not send broad
process-name kills. Report host signal/numeric status honestly. Unix gating
must be visible; portable stream/status tests stay portable. No unsafe/libc or
new signal crate is required by this recipe.

CDC also performs an actual foreground PTY Ctrl-C witness using the public
CLI and the tracked Lykn provider. The automated process-group check and the
terminal witness are complementary. Preserve exact commands, source identity,
observed markers/status and process termination rather than asserting that a
passing unit test demonstrated terminal behavior.

## Integrated example and composition

Deliver examples/plugins/local-provider/ and examples/plugins/local-consumer/
plus examples/plugins/README.md. Provider has ordinary project.json, one named
workspace package with authored-source public export, a helper module and a
small useful command/help/long-running mode. Consumer project.json registers
it by lykn-project with an explicit sibling path and scoped runtimeArgs.
No generated output is tracked and no package installation/scaffolding is
added. README starts with actual lykn commands; compiler/runtime prerequisites
and permission ownership remain clear. An executable adapter recipe may point
at an explicitly supplied executable path; do not invent a portable bundled
binary or require a hand-written launcher. Existing public guide/skill/README
link to the delivered paired example and state lifecycle boundaries accurately.

Exercise the tracked example in an owned copied fixture so source trees remain
clean. Run list, provider help, normal command and source edit/rerun using the
actual CLI. Verify the helper marker, exact tail and consumer cwd/context.
Use a real broken consumer-build control and permission denied/explicit allow
control where needed rather than claiming independence from empty workspace
metadata. Compilation/preparation permissions remain separate from runtime.

On one integrated candidate, combine valid executable and source registrations
with a cross-kind duplicate, core collision and unrelated malformed entry.
Actual root help/list, disabled selection, normal valid invocations, escaped
core name and invalid core arguments must retain their expected ownership.
No provider may run for a core parse error. Distinctive sentinel/control output
is required. Reuse accepted fixture assets and regression tests where they
already discriminate; do not add a mirrored validator test matrix merely to
increase counts. Arc fresh review later checks the delivered assembly itself.

## Gates and platform evidence

Focused commands: binary units, plugins_lifecycle, plugins_project,
plugins_executable, run_permissions and scaffold_runway. Then canonical
make check, whose docs gate is already included. For make check request narrow
require_escalated network access from outset because existing isolated macro
caches fetch pinned astring; retain earlier failure applicability rather than
rediscover it. Inspect source/test/docs before the full gate. If capturing a
log, redirect the original invocation to an owned ignored target path; no
duplicate green run merely to export it. After explicit-path source commit,
rerun make check-cited-paths against committed HEAD.

macOS host checks are local witnesses. The existing actual supported hosted
route is Ubuntu; fresh Linux lifecycle/runtime evidence on the exact Arc01
candidate remains required. No established available local Linux substrate
was found and no environment/remote action is authorized. Keep the Linux row
open pending the Operator-approved concrete route in the parent platform
record. A source candidate may return with that external witness explicitly
pending; it cannot be declared accepted or used to close the arc yet. Do not
install/start/pull/push or trigger CI implicitly. Preserve portable code/tests
and gate Unix-specific tests, without inventing a Windows runtime claim.

Closing report records exact counts/exits, warnings, failures and unrun
populations; failed observations stay intact. Independent cdc-verification.md
walks each row. cdc-retrospective.md is required at real closure. No child or
arc ledger row becomes done from doer attestation alone.

## Assignment readiness and history

Prepared during S02 correction's explicit planning-only handback. CDC read the
actual accepted executable harness and source build/runtime wait paths,
parent contract and lifecycle/platform obligations. Existing foreground behavior
supports the bounded recipe. S02 is accepted atc8251a68 after independent
207/8/4/16/1/full-gate/citations reproduction. Its correction changed only
static metadata/path-test/preservation/permission controls; lifecycle paths
remain as inspected. Source is clean at the exact accepted identity and
release82 remains unchanged. Nine concrete rows cover the inherited process
boundary and separate platform gate; no material architecture change is proposed.

| Date | Assignment | Predecessor | Reason | State |
|---|---|---|---|---|
| 2026-12-08 | cc-prompt.md | none | Complete local lifecycle, public paired example and integrated controls after accepted S02 | Issued; CC owns source/index/allowed S03 evidence until serial handback |
| 2026-12-08 | CC candidate return | cc-prompt.md | Return scoped source candidate, nine-row attestation and exact gate applicability | Source handed to CDC; all rows remain open; independent review pending |
