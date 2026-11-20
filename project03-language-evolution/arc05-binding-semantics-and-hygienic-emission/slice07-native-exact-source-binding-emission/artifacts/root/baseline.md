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
