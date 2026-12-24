# S02b lexical trust and ordered returns

**Superseded after independent review.** [First candidate](s02b-native-shadow.md) ·
[Scope](s02b-boundaries.md) · [Evidence](s02b-native-trust.tar.gz) ·
[Slice ledger](../slice02b-local-stored-signatures/ledger.md)

On 6f6a68bb the first correction changed only the native parametric
construction checker and its tests. It restored formal parameter trust
across nested scopes and handled grouped bindings on ordered return
paths. Those repairs fixed the earlier mutable-profile failures. They
also introduced a separate stability rule for hidden names. It lost
frozen owner evidence after an opaque call.

The [654-entry packet](s02b-native-trust.tar.gz) has SHA-256
`6acf26791128f51c432caf422790f536df8f53747997401b007d278c35bc6d6b`.
Source SHA-256 `92d061f64ea258a068e1237382a45f6164f6a51bf50b34b8d4509d4cc811a3fa`.
CLI SHA-256 `264bad3c5a147530505dddd1569d8fe7202e0a9ee8a08347284eeb8eacd4e209`.

## Review findings

CDC's frozen-effect control passed on 6f6a68bb. Inside a typed callback
a nested do bound a local array element named current and logged effect.
After that scope, matching the original Parcel should print 8. The
candidate incorrectly required an unguarded fallback. The lead confirmed
the same failure with an explicit return. The distinct-name and let
controls still printed effect then 8. Both native modes agreed. Public
and browser rejected all four at the callback result before and after.
This existing difference remains visible in the ordinary-body work.

The prior 532 records passed. Of those, 420 stayed fixed. The 96 pattern
and extra records and 16 return records changed only for the nine
intended native rejections, including repeated native checks beside
each route. The ten private producer-profile observations all printed 8.
The focused 25 tests and make check passed, including 2,457 Rust tests
in 70 groups with zero ignored or filtered, 1,973 suite tests with
121 steps and 501 docs. The pinned browser gzip count stayed at 114,686.

## Replay

Use a clean export of 6f6a68bb. Extract installed/target from the
[S02a](s02a-installation.tar.gz), [pattern](s02b-shadow-baseline.tar.gz)
and [first candidate](s02b-native-shadow.tar.gz) packets, in order.
Then extract this packet. The lead replayed the following after extraction.

```text
patch -p1 <repair.patch
shasum -a 256 -c repair-all.sha256
diff -qr packages/lang crates/lykn-lang/embedded/packages/lang
deno run --no-config --allow-read=installed,repair compare-repair.js installed repair /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/installed /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/repair
deno run --no-config --allow-read=installed,repair check-patterns.js installed repair
deno run --no-config --allow-read=installed,repair check-returns.js installed repair
diff -qr -x receipts.json mutable/installed mutable/repair
```

Compare installed/effects.log and repair/effects.log separately for the
later regression. Read the raw results in each target/p21-lead/effects.
The 144-record matrix oracle also replayed from repair/ with check-s02.js.

The mutable probe selects MutableControlMarker as the frozen owner so
Parcel stays mutable. The initial CLI invocation with an output option
was rejected. See mutable/rejected-output-option. The Lykn runner uses
compiler stdout. The build warned about names referenced inside for-of.
Inspection of the emitted runner and its actual executions confirmed
those references. The receipts contain different command paths.
To regenerate in an empty mutable/repair with the matching repair-cli,
run `deno run --no-config --allow-run=./repair-cli,deno --allow-write=mutable/repair mutable/replay.js repair`.
