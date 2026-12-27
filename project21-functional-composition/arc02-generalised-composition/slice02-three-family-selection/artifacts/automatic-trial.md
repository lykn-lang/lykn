# Comparing explicit joins with local selection

[GC-02](../slice-plan.md) · [Original named trials](comparison.md) · [Approved relation](../../../../project03-language-evolution/arc21-lexical-composition/slice02-local-owner-selection/artifacts/owner-review.md)

## What the compiler must establish

For each owner, a named function consumes the owner and a unary
continuation. Read the continuation's input and compare the two
applications of the owner. Exactly one type parameter changes to a
fresh variable, in the same position as the continuation's input.
The continuation returns precisely the resulting owner application.
Check that relation on the function's generic signature before any
call can choose concrete arguments. Keep ordinary body checking.

The [middle-slot example](middle.lykn) deliberately declares its
generic function parameters in a different order from the owner.
Here the owner is Verdict L A R. The callback takes A and returns
Verdict L B R. For a test where L and R are both strings, a mistaken
swap would be invisible after instantiation. The test suite includes
a well-typed ordinary function returning Verdict R B L. Adding the
mapping to that same function must make the declaration fail.

## Four routes

The [three-family program](automatic-three.lykn) uses the same two
lexically imported operators in a single module. The explicit named
control keeps its implementation calls. The saved functions are
called repeatedly. The second Writer step appends g after the first
step's f. Absent Option and early Result error skip the continuation.
A separate trace exercises effects on a captured array, including
a deliberately skipped step. The type system alone cannot establish
these library behaviours.

| Group | Sources | Executions expected per route | Refusals expected per route |
| --- | ---: | ---: | ---: |
| main | 26 | 13 | 13 |
| order | 5 | 5 | 0 |
| stability | 6 | 6 | 0 |
| slots | 4 | 3 | 1 |
| Total | 41 | 27 | 14 |

Every source goes through native check, native compilation with and
without assertions, Public and browser compilation. Run each accepted
output as a separate Deno process with no provider mapping. Require
an exact stdout match, empty stderr and successful exit. Check the
emitted program for a surviving provider import. Each rejected case
needs a relevant diagnostic from the native check and from the route
being evaluated. A package resolution failure or the old reader's
rejection of an extra clause cannot satisfy the negative examples.

## Reproduction

The packet omits binaries and build trees. In the source worktree
at the cited revision, run `make fresh-artifacts`. Set `SOURCE` to
the absolute path of that checkout. Extract the packet in a fresh
directory. Use the packet's inputs, or regenerate them from the seed
files using prepare.lykn, stability.lykn and slots.lykn with the
same directories present. Preserve the supplied observations separately
if comparing a replay with them.

```sh
cp "$SOURCE/target/release/lykn" candidate-lykn
cp -R "$SOURCE/target/lykn/build" build
./candidate-lykn compile observe.lykn -o observe.js
./candidate-lykn compile score.lykn -o score.js
for group in main order stability slots
do
  deno run --config project.json --cached-only --allow-read=data \
    --allow-write=data --allow-run=./candidate-lykn,deno observe.js "$group"
done
deno run --no-config --allow-read=data score.js
```

The earlier controls at d0ef1e3d are under `original/`. The five
order sources and observations were copied from the archived baseline.
The other original sources were rerun using the preserved d0ef1e3d
binary and build tree. Intermediate Public-only snapshots record
development feedback. They cannot substitute for the complete replay.

## Import-map control

The separate boundary folder contains an actual Lykn subtraction
function exported as `>>>`, and a project map pointing `@lykn/fp` at it.
A normal relative import returns 7 for operands 8 and 1. A shift before
the lexical import returns 4. After the lexical import the same operands
are a static error. A composed pair still yields 10, a nearer subtraction
yields 7 and the saved pair then yields 12. This exercises both sides
of the binding boundary in real Deno modules.

From the extracted packet root after building as above, replay these
additional 20 observations with the boundary folder's own project map.

```sh
cd boundary
cp ../candidate-lykn ../deno.lock ../observe.js .
cp -R ../build .
./candidate-lykn compile substitute.lykn -o substitute.js
./candidate-lykn compile check.lykn -o check.js
deno run --config project.json --cached-only --allow-read=data \
  --allow-write=data --allow-run=./candidate-lykn,deno observe.js lexical
deno run --no-config --allow-read=data check.js
```
