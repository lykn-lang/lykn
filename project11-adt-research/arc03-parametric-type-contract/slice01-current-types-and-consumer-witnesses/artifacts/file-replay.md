# Real file replay for the Result design

The application is Project07's [unchanged final AT-01 source](../../../../project07-core-library-research/arc02-lykn-authoring-evidence/slice02-json-files-and-modules/artifacts/at01/final/increment-json.lykn),
SHA-256 `af504459e9265bf1466833c174b3f64937cb690698d3867ad7da002943a58e17`.
The CDC and arbiter each ran the three controls on all three outputs with
Deno 2.9.6 and Lykn `746202ca`. These nine operations per replay are a
focused baseline. Project07's 66 cases belong to their original pin.

| Real operation | Expected and observed on checked, stripped and strict Public output |
| --- | --- |
| File with n = 4 and a nested key | Return the destination path, write n = 5, preserve the nested key and original source bytes |
| Input containing `{broken` | Cause is SyntaxError, destination still contains the sentinel, malformed source unchanged |
| Absent source | Cause is NotFound, destination still contains the sentinel |

Use a **new scratch directory** for each replay. The driver writes fixture
files under the directory argument. Copy [the driver](replay-at01.lykn),
[the Public compiler invocation](compile-source.lykn) and the original
`increment-json.lykn` there. Set `config` to the absolute `project.json`
in a built checkout of the pinned release and select that release CLI on
PATH. Its real package imports must resolve. Run from the scratch directory.

```sh
lykn compile replay-at01.lykn -o replay-at01.js
lykn compile compile-source.lykn -o compile-source.js
lykn compile increment-json.lykn -o checked.js
lykn compile increment-json.lykn --strip-assertions -o stripped.js
deno run --config "$config" --cached-only --allow-read=. --allow-write=. \
  compile-source.js increment-json.lykn public-source.js
deno run --config "$config" --cached-only --allow-read=. --allow-write=. \
  replay-at01.js ./checked.js out-checked
deno run --config "$config" --cached-only --allow-read=. --allow-write=. \
  replay-at01.js ./stripped.js out-stripped
deno run --config "$config" --cached-only --allow-read=. --allow-write=. \
  replay-at01.js ./public-source.js out-public
```

Compiling the replay driver warned of an unused `result` binding. The
emitted code reads it in the comparison with the destination path. The
warning is a further example for [D-2609-UNUS](../../../../backlog/discoveries.md#d-2609-unus--compiler-warns-that-referenced-research-bindings-are-unused).
Keep the comparison. A shared cause has not been established.

For [Arc06's typed comparison](../../../arc06-option-result-and-propagation/arc-plan.md#reference-application),
retain these file invariants and the actual cause. Add separate witnesses
for the typed pipeline and for unexpected failures that must escape.
A decoder accepting the right shape cannot establish file behavior.
