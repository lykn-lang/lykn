# `@lykn/consl`

`@lykn/consl` is the opt-in Lykn package for the host's native console. Import
the package once per module, then call its members with Lykn's colon syntax:

```lykn
(import "@lykn/consl" consl)

(consl:log "ready")
(consl:warn "retrying" 2)
```

The package exposes the 19 standard console methods: `assert`, `clear`,
`debug`, `error`, `info`, `log`, `table`, `trace`, `warn`, `dir`, `dirxml`,
`count`, `count-reset`, `group`, `group-collapsed`, `group-end`, `time`,
`time-log`, and `time-end`. It also forwards the host console's other
properties, where the current host provides them. These calls reach the
existing native console and retain its receiver, argument values, formatting,
inspection, and error behavior. The package does not replace or configure the
host console.

## Synchronous line helpers

`log-lines` consumes a synchronous iterable and calls native `log` once for
each yielded value, in order. It returns `undefined`; an empty iterable makes
no calls. Each value is passed as one native argument without stringifying it.

```lykn
(consl:log-lines #a("first" "second"))
```

`log-lines-with` takes a unary formatter first and a synchronous iterable
second. It formats each value once, logs that result as one native argument,
then advances to the next value:

```lykn
(func format-value
  (:args (:string value)
   :returns :string
   :body (+ "\"" value "\""))
  (:args (:number value)
   :returns :string
   :body (+ "" value))
  (:args (:boolean value)
   :returns :string
   :body (if value "true" "false")))

(consl:log-lines-with format-value #a("hello" 42 true))
```

Both helpers run synchronously and return `undefined`. Empty input emits
nothing. Iteration, formatter, and native logging errors propagate; completed
calls remain completed and normal synchronous iterator cleanup applies. Use
`consl:log` directly when a native call has several arguments, when values are
effectful and eager array construction would change their order, or when the
calls belong to separate branches or callbacks.

## Local package resolution

This package is a source package and is not published. In this repository,
`project.json` maps `@lykn/consl` to
`./target/lykn/build/consl/mod.js`; run `lykn build` before running a module
that imports it.

For a separate local consumer, run `lykn dist`, copy the generated
`target/lykn/dist/consl/` package into the consumer's ignored `target/` tree,
and add a relative import mapping to the consumer's `project.json`. For
example, after copying it to `target/consumer/package/`:

```json
{
  "imports": {
    "@lykn/consl": "./target/consumer/package/mod.js"
  }
}
```

Then run the Lykn module through `lykn run --cached-only --no-prompt`. The
staged package exports `./mod.js`. The generated `mod.d.ts` is only a shim
that re-exports the JavaScript module; this package does not currently provide
a useful standalone declaration shape.
