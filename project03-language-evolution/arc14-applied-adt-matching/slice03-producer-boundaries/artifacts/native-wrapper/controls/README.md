# Native wrapper controls

The [driver](replay.lykn) varies three inputs across writable and
selected frozen producers, native check, checked and stripped output,
strict Public and browser. The [verifier](verify.lykn) requires 30 unique
rows, the expected diagnostic on each rejection and exact output on
each successful execution. It also checks the original native return
assertion failure. An observation driver exit alone proves no outcomes.

| Input | Ordinary | Frozen Crate |
| --- | --- | --- |
| [Original child](../../witnesses/native-frozen-opaque-child.lykn) | Reject the typed use | Reject the typed use after repair. At baseline only native admits it. |
| [Two fields](mixed.lykn) | No evidence for the number on reread | Print 11 from the protected slot and then `changed` from the actual child. |
| [Two cases](variants.lykn) | No evidence for the number on reread | Print 13 from Count even though Packed has a mutable child at the same index. |

## Replay

Use an isolated compiler checkout at the baseline or candidate.
Set `controls` to this directory's absolute path. Set `phase` to
`before` at `725bccc4` and `after` at the repaired revision.
Preserve Deno's dependency cache while isolating `XDG_CACHE_HOME`.

```sh
cargo build --release --locked -p lykn-cli
native="$PWD/target/release/lykn"
"$native" build
"$native" dist
config="$PWD/target/lykn/dist/project.json"
mkdir -p target/probe/target
cd target/probe
cp "$controls"/../../witnesses/native-frozen-opaque-child.lykn child.lykn
cp "$controls"/../../witnesses/compile-public.lykn .
cp "$controls"/{mixed,variants,replay,verify}.lykn .
"$native" compile compile-public.lykn -o target/compile-public.js
"$native" compile replay.lykn -o replay.mjs
"$native" compile verify.lykn -o verify.mjs
deno run --no-config --cached-only --allow-read=. --allow-write=target \
  --allow-run="$native,$(command -v deno)" replay.mjs "$native" "$config"
deno run --no-config --allow-read=target/observations.json verify.mjs "$phase"
```

The baseline [log](before.log) and [full observations](before.json.gz)
include the accepted native check, checked throw and stripped string.
Using the repaired expectations on these same observations fails on
[exactly three rows](negative-control.log). The [first verifier](verify-initial.lykn)
failed to compile because it called methods on array expressions.
The [diagnostic](verify-initial.log) suggested naming the receiver.
The corrected helper also groups each cond clause. Native compilation
reports unused-binding warnings for bindings used inside the loops.
The [repaired log](after.log) and [observations](after.json.gz) satisfy
all 30 checks. Only native frozen check, checked emission and stripped
emission for the original child change. All three now identify the
unproved `Option<:number>` argument.

Two further controls exercise [an earlier alias](resident.lykn) and
[a whole wrapper after a callback](reuse.lykn). Use native check and
both emission modes on each, selecting Crate for the frozen pass.
The latter already rejected at baseline. The earlier alias reproduced
the stale read in both profiles.

The coordinator also ran the native analysis suite on an
[in-progress diff](analysis-snapshot.patch.gz) before CC handoff.
The [33 passes and four failures](early-analysis.log.gz) exposed
overly broad treatment of a scalar alias, loss of a stale-child
diagnostic, an unsuitable primitive formal for an applied alias and a
test expectation that missed the constructor's own diagnostic.
A [second intermediate diff](second-snapshot.patch.gz) yielded
[34 passes and three failures](second-analysis.log.gz) after correcting
the alias formal. All 37 tests then passed, including the original tests.

## Retained comparisons

Use the [S01 commands](../../restart-reconstruction/README.md#retained-slice-01-comparison)
and the [existing producer driver](../../witnesses/replay.lykn). The
[380-row result](s01.json.gz) includes seven stack traces with the
isolated checkout path. Decompress the prior
[transfer result](../../restart-s01/observations.json.gz) into a file.
Compile [compare-root.lykn](compare-root.lykn) and run it from the new
compiler root, supplying that file and the old absolute compiler root
as arguments. Its only substitution replaces the current working
directory with the old one. The full JSON matches after this change.
The summary also matches the [prior diagnostics](../../restart-s01/diagnostic-summary.json).

For the 120-row replay use the same steps as above in a fresh directory,
copying the original witness directory's Lykn sources and running
its replay driver in place of the three-case driver. Compare the
[new log](boundary.log) against the [prior log](../../restart-boundary-replay.log).
The [full results](boundary.json.gz) record actual compiler and runtime
output. Exactly three native frozen rows for `shared-child-opaque-callback`
change from admission to a diagnostic at the typed number use.
Public, browser and ordinary native dynamic primitive behavior on this
distinct probe is unchanged. This is separate from the original
`Crate` probe, where the typed argument itself is an applied `Option`.
