# S02 correction04 — acquire temporary-file ownership before cleanup

Fourth candidate correction, count4/5. Input clean
fe96ff849e8130bf9dda817efb567490ad2c1278. Same approved CDC/review
gpt-6.1-sol/high and CC gpt-6-luna/high, whole-Arc02 Autonomous endpoint.
Source/index passes to CC on explicit issue; planning stays CDC-owned.
Preserve all issued bytes and original evidence. No external write authority.

## Required tooling policy

All authored research/helper/probe/orchestration/validation/evidence/JSON/
command-construction programs MUST be Lykn. No authored Python, JavaScript,
Node, Ruby or shell helper logic. No Python execution is permitted, including
parity/comparison probes; there is no Python execution exception. Native Rust
product/unit/integration harness remains Rust; authored process fixtures are
Lykn programs compiled through the actual host. Generated JavaScript/output
belongs only in owned ignored target paths and is not hand-authored tooling.
Direct native CLI/simple lifecycle and contributor Cargo/Deno/Make gates are
allowed; normal user/project workflows use Lykn wrappers. Do not repurpose
HOME/system variables, overwrite unknown outputs, broaden permissions, introduce
implicit -A/force/skip/noverify/allow-dirty or bypass trust/dynamic-code boundaries.
Preserve exact canonical gates and every failed/warning/unrun observation.
Explicit-path/static-LF commits and serial source/planning ownership apply.

## Concrete source finding and bounded family check

The fe canonical gate passed, and correction03's pre/post commit outcome repair
is source-resolved. A distinct preserve-unknown-output defect remains:
package_store.rs676 constructs TemporaryFile(Some(temporary)) before exclusive
create_new at677–683 succeeds. If that path exists, ? returns BeforeCommit,
then guard Drop708–711 deletes the pre-existing collision file/symlink. A stale
file/PID reuse suffices; no hostile concurrent edit is required.

CDC inspected the exact source; the same approved fresh reviewer independently
confirmed it. This is source evidence, not a claimed executed collision.
The requested source-local family check found no concrete sibling: PrepareGuard,
StagingPath and RuntimeCleanup acquire exclusively before arming; graph-work
cleanup executes only after create_dir succeeds; process fixtures own TempDir.
Do not expand into unrelated cleanup/compiler audit or a new allocator dependency.

## Required repair and meaningful proof

Arm temporary-file cleanup only AFTER successful exclusive acquisition. On a
collision/error before ownership, leave the pre-existing entry untouched and
report the normal precommit error. Retain cleanup of files actually created by
this operation, file sync/sole rename and explicit postcommit durability outcome.

Add a deterministic collision regression using the actual production acquisition
boundary (a small private helper/seam is fine, no production env/backend option):

- Pre-existing regular collision bytes and prior tool-lock bytes survive exactly;
  returned result is precommit, with no new lock selection.
- On tested Unix hosts, pre-existing symlink collision and its target are also
  preserved. Do not follow/delete the collision or replace it by retry/force.
- An acquired owned temporary file is still cleaned on subsequent precommit
  failure, while successful commit and post-rename sync-error cases retain the
  already-installed lock correctly. Preserve all earlier transaction/worker/
  native process cases.

Capture the first real regression outcome if executed before the repair; do not
manufacture a historical failure if the test is introduced after the fix.
No source/fixture repair by CDC, and no self-acceptance by CC.

## Return and gates

Use original allowlist, normally store/private native tests only. Focused tests,
fmt/Clippy, exact scoped commit/static actual-LF contiguous trailers, then send
SHA and run one captured unchanged canonical make check with known narrow
network route and committed-HEAD citations. Bind counts to the actual candidate,
do not add overlapping package/worker subsets or call local payload tests a
public JSR witness. Preserve607/e8 failures, green d4/2c/fe logs, slow-types
warning, docs exclusions and optional external-body limits. No unsupported
platform/Deno/Mycelium claim or skipped public-registry body.

All nine rows remain open pending CDC reproduction and actual public registry
witness. Full Arc02 remains authorized; no S03 source issue until S02 accepted,
no Arc03/project completion or publication/push/CI authority.
