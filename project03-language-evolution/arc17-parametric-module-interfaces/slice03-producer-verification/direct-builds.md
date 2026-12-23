# PV-01 · direct producer observations

**Accepted at `7584198f`** on the private branch. Independent replay
passed 5 native tests, 42 Public observations, 3 ordinary API checks
and 12 runtime lanes. All 11 file pins matched before and after the
isolated replay. The publishing suite and six Book examples passed.
The full combined gate remains due at PV-04.

Extract the [packet](artifacts/direct.tar.gz) in fresh scratch.
SHA-256 `eadbfa4cc0b7b2a5d46892ce9f43b011dce995c89e368689316c131f7316df48`.
Extract the two inner CDC archives separately. Follow REPRODUCTION.md
for the original candidate and REPRODUCTION-correction01.md for the
accepted version. The first candidate overlays release `9829360d` with
lead/source-pv01.tar.gz. The correction uses the committed source.
Check lead/source-pv01c.sha256 from that compiler root. Compile the
lead matrix.lykn with the release CLI and run the result twice using
the freshly prepared build and dist configs and separate output folders.
Run compiled values.lykn in each folder and compare the logs. Check
declarations.ts against the corrected CDC native-products tree.

The producer accepts a strict, closed unit of direct type declarations
and explicit typed exports. Native produces JS, declarations and a graph
in checked and stripped modes. Public produces checked JS and a graph.
A declaration or serialized graph conveys no authority. An issuer must
recognize the original build and verify all the supplied facts. The
compiler runs no producer code to decide. A separate consumer runs it
to check actual behavior.

## First candidate

The first corpus reproduced the private-owner selection error in
Public and the builtin owner error in native. Both rejected duplicate
exports. Native independent tests passed 4 of 5 and Public passed
41 of 42 observations. The full suite reached 1,931 passes and 121
steps before reporting two assertion failures. Both caught an extra
export on the ordinary compiler namespace. See [correction 01](correction01.md).

Retain the failed permission setups and the initial runtime oracle
correction in the packet. The first successful restricted JS run
reported 31 passes. Its log name was reused during the later broad
replay. An isolated repeat on the preserved initial sources reproduced
all 31 passes. Use the corrected 100-test run for final counts. An early
recheck ran against the still old build directory during refresh.
The identical rejection on fresh build and dist is decisive.

## Correction

Native rejected builtin names only on this opt-in path. Public required
an explicitly exported frozen owner and inspected the kernel exports
through the existing compiler. Its ordinary compiler module matches the
release exactly. Sandbox restrictions denied Deno children in 35 native
tests. With child processes available, all 1,468 library tests passed.
The 100 focused JS tests include both unchanged namespace suites.

The four copies of each JS module matched across source, embedded,
build and dist. The two stages agreed on six producer builds and
runtime checks. Payload alias updates remained observable even when
outer replacement failed. Private lookalikes failed. The TS consumer
checked branding, narrowing and both mutation policies. Default DD-37
measured 114,312 bytes gzip against 114,688.

Browser smoke used the existing native esbuild 0.27.4 and the staged
browser invocation shim. The first Deno bundler attempted to retrieve
a different tool version and failed offline. The ESM and classic
harnesses agreed under Deno. This measures a test harness with a single
producer. It does not publish an entry or establish browser DOM behavior.
