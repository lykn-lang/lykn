# S02b native lexical scope checkpoint

[Arc plan](../arc-plan.md) · [Slice ledger](../slice02b-local-stored-signatures/ledger.md) ·
[Prior baseline](s02b-boundaries.md) · [Proof packet](s02b-native-lexical.tar.gz)

The first increment addresses native pattern shadowing only. In a callback
that promises a number, an outer offset of 2 used to count as proof even
after an array pattern locally bound that name to "tea". The compiler
then emitted code that returned `40tea`. Nine such programs now fail at
compile time in both native modes. An unrelated name still gives 42.
The fix takes actual sites from the binding walker after examining the
initializer. It attributes no component type to a whole pattern.

## Why restoration matters

The [first candidate](s02b-native-shadow.md) lost formal parameter trust
after leaving a scope. [Correction 1](s02b-native-trust.md) fixed those
positives and grouped return checks, then failed a frozen owner test.
The lead also checked the opposite failure with the private producer
profile. A frozen Crate holds a mutable Option and a scalar. A nested
scope shadows the name of the Crate while a call changes the child through
an alias. Correction 1 accepted the stale child as a number. The checked
program threw at readNumber and the stripped program printed changed.
Both should fail compilation. Reading the separate scalar should print
11. Reading an untouched child should print 7.

The accepted repair reuses clear_invalidated_facts on the saved outer
environment and restores just the hidden bindings. It retains paths
invalidated in either scope. The same do scope handling applies during
ordinary inference and explicit-return checks, including scalar and mixed
groups. A scoped let preserves formal trust, and a separate pass over
explicit returns restores the full incoming state before checking the
normal result. This avoids applying the same effects twice.

## Verification

At 4d6dcb27 on codex/p21-a01-callbacks in lang/.worktrees/p21-a01-callbacks,
only the native Rust checker and its tests changed from 6f6a68bb.
Source SHA-256 `c893cb007336d4396ea924362f9977757235e1804ff8f09a9cd55ecaf9f628df`. CLI SHA-256 `14b964ff081e251a298ab3abd28b30d49ccf33600de959b9ecb395c6d0dcd280`.
The 560-entry packet has SHA-256 `3de38d6905ac9c9cc98d40bbc1b1eea7dcfa358ec060fc0330635e5daa10e3b0`.

The [CC report](../slice02b-local-stored-signatures/artifacts/cc-execution.md)
records the initial test failures, a rejected fixture, a corrected
diagnostic assertion and 75 passing native module tests. The lead's
make check passed 2,459 Rust tests across 70 groups with zero ignored
or filtered, 1,973 suite tests with 121 steps and 501 documentation
tests. The pinned Deno 2.7.7 DD-37 measurement was unchanged at 842,370
raw bytes, 388,728 minified and 114,686 gzip. The cap remains 114,688.
An isolated export passed all 25 focused tests. Source, embedded
compiler, staged expander and release CLI identities were checked.
The lead verified a fresh packet extraction, the matrix oracle and
these comparisons. CDC independently passed 62 checked and stripped observations
after correcting one diagnostic expectation. The post-commit cited-path
check passed for 66 documents and all eleven file hashes matched.
Test populations overlap.

The [independent replay](s02b-native-review.tar.gz) has SHA-256
`b22431cb40405a99d42487c8afe7daebb49b71505439821e27cdfe06a62f6407`.
It preserves the [reviewer's](../slice02b-local-stored-signatures/artifacts/cdc-observations.md)
first rejected expectation and corrected run. The lead extracted the
packet into a separate directory, supplied the verified executable at
target/p21-lead/lexical-cli and reproduced the final log and JSON receipts
byte for byte. From that directory run

```text
deno run --no-config --cached-only --allow-run=./target/p21-lead/lexical-cli,deno --allow-write=target/p21-cdc/s02b target/p21-cdc/s02b/verify.js
```

## Lead comparisons

* 436 records match the accepted input including emitted JS and normalized
  diagnostics. These include 16 frozen-effect records. The retained negative
  control detects both bad returns in correction 1, with the native check
  repeated across all four routes.
* Of 112 extra, pattern and explicit-return records, nine programs account
  for exactly 18 changed native emits and 36 repeated native check fields.
  The remaining outcomes match. Public and browser results stay fixed.
* Ten private mutable-profile cases print 8. Six frozen-shell cases cover
  both emission modes for the child rejection and two positive controls.
  The Lykn runner build warnings about names used in for-of are retained.
  The generated runner calls those bindings and fails on correction 1.
* The 548 default records include expected failures. The 144-record
  inventory still has 40 compile rejections, 31 runtime failures and 73
  completions. Both same-name initializer probes still hit the temporal
  dead zone on each route. The 20 ordinary-body differences among 24
  controls and the separate Public/browser rejection of the four frozen
  effect examples remain visible for LS-04 and LS-05. The Guide, skill,
  example and Book review remains LS-06.

## Replay

Start with a clean export of 6f6a68bb. Extract installed/target in order
from [S02a](s02a-installation.tar.gz), the [supplement](s02b-shadow-baseline.tar.gz),
the [first candidate](s02b-native-shadow.tar.gz) and [correction 1](s02b-native-trust.tar.gz).
From correction 1 also extract mutable/. Extract this checkpoint packet
and run the following at the export root.

```text
patch -p1 <lexical.patch
shasum -a 256 -c lexical-all.sha256
diff -qr packages/lang crates/lykn-lang/embedded/packages/lang
deno run --no-config --allow-read=installed,lexical compare-lexical.js installed lexical /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/installed /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/lexical
deno run --no-config --allow-read=installed,lexical check-patterns.js installed lexical
deno run --no-config --allow-read=installed,lexical check-returns.js installed lexical
diff -qr -x receipts.json mutable/installed mutable/lexical
diff -qr -x receipts.json wrappers/installed wrappers/lexical
```

The receipts include command paths. The diffs check emitted files and
execution logs. Inspect the diagnostic and status in wrappers/lexical/receipts.json.
To regenerate the native profile cases, use a matching lexical-cli and
empty result directories in a separate copy. Run each Lykn-generated
runner with its respective output directory.

```text
deno run --no-config --allow-run=./lexical-cli,deno --allow-write=mutable/lexical mutable/replay.js lexical
deno run --no-config --allow-run=./lexical-cli,deno --allow-write=wrappers/lexical wrappers/replay.js lexical
```
