# Slice 03 producer boundary checkpoint

The checkpoint started from the promoted compiler
`36da0b1496e1ffd2024b519e9530421993cda201` and Book `92919b4`.
The promoted native CLI SHA-256 was
`c4af77a80b57ca645ed0158df99206f1f0df64b85eb300589fc471a75102a46d`.
The workspace and freshly staged Public expanders both hashed to
`204babdb15f86bccf7db52d91a872cc08a4af2994ac64e0c2c48dd48e1fd55ee`.
Native, Public and browser evidence used those pins. The pre-existing
release worktree's generated dist was stale and excluded. The actual
`lykn build`, `lykn dist` and consumer import map supplied the fresh stage.

## Producer observations

The coordinator and independent CDC used actual native check, checked
emission, stripped emission, strict Public and browser compiler calls under
both profiles. The [120-observation replay](producer-boundary-replay.log)
includes successes, expected rejections, runtime failures and one
exploratory reconstruction form whose diagnostics precede its intended check.

| Probe | Ordinary writable producer | Selected frozen outer |
| --- | --- | --- |
| Direct write to the case's own scalar | Native admits the dynamic primitive call. Checked output throws and stripped output displays `changed`. Strict Public and browser reject. | Selecting `Option` protects its scalar. All executable routes print `7`. |
| Opaque callback writes the case's own scalar | Checked executions throw. Native stripped displays `changed`. | Selecting `Option` protects its scalar. All executable routes print `7`. |
| Opaque callback writes the shared child | Checked executions throw. Native stripped displays `changed`. | Selecting `Box` leaves the child writable, with the same observations. |
| Plain host value or shallow copied case | The qualified arm falls through. A typed bind of the copied case rejects. | Same. |
| Authentic case with a typed numeric payload sent to a string sink | The compiler rejects the concrete mismatch. | Same. |

The primitive-sink observations distinguish dynamic use from the following
typed applied-argument defect.

## Inherited Public and browser defect

[The no-write control](witnesses/shared-child-applied-known-positive.lykn)
opens a `Box<Option<number>>` and passes its child to a local
`Option<number>` formal. Every route accepts and runnable outputs print
`7`. [The stale control](witnesses/shared-child-applied-call.lykn) writes a
string into the same child before opening the box. Native rejects in both
modes. Under the frozen Box profile it pinpoints the applied argument.
Strict Public and the browser accept both profiles and the checked program
throws `readNumber: return value expected number, got string`. The
[wrong-string sink](witnesses/shared-child-applied-wrong-sink.lykn) still
gets `found number` from Public and browser. A retained Slice 01 stage
with expander `a4a7c7f` reproduces the stale acceptance and runtime error.

The [local alias variant](witnesses/alias-child-applied-call.lykn)
reproduces on frozen Box in the current packaged Public route. The
[separate-child control](witnesses/independent-child-applied-call.lykn)
still prints `7` after changing another `Option<number>`, with the same
staged route and profile.

In `packages/lang/expander-core.js` at `36da0b14`, `inferConstructor`
seeds the type substitution from the expected annotation. `unifyField`
compares the actual child structurally and retains the annotation fact.
`invalidatePayloadsFor` looks for the actual child's fact by object
identity, so it misses the equally typed but separate annotation fact
nested in the parent. `bindMatchPattern` projects that surviving fact
and `checkDirectAppliedCall` accepts it.

The proposed next experiment is to preserve value origin alongside the
instantiated type and invalidate facts that depend on the written child.
Cover a separately writable child under a frozen parent, a frozen own
scalar, a write through an alias and two children of the same instantiated
type. The separate-child control would catch an invalidation rule that
discards unrelated proof solely because the types match. Keep any change
to this analysis separate from the validation syntax design.

## Captured validation and the paired Book

The [native applied witness](witnesses/preflight-restore-number.lykn)
reads one property, checks JavaScript number and excludes NaN before
constructing a fresh `Option:Some`, then sends the payload to a typed
consumer. Checked and stripped executions both pass numeric, string and
NaN inputs. The explicit predicate is present in both generated programs.
Strict Public rejects the same witness at the construction gate, with
`cannot infer 'Option.T'`. Native accepts a raw `:any` at a typed bind
and rejects raw `:any` at the separately tested applied return. The
[direct restoration attempt](witnesses/restored-argument.lykn) is
rejected even by native at the final typed call. These results leave the
portable applied restoration route and stale-alias-after-restoration
check open.

Private Book commit `c4985f3040ec6d1a58bc9d833552a44ecb42b7ac` adds the
authentic-versus-copied case in §10.8 and the portable concrete
`Reading` reconstruction in Chapter 14. The latter exercises zero,
a string containing zero, NaN and null. The scoped gate passed all 23
fences. Independent replay verified the documented outputs and confirmed
the once-only read, source guards in stripped output and generated typed
local assertion in checked output. Local HTML and EPUB built. EPUB
integrity passed and both formats retained the cross-chapter target.
The link opened the exact target in the in-app browser.

## Baseline and composition

- A real monomorphic exported producer and the Book §16.6 TypeScript
  consumers passed. TypeScript rejected assignment to the frozen field
  with TS2540. The emitted JavaScript returned `true false` for
  writable/frozen assignment, `4 3` for the fields, and `true false`
  for singleton identity within one evaluation and across independent
  evaluations.
- Fresh stage replay matched 287 retained Slice 01 oracles across 380
  observations and all 310 retained Slice 02 oracles. One initial Slice
  01 run failed to find Deno for three native macro observations. It
  passed after adding the real Deno executable to PATH.
- The actual classic browser bundle reproduced both stale rows and
  matched the other eight rows in the in-app replay. A fresh pinned
  `lykn build --browser` matched the replayed artifact byte for byte at
  `a72ad0d6d9ac6cf8d8cabdb8ae0b7aa632a8fa26d33596eca0aa00b74398c502`.
- The baseline passed `make check` with loopback available, including
  495 compiler documentation examples. The first sandboxed run failed
  when the existing plugin integration test could not listen locally.
  The [pinned size gate](browser-size.log) passed at 100,530 gzip bytes
  against 110,592 bytes using Deno 2.7.7 and esbuild 0.27.4.

Compiler behavior remains at the promoted baseline. Corrected compiler
composition and the full Slice 03 close remain pending.

## Reproduce the route matrix

Copy [the Lykn witnesses and runners](witnesses/) to a scratch directory
and set `native_cli` and `deno_exec` to the real paths. Set
`stage_config` to the actual generated dist's `project.json`, and use
an isolated cache for native macro state. Preserve the archived replay
when running these commands.

```sh
mkdir -p target
"$native_cli" compile compile-public.lykn -o target/compile-public.js
"$native_cli" compile replay.lykn -o target/replay.js
"$deno_exec" run --no-config --allow-read=. --allow-write=target \
  --allow-run="$deno_exec,$native_cli" target/replay.js "$native_cli" "$stage_config"
```

This yields `target/observations.json` with actual compiler and runtime
exit codes, standard output and diagnostics. The standalone restoration
and alias controls are additional to that matrix.
