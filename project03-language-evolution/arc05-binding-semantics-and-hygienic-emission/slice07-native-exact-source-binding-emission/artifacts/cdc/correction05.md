# S07 correction05 independent replay

**HOLD.** Independent Sol 6.2 High CDC. Candidate
`c6baa9899a3ab42670223de0854a1155b2b64dbf`, tree
`43f9e4a1120e7f7c019a87ab3252a10be9bad132`, parent
`7ea1951d4c14fc4d22e4bc09db9823ff25f41b2c`. The definitive case compiles
and executes successfully but captures the wrong exact source binding.
CC's green full gate and 50162/81920 gzip measurement remain valid for
their exercised population. Independent aggregate and M6 did not start
on this held pin.

## Environment and commands

Exclusive source/build transfer from root followed completion of the CC
gate. Original binary `target/release/lykn` was copied to `lykn-c6` in
`/private/tmp/lykn-s07-cdc-c6.jqu952`, the working directory of all
direct commands. SHA-256
`d330f8ab16bdb4d5b2bd1a5b8c5a569f0ad6debd28d0cdc6f146fc1bc476f46d`.
No build or worktree editing was done. Tool version receipts are in
`logs/*-version.txt`. The direct replay exported:

```sh
export TMPDIR="$PWD/tmp" XDG_CONFIG_HOME="$PWD/xdg/config" XDG_CACHE_HOME="$PWD/xdg/cache" XDG_DATA_HOME="$PWD/xdg/data" XDG_STATE_HOME="$PWD/xdg/state" NPM_CONFIG_CACHE="$PWD/npm-cache" DENO_DIR=/Users/oubiwann/Library/Caches/deno
./lykn-c6 compile "$source_dir/$fixture.lykn" -o "$source_dir/$fixture.mjs" > "logs/$fixture.replay.compile.stdout" 2> "logs/$fixture.replay.compile.stderr"
deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt "$source_dir/$fixture.mjs" > "logs/$fixture.replay.run.stdout" 2> "logs/$fixture.replay.run.stderr"
```

Separate status files record immediate exit codes. In the standalone
`template-collision-with-native-tag` run stdout, stderr and status filenames
omit `.replay`. Output bytes in the table use escaped newlines.

## Independent discriminator

`corrected/catch-array-spread.lykn` is a canonical Source CLI input:

```clojure
(set-symbol! globalThis "someName" 100)
(try
  (throw (array (object (:someName 8))))
  (catch (array (spread (array (object (:someName some-name)))))
    (console:log someName some-name)))
```

Both compile and Deno exit 0. Stdout is exactly `8 8\n` with empty Deno
stderr. Required stdout is `100 8\n`. The emitted JS is legal and has
`catch ([...[{ "someName": someName }]])`, followed by
`console.log(someName, someName)`. The first occurrence is a free source
read and the second is bound to the exact catch declaration. The paired
`rest` control produces `100 8\n`, preserves the key, and emits distinct
physical names. The other two catch controls demonstrate both direct
legacy nesting and the ordinary default LHS transition.

At this pin, `crates/lykn-lang/src/emitter/runtime_names.rs:2034–2036,2101–2102`
groups expression `spread` with pattern `rest`. The former propagates
legacy expression grammar and the latter pivots to ordinary pattern
grammar. Compare `crates/lykn-lang/src/codegen/emit.rs:1390–1417,1470–1492`
(the correction05 writer census increased earlier source line numbers by
99). Ordinary definitions silently skip the legacy `(:someName some-name)`
pair at `runtime_names.rs:1965–1968`. The legacy array spread site retains
its expression-pattern roles during canonical lowering, and the emitted
JS demonstrates version-current Source admission. Historical a170 binary
was not rebuilt or used. This is a failure of NI-02/NI-05 exact role and
binding preservation on current admitted Source.

## Replay results

