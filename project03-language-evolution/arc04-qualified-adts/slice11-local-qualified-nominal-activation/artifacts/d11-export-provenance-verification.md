# D11 export provenance and real consumer verification

2026-12-17. This checkpoint keeps request-based private activation.
The S11 ledger remains open for default activation, the public
transition and the composed browser size gate.

## Baseline and scope

Private source `85dbb48207edc5215374f502618fc32b85e2df95`
was composed in scratch with release
`4bd75e45b7dea4abb7a06ebde0183b8b158ac8c7`.
The pre-D11 composition tree is `e9612c94e4ab235a5407f9a23c4003587689f3e7`.
It contains the actual latest package staging changes at this preflight.
The paired Book remains at `385e35fa0058c3e9afa7c9367c7d669100ddad4f`.
Measurements used official Deno 2.7.7 for the browser cap and Deno
2.9.6 for the runtime, strict consumer and public-route checks.

The change diagnoses a strict named case export when the actual
root binding disappears on qualified private activation. Existing root
functions, values, imports, surviving dormant case bindings and emitted
active namespaces preserve their own bindings. Direct aliases retain
their provenance. The diagnostic points to the direct source export
occurrence. Real macro-produced exports give the same diagnostic.
The native macro witness has source location `0:0`, because its
expanded export loses the source span. No public ABI changes.

## Real consumer findings

| Boundary | Actual observation on the pre-D11 compiler |
| --- | --- |
| Named flat and native inline producers | Real ESM consumers import the constructors and zero-field cases successfully. Direct compiler declarations support the inline named type. |
| Ordinary function next to same-spelled ADT case | Real runtime exports the ordinary function and returns a string. The native declaration also advertises a phantom constructor overload, accepted by a separate strict TypeScript consumer. |
| Alias with and without a qualified trigger | Triggered producer imports as a real namespace. Untouched dormant alias fails evaluating its module with the missing namespace. The current generated alias declarations say `unknown`. |
| Checked private ADT exposure | Strict TypeScript accepts a plain tagged value via structural DTS. Actual runtime rejects it at the checked nominal parameter. |
| Direct triggered owner export | Native rejects the otherwise unknown root `Outcome`. Public emits the namespace, and a compiled ESM consumer prints `29 Rejected`. |
| Case-name collisions with real surviving bindings | A compound real ESM consumer imports two selected namespaces and one still-present dormant case. It prints `Third 8 Common`. |
| Literal staged package payload | Real staged runtime root and subpath imports pass. Direct build DTS contains the declarations, while dist creates JS inference stubs and omits them from the npm `files` list. A real strict TS consumer cannot use the missing named types from that payload. |

The pinned literal corpus search found a tracked inline runtime
producer and guide examples, with no matching package/library
producer or Book example in the searched shapes. This search has
no authority over external consumers.

The [legacy-to-v1 transition proposal](legacy-to-v1-transition-proposal.md)
records the remaining decisions and standalone acceptance for
declaration staging. The local fixture sources, generated output,
route logs and independently reproduced evidence are under
`/private/tmp/lykn-s11-export/`.

## Candidate verification

- Native `8ae52ff5e0e4e46efcd153fe4ca7222d266999a5` and Public
  `fcb4717de21dfc45e3e9977b7aa829f0af2def36` are committed only on the
  private compiler branch. The private worktree is clean.
  Both landed diffs match the verified scratch composition
  `37d22cb32e1efa1a350aba0d3917b5b89314f5aa`, tree
  `97361390067b0b9f9062163fb98f06c112241ef4`.
- Canonical `make check` passed on that exact composition, including
  native workspace tests, cold embedded M6, 1,793 suite tests
  (98 steps) and 490 documentation tests. Sol independently ran
  23 native sources across check, checked and stripped modes,
  verified the Public test population and reproduced genuine
  native, Public and browser ESM consumer behavior. The Public
  and browser multi-case inline rejection predates D11. So does
  the CLI routing that ignores `--no-strict` with `-o`. Lax stdout
  uses its separate compile path.
- The real JavaScript writer of native kernel JSON preserved the
  same consumer output `Third 8 Common` in checked and stripped
  modes. The real staged and manifest-admitted runtime candidate
  again printed `7` and `9 Rejected 10`. Its installed package held
  only `inline.js`, `mod.js` and `package.json`, and dist again
  replaced the build's `Outcome` declaration with an inference stub.
- The canonical browser meter exits 2 against the unchanged 81,920
  gzip cap. D11 measures 638,476 raw bytes, 295,978 minified bytes and
  84,789 gzip bytes. The gzip delta is +427 from the pre-D11 control
  (84,362). This is the immutable D12 experiment baseline.
