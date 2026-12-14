# Root Slice 05 preflight

Observed 2026-12-14 CST. These are independent preflight observations on actual
archived baseline inputs and a fresh consumer. Candidate documentation, browser
and final gates need their own exact-commit verification.

## CLI and package baseline

The language scratch at `/private/tmp/lykn-arc08-doc-baseline.ZiaDZ0pw` is a `git archive dcfed09d` of the
accepted package composed with the committed language baseline. Real
`make build-release`, `./bin/lykn build` and `./bin/lykn dist` all exited 0.
The tool ran on real Deno 2.9.6 at
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno`.

- CLI SHA-256 `73c7f756f84e4e74a598ace3b666ee45d4adda39d9ef2708e4a626813706c8ae`.
- Actual staged module SHA-256
  `cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f`,
  identical to accepted Slice 03.
- Raw files `root-cli-build.log`, `root-lykn-build.log`, and `root-lykn-dist.log`
  are in the language scratch.

## Book c76ab71

The Book scratch at `/private/tmp/lykn-arc08-book-baseline.snbNbOvZ` is a `git archive c76ab71`. The full
original-config mdBook build initially failed on the default PATH with no EPUB
renderer. Root found the earlier native mdBook 0.5.4 and Mermaid 0.17.1 and copied
those executables to the scratch's `toolchain/bin`. The offline locked Cargo
install of exact mdbook-epub 0.5.4 initially failed because the default Rust was
1.95.0; the same install with preinstalled `cargo +1.100.1` exited 0:

```sh
cargo +1.100.1 install --offline --locked --root "$PWD/toolchain" --version 0.5.4 mdbook-epub
env PATH="$PWD/toolchain/bin:$PATH" mdbook build -d target/baseline-full
```

Before the successful build, a sandboxed run with the correct binaries exited 101
when the actual EPUB backend could not fetch the Creative Commons badge already
referenced in the book. The same unmodified build with narrowly managed network
access exited 0, generating HTML and EPUB. The output log is
`target-baseline-mdbook-full.log` (SHA-256
`3faadfae50a85a47d8ae222e980f45e8baa50a1c3ccc022d9f941c2caad238be`).
The EPUB archive passed `unzip -tq`. Mermaid emitted its existing 0.5.0 vs 0.5.4
build-version warning. The CLI generated 178 Book test files from 439 runnable
blocks (19 existing skips) and returned 439 passed, 0 failed:

```sh
./bin/lykn test --docs /private/tmp/lykn-arc08-book-baseline.snbNbOvZ/src --fence lisp
```

Run from the composed language archive. Raw log `root-book-doctest-baseline.log`
SHA-256 `c01091371e882748a2f72d0342310ae2ba274bca9843421ed036fdf77e38fc4a`.
The canonical fence check includes compile-only checks. Native output claims
below come from standalone executions.

## Native before and fresh Hello, World

The unmodified Book snippet at
`src/part0/chapter1/2-first-program.md` lines 10–11 was compiled with the actual
CLI and executed in Deno. Stdout was exactly `Hello, World!` plus LF (SHA-256
`c98c24b677eff44860afea6f493bbaec5bb1c4cbb209c6fc2bbb47f66ff2ad31`).

The genuine external consumer at `/private/tmp/lykn-arc08-doc-consumer.vxClL44n` copied the real staged package.
The reused accepted Lykn Slice 03 preparation fixture read its generated
`deno.json` root `./mod.js` export and verified the target exists. Its derived
consumer mapping is saved as the native wrapper's `project.json`:

```json
{"imports":{"@lykn/consl":"./target/consumer/package/mod.js"}}
```

Root's `target/consumer/hello-package-probe.lykn` explicitly imports that
package and uses `consl:log`. The actual built baseline CLI invoked
`lykn run --cached-only --no-prompt target/consumer/hello-package-probe.lykn`
from this external consumer, exited 0, and stdout matched the original Book
program byte for byte. Source, map and stdout are retained in that consumer.
It uses the imported staged module by its package name and no registry access.

## Existing contracts example error and supported-form reference

Compiling original `examples/surface/contracts.lykn` and running its output in
Deno returns exit 1 after three clamp rows, with `ReferenceError: notEQ is not
defined` at the original `:pre (not= denominator 0)`. Inspection of emitted
source also shows undeclared `isNumber` in the subsequent postcondition. The
native replay's exact output and stderr are under `target/root-native-before/`.
This is an actual old-source failure before formatter execution.

For an independent corrected native reference, a scratch copy replaces only
those forms by `(!= denominator 0)` and
`(= (js:typeof ~) "number")`. Its actual compiled Deno run exited 0 and produced
12 rows, including the original exact three formatter lines and one runtime
timestamp. The original `console:log` calls were retained for this reference.
Copy, output and unmodified comparator are in `target/root-native-before/`.
The candidate comparison uses eleven exact deterministic rows plus the
observed numeric shape of the single timestamp. No console or host API was
replaced.
