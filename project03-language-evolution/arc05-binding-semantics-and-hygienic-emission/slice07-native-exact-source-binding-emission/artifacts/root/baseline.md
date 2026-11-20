# Compiler baseline at a170be58

`cargo build --release -p lykn-cli` from clean task source exited 0. Each
input below was compiled separately using `target/release/lykn compile
INPUT.lykn -o OUTPUT.mjs`. Each compile exited 0. The generated file ran
directly with `deno run --no-config --no-remote --cached-only --no-npm
--deny-net --no-prompt OUTPUT.mjs`. Each run exited 0. The names of the four
inputs were shadow, hoist, foreign and escaped-shadow.

```lykn
(bind some-name 1)
(func read-name :args (:number someName) :body some-name)
(console:log (read-name 2))
```

Observed `2`. The unused `someName` warning reflects the actual Source lookup.

```lykn
(func entry :args () :body (helper))
(func helper :args () :body 41)
(console:log (entry))
```

Observed `41`. The existing compiler reports an unused `helper` warning.

```lykn
(set-symbol! globalThis "someName" 41)
(bind some-name 1)
(console:log someName some-name)
```

Observed `1 1`. Both distinct occurrences currently emit `someName`.

```lykn
(bind alpha 1)
(func read-alpha :args (:number \u0061lpha) :body alpha)
(console:log (read-alpha 2))
```

Observed `2`. The compiler reports that the escaped parameter spelling is
unused. The JavaScript writer preserves the escape spelling and the runtime
decodes it to the same physical name as the outer `alpha`.

## Activation cases

The same accepted optimized compiler was copied to the isolated temporary
fixture directory and invoked there. This source compiled and executed with
the same direct Deno profile, yielding `[1,7,7]`.

```lykn
(bind some-name 0)
(bind box (array 41 7))
(func read-box :args (:number someName) :body
  (array some-name box[someName|0] (get box someName)))
(console:log (JSON:stringify (read-box 1)))
```

The emitted `box[someName|0]` uses the physical parameter name. Under
exact binding lookup the result must be `[0,7,7]` if the opaque index's
physical binding can be preserved. Renaming the parameter while copying the
opaque text could instead select 41. The compatible allocation keeps the
parameter's physical name and renames the conflicting outer local.

This separate Source input passed `lykn check` with exit 0 at a170.
The current pre-strip policy treats both root spellings as the same local
after normalization. Under exact resolution the write is to the free
protected root and must be rejected. Only the compiler check was run.

```lykn
(func local :args (:any Reflect!) :returns :any :body
  (set! Reflect:apply 9)
  Reflect!:apply)
```

Three additional inputs compiled and executed with the copied a170 CLI and
the same Deno flags after the activation assignment was issued. All returned
0. Each defined a parameter `some-name` passed 0 and set the string-keyed
global `someName` to 1. The table distinguishes historical output from the
required candidate behavior.

| Box | Callable body | Actual a170 stdout | Required candidate |
| --- | --- | --- | --- |
| `(array 41 7)` | `(array someName box[someName\|0])` | `[0,41]` | Opaque-read diagnostic at the bracket expression |
| `(array 41 7)` | `(array someName (get box some-name))` | `[0,41]` | `[1,41]` |
| `(obj :someName 33)` | `(array someName some-name box["someName"])` | `[0,0,33]` | `[1,0,33]` |

The opaque case would require renaming the parameter to free the global
reference while the physical bracket read still observes that parameter.
The explicit get keeps the parameter's exact reference. The quoted key
exercises the same spelling as property data.

## Physical compound-atom control for correction 03

Root used the same copied a170 compiler in an isolated temporary
directory and compiled this Source file.

```lykn
(bind box (array 41 7))
(bind firstPLUSSomeName 0)
(bind someName 1)
(console:log box[first+someName] box[0|someName])
```

The output contained `console.log(box[firstPLUSSomeName], box[0|someName]);`.
Deno exited zero and printed `41 7`. Both compile and runtime ran
without changing either worktree or build artifact. This demonstrates
why opaque occupancy must use the actual emitted operand. Only the
second of these two operands reads a physical `someName` binding.
