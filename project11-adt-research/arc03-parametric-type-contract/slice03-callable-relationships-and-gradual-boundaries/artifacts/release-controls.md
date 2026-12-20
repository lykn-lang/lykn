# What the proposed callable syntax meets on release

2026-12-20. Clean compiler `c2fdff160fb5e300373de03630dc3b5181bb5b9a`,
integrated executable SHA-256
`7464d75baa588913dc1ee91949fbf0566750aa2f45ee7e61b974b782e72585ab`,
Deno 2.9.6, real built Public module through the release project.json.
See [17 originals](probes), [driver](probe.lykn), [raw observations](observations.json)
and the [separate 13-input replay](independent/replay.md).
Each input went through native check, native checked and stripped compile,
and strict Public compilation. Each successful emission ran in a new Deno
process. Readers accepted all forms. Reader success alone says little.

| Input(s) | Observed result |
| --- | --- |
| plain-name, list-name | Changing just `f` to `(f A)` changes three native successes to panic exit 101. Public rejects the list as a function name. |
| head | The full proposed identity definition hits the same panic. Public reports the same name diagnostic. |
| callback-slot, callback-bind | All four routes reject. The former looks like an unsupported parameter subform. The latter requires a keyword in a three-argument bind. |
| callable-return | All compiles succeed. Native prints 42 with or without guards. Public throws a runtime TypeError expecting undefined. See D-2612-RLST. |
| valid, wrong | All three executions print 7 for the first. The wrong callback fails only at execution in both checked paths. Stripped prints 6. |
| uncalled, called | The bad definition passes. Calling it triggers a return TypeError in checked output. Stripped prints 42. |
| mutation, keyword | Every run prints `changed` through an alias and `shelf` from ordinary `:where` data respectively. |
| book-1 through book-5 | All three outputs agree for each [Book control](book-receipt.md). |

## D-2612-FHED

```lisp
(func f :args () :returns :number :body 1)
(func (f A) :args () :returns :number :body 1)
```

Run these as **separate files**. No call, abstract reference, callback,
import or generic return is required. Native `BindingOccurrence::project`
at `crates/lykn-lang/src/binding.rs:207` expects an atom. This is the
observed crash site. Establish which earlier pass admits the list before
choosing a fix. The source is unsupported today. Demand a located rejection
before activation, deliberate parsing of accepted heads after activation
and no panic for malformed heads on any route. Preserve ordinary functions,
list returns, valid keyword data and pre-existing macro uses.

## Repeat in clean scratch

Copy the driver and probes, create `target` and set LYKN and PROJECT to
the absolute integrated binary and project.json. Supply the real release
toolchain on PATH and use its populated cache.

```sh
"$LYKN" compile probe.lykn -o target/probe.js
deno run --cached-only --config "$PROJECT" --allow-read=probes --allow-write=target \
  --allow-run="$LYKN,$(command -v deno)" target/probe.js "$LYKN"
```

Compare route statuses, stdout and diagnostic categories in
`target/observations.json`. Paths and panic thread IDs vary. The compiler
warned about unused loop references to native and run-js. The recorded
process results exercise both.
