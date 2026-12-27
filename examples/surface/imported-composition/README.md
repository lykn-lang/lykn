# Composing with an imported owner

`option.lykn` exports the Option type and its checked `and-then`
implementation. `consumer.lykn` imports both, renaming the callable to
`attach`. The lexical operator import selects the implementation associated
with that owner. The explicit `attach` call demonstrates the ordinary
imported function.

Copy the source files and `modules.json` to an empty directory. From that
directory, create a `project.json` containing `{}` so `lykn run` can find
its project configuration. Then run

```sh
lykn compile option.lykn --producer-modules modules.json -o option.js
lykn check consumer.lykn --resolved-modules modules.json
lykn compile consumer.lykn --resolved-modules modules.json -o consumer.js
lykn run consumer.js
```

The consumer prints `imported composition passed`. The manifest lets the
compiler rebuild and verify the source relationship. The ordinary import
still loads `option.js` at runtime. The `@lykn/fp` lexical import is
compiler-provided and produces no runtime import.