| Fixture | Source directory | Compile | Run | Exact stdout or compiler stderr |
| --- | --- | ---: | ---: | --- |
| catch-array-spread | corrected | 0 | 0 | `8 8\n` |
| catch-array-rest-control | corrected | 0 | 0 | `100 8\n` |
| catch-nested-legacy | corrected | 0 | 0 | `100 8\n` |
| catch-nested-ordinary | corrected | 0 | 0 | `100 8\n` |
| template-collision-with-native-tag | corrected | 0 | 0 | `foreign hello Lykn\nforeign Hello, Lykn!\nforeign Lykn tag\n` |
| tag-inert | corrected | 0 | 0 | `8\n` |
| pattern-inert | fixtures | 0 | 0 | `2\n` |
| quoted-open | fixtures | 0 | 0 | `7 0\n` |
| quoted-close | fixtures | 0 | 0 | `7 0\n` |
| catch-keyword | fixtures | 0 | 0 | `8\n` |
| catch-string | fixtures | 0 | 0 | `8\n` |
| catch-default | fixtures | 0 | 0 | `8\n` |
| catch-object-discard | fixtures | 0 | 0 | `9\n` |
| catch-array-default | fixtures | 0 | 0 | `8\n` |
| template | fixtures | 0 | 0 | `hello Lykn\n` |
| template-collision | corrected | 1 | not reached | `5:22: error: expected type keyword or destructuring pattern at position 0\n` |

The evidence directory preserves the initially authored catch fixtures
and outputs separately. Initial `=` is Source equality, so it generated
a comparison and left the global unset. With that attempt, the spread
still printed `8 8\n`; the three controls correctly emitted distinct
physical names but exited 1 with a missing free global. The corrected
files use the same `set-symbol!` constructor as the earlier known bracket
oracle. Similarly, the rejected template-collision harness used an
untyped Surface lambda header. Its replacement with the built-in
`String:raw` tag retains the required forced exact-spelling collision
and makes the three intended template paths execute. Neither test
harness mistake is a candidate fault.

Distinct transport, public policy, and excluded raw writer cases retain
their pinned source and CC test proofs from correction05, without an
independent replay in this held pass. Every earlier hold and green CC
receipt remains separate. No NI is marked accepted. All shell commands
terminated and exclusive ownership returns to root.

Root preserved the new [inputs](correction05-fixtures/) and
[paired emitted modules](correction05-output/). The earlier eight corrected
controls retain their exact inputs in [correction04-fixtures](correction04-fixtures/).
The original isolated directory retains all stream and status files.

## Root comparison with the accepted pre-activation compiler

Root compiled both archived Source fixtures with the same copied
`a170be58` release compiler used for S07's opening baseline, in
`/private/tmp/lykn-s07-preactivation-catch.2a5SP1gj`. Both compile
and offline Deno runs returned zero and printed `8 8`. The old spread
module matches the held c6 module byte-for-byte. The paired rest
module differs just in the catch local and its resolved console
argument on c6, which now prints `100 8`. This confirms the spread
case was already admitted and the unrepaired capture persists.

## Root pre-correction double-check

On 2026-11-20 root traced the catch operand through lowering, planning
and JS emission. The catch binder uses expression emission. In that
context array `spread` emits its child as an expression, while
`rest` emits its child as an ordinary pattern. Canonical catch lowering
already makes that distinction. The planner combines the two heads in
definition collection and in the executable-default traversal. Its
ordinary-pattern path marker also controls how it rewrites a shorthand
key, so the same misclassification affects three observable behaviors.

Root compiled and ran four additional Source inputs with the same
`lykn-c6` binary and offline Deno command above. The binary checksum
matched the independent receipt. All four compiles exited zero.

| Inputs | Actual result on `c6baa989` | Required result |
| --- | --- | --- |
| [Spread default](correction05-fixtures/root-spread-default.lykn) | Exit 0, `100 100\n`. The default reads the foreign name after the enclosing local is renamed. | `100 41\n` |
| [Rest default](correction05-fixtures/root-rest-default.lykn) | Exit 0, `100 41\n`. | `100 41\n` |
| [Spread shorthand](correction05-fixtures/root-spread-shorthand.lykn) | Exit 1, empty stdout and a `ReferenceError`. The emitted catch has `{ alias: someName }` and the body reads an undeclared suffixed local. | `100 8\n` |
| [Rest shorthand](correction05-fixtures/root-rest-shorthand.lykn) | Exit 0, `100 8\n`. | `100 8\n` |

The exact source inputs are archived here. Emitted files from this check
are in `/private/tmp/lykn-s07-catch-review.jdvLOfp7`. A bounded correction
should keep the child of `spread` in legacy catch mode for both traversal
passes and its shorthand output. The `rest` child continues to switch
to ordinary pattern mode. The original explicit-pair case and these
default and shorthand cases distinguish all three effects of the same
mode boundary. No compiler source was edited during this check.
