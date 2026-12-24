# S02a local fact installation

[Arc01](../arc-plan.md) · [S02a](../slice02a-browser-compiler-size/ledger.md) ·
[Previous candidate](s02a-initialization.md) · [Additional controls](s02-local-binding-controls.md)
· [Replay](s02a-installation.tar.gz)

Packet SHA-256 `d09ee0811b4a3e7505c549beb30ec2f6325a97e4d3e7a269e99311cef072d889`. Dedicated source home
lang/.worktrees/p21-a01-callbacks on codex/p21-a01-callbacks.
The input is 27b34b68 plus the corrected snapshot. The cumulative
installed.patch and separate example reproduce this checkpoint on the
same base. The expander SHA-256 is
`f75a59612b4e2a501b5f7dcd529e3556b98246e2cb80b1ba4f1f77723a2a4b86`.

## What changed

Previously four loops in checkParametricConstruction installed local
binding evidence separately. They now give installLocalFact an already
inferred fact and the AST used to establish finite numeric provenance.
The inferred let path passes null for explicit any. This withholds
literal proof while preserving the actual fact. The shared helper
evaluates no Lykn expression. For patterns it records a shadow without
assigning the whole initializer's fact to each leaf. The finite mark
still requires matching the atom name.

The existing bindingNamesInPattern returns an array. The caller in do
inference can therefore walk the returned sites to maintain unproved
names and arm payloads without reinterpreting a pattern. That caller
computes the source flags before invalidation. The separate stores do
not participate in installing the main fact. Callable alias lookup,
effect handling, branch copies and annotation checks stay with callers.
I reviewed the diff against the prior export and the binding helper.
Only expander-core.js and its verbatim embedded copy changed in this step.

## Budget and gate

| Checkpoint | Raw | Minified | Gzip | Margin |
| --- | ---: | ---: | ---: | ---: |
| Previous held input | 842,975 | 389,075 | 114,751 | −63 |
| Shared loop with caller-computed flag | 842,717 | 388,954 | 114,726 | −38 |
| Shared loop and finite guard | 842,370 | 388,728 | 114,686 | +2 |

DD-37 used pinned Deno 2.7.7 and the existing make bundle-size-check.
The intermediate result is from CC. The first lead run had the final
canonical input throughout, but the tracked mirror was being refreshed.
I repeated the gate after confirming mirror parity and a stable patch.
The two measurements agree. Keep the repeated run as the authority.
No cap or entry point changed. The new checkpoint saves 65 bytes here
and 411 against the 115,097-byte functional candidate. Two bytes is
insufficient to assume any subsequent feature fits.

## Independent validation

The installed CLI hashed to
`134c636409d976385609a366a8d92feab620b19a878ac0923cfbc1fd50e444a8`.
Both compiler copies matched. Lead make check passed build, lint,
2,450 Rust tests across 70 groups with no ignored or filtered cases,
1,973 suite tests with 121 steps and 501 documentation tests. The
committed check-cited-paths passed both before and after the source
checkpoint at 6f6a68bb (66 documents). All eleven files retained their
tested hashes. This checkpoint includes the held S02 functional changes
and size work on the task branch. S02 and release integration remain open.

CC ran 212 tests. [CDC](../slice02a-browser-compiler-size/artifacts/cdc-local-bindings-review.md)
independently passed 213 tests and 28 steps, verified the real macro
route with fresh cache extraction and measured the same gzip result.
Those populations overlap. A separate lead export passed 25 focused
tests. All 380 prior records matched the functional input. The enlarged
comparison with the corrected input passed all 444 records, including
the 20 outstanding ordinary-body differences among 24 controls. Lead
unpacked the 509-entry archive on a clean base and verified all 11
hashes, both compiler trees, the 144-record oracle and 444 comparisons.

## Replay

Use a clean 27b34b68 source export. Unpack the packet, apply installed.patch
with patch -p1, copy stored-functions.lykn into examples/surface/ and
verify installed-all.sha256 with shasum -a 256 -c. Compare packages/lang
with crates/lykn-lang/embedded/packages/lang recursively. Use Deno 2.9.6
for make check, with a fresh absolute XDG_CACHE_HOME. Use the pin above
only for the size command.

For captured replay, extract corrected/target from the previous candidate's
packet beside installed/ and unpack this packet to add the new controls.
The last two arguments are the original paths to normalize in diagnostics.
The comparison fails if successfully emitted program text changes.

```text
deno run --no-config --allow-read=corrected,installed compare-installation.js corrected installed /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/corrected /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/installed
```

Read the [extra cases](s02-local-binding-controls.md) before using these
as expectations. In particular, baseline equivalence preserves a native
type error on two destructuring inputs. Repair is a separate S02b obligation.
