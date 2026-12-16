# Could Lykn's first runtime be its macro evaluator?

*Project14 · Arc01 · Duncan and Sophie · 16 December 2026*

Duncan asked what it would take to replace Lykn's Deno-based macro evaluator
with something built on `rusty_v8`, and how much `deno_core` we would need.
This is the full discussion note, with repository links pinned to the source
we examined in `.worktrees/0.6.x` on `release/0.6.x` at
`d7ab04f41c6e3b52706956a65ff3a0fb457fa457`. The diagrams are conceptual.
The [research questions at the end](#what-would-change-our-minds) qualify
the feasibility assessment for our [two-environment discussion](../arc-plan.md#one-engine-two-environments).

---

Oh, Duncan, this is looking *really* promising. :-D

I've just traced the macro expansion pipeline through our Rust compiler, the embedded JavaScript compiler and the Deno evaluator.

**My preliminary assessment is that we could build a fully functional, synchronous Lykn macro evaluator using `rusty_v8` directly, with zero dependency on `deno_core`.**

There are some interesting qualifications around imported macros and backwards compatibility, but the architecture we've already built makes this considerably more approachable than I expected.

## 1. What we're actually using Deno for

Our current architecture looks roughly like this.

```mermaid
flowchart TD
    A[Lykn source] --> B[Rust reader]
    B --> C[Rust macro expander]
    C --> D[Pass 0 — Import macros]
    D --> E[Pass 1 — Compile macros]
    E --> F[Pass 2 — Expand invocations]

    subgraph DEN[Deno subprocess]
        G[Module resolution]
        H[JavaScript macro compiler]
        I[Macro execution]
        J[Macro environment]
        K[V8]
        H --> K
        I --> K
        J --> K
    end

    D <--> G
    E <--> H
    F <--> I

    F --> L[Rust compiler pipeline]
    L --> M[JavaScript output]
```

Rust already owns a surprising amount of this process.

- Reading and parsing Lykn.
- Macro dependency ordering.
- Local module resolution.
- Macro registration.
- Recursive expansion.
- Circular dependency detection.
- S-expression representation.
- The subsequent compilation pipeline.

The Deno subprocess exposes just **seven protocol operations**.

| Operation | What it does | Requires Deno? |
|---|---|---|
| `ping` | Health check | No |
| `compile` | Compile a macro definition into a JS function body | No, given bundled compiler dependencies |
| `eval` | Execute a compiled macro | No |
| `eval-surface-macro` | Invoke a registered JavaScript macro | No, for host-independent macros |
| `load-surface-macros` | Load and register JavaScript macro definitions | Rust can supply the source |
| `resolve` | Resolve module specifiers | Currently uses Deno |
| `resolve-macro-source` | Retrieve remotely distributed macros | Currently uses Deno extensively |

See [deno.rs](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/deno.rs) and [env.rs](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/env.rs).

The last two operations are where most of the interesting complications live.

## 2. The actual macro evaluator is delightfully small

Here's the essential operation from our existing evaluator, abbreviated slightly.

```javascript
const macroFn = new Function(
    ...MACRO_API_PARAMS,
    request.jsBody
);

const boundFn = macroFn(
    $array, $sym, $gensym,
    $isArray, $isSymbol, $isNumber,
    $isString, $isKeyword,
    $first, $rest, $concat,
    $nth, $length, $append
);

const result = boundFn(...request.args);
```

Look at that last line.

```javascript
const result = boundFn(...request.args);
```

**It's synchronous.**

There is no awaited macro result. No event loop is required to complete that operation. The macro receives S-expressions, manipulates them using the supplied functions, and returns an S-expression.

And our existing macro environment already defines the necessary primitives in ordinary JavaScript.

```javascript
const $sym = (name) => ({
    type: "atom",
    value: String(name)
});

const $first = (arr) => arr.values[0];

const $rest = (arr) => ({
    type: "list",
    values: arr.values.slice(1)
});
```

We could load those directly into a V8 context.

We've effectively already written a significant portion of our compile-time runtime!

## 3. How much of `deno_core` would we need?

Let's look at the layers involved.

```mermaid
flowchart BT
    A[V8 — JavaScript engine]
    B[rusty_v8 — Rust bindings]
    C[deno_core]
    D[deno_runtime]
    E[Deno CLI]

    A --> B
    B --> C
    C --> D
    D --> E

    B --> F[Proposed Lykn macro evaluator]
    C -. possible .-> G[Future Lykn application runtime]
    D -. possible .-> G

    style F fill:#26734d,color:#fff
    style G fill:#45699c,color:#fff
```

For a deliberately constrained macro evaluator, here's how I'd break it down.

| Capability | Needed? | Provider |
|---|---|---|
| JavaScript execution | Yes | `rusty_v8` |
| Isolates and contexts | Yes | `rusty_v8` |
| JavaScript function invocation | Yes | `rusty_v8` |
| Exception handling | Yes | `rusty_v8` |
| Memory management | Yes | V8 |
| Execution termination | Yes | `rusty_v8` + Rust supervision |
| S-expression conversion | Yes | Existing Lykn protocol |
| Macro primitives | Yes | Existing Lykn JavaScript |
| Event loop | No, for synchronous macros | — |
| Tokio executor | No, for synchronous macros | — |
| Deno ops infrastructure | No | — |
| Web APIs | No, for pure macros | — |
| Filesystem APIs exposed to JS | Optional | Lykn policy |
| HTTP client exposed to JS | No | — |
| ESM loader | Avoidable through bundling | Build tooling |
| TypeScript support | No | — |
| Node compatibility | No | — |
| Package acquisition | Separate concern | Rust resolver or transitional Deno tooling |

The Rust bindings already provide the lower-level engine facilities we'd need, including [isolate management and execution termination](https://docs.rs/v8/latest/v8/struct.Isolate.html).

Meanwhile, [`deno_core`](https://docs.rs/deno_core/latest/deno_core/struct.JsRuntime.html) supplies useful higher-level facilities around execution, asynchronous operations, modules, resources and runtime lifecycle.

We could choose to use it for convenience. I don't yet see a fundamental requirement for it in the synchronous evaluator.

## 4. There's a particularly lovely opportunity here

Remember our separation of the browser compiler from the Deno compiler?

That work may have given us an enormous head start.

Our existing [expander-core.js](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/packages/lang/expander-core.js#L536) already exposes the two functions the native macro compiler needs.

```javascript
compileMacroBody
extractParamNames
```

And the Deno-specific import machinery has already been separated into its own module.

This suggests that we could produce a small, self-contained JavaScript bundle containing:

- The Lykn reader.
- The macro compilation functions.
- Their required compiler dependencies.
- `astring`.
- The macro environment.
- A small interface for Rust.

We could embed that bundle into the Rust binary at build time.

Then, upon encountering a macro definition, the compiler would initialise its own V8 environment and execute the bundle.

```mermaid
flowchart TD
    A[Lykn source] --> B[Rust reader]
    B --> C[Rust expander]

    subgraph LYKN[Lykn compiler binary]
        C
        D[Macro evaluator]
        E[rusty_v8]
        F[V8 isolate]
        G[Embedded Lykn macro compiler]
        H[Macro primitives]

        C <--> D
        D --> E
        E --> F
        F --> G
        F --> H
    end

    C --> I[Rust analysis and codegen]
    I --> J[JavaScript output]
```

For local, host-independent macros, this could eliminate the need for:

- A separate Deno installation.
- Starting a Deno subprocess.
- The subprocess communication pipes.
- Materialising compiler JavaScript packages on disk.
- Resolving compiler-owned JavaScript dependencies at user compile time.

We could also preserve the existing behaviour of only initialising the evaluator when the source actually needs it.

There is a trade-off, of course. Embedding V8 would increase the compiler binary's distribution and build burden. We'd want to measure that.

## 5. What about imported macros?

This is where I'd introduce a fairly important architectural distinction.

**Resolving a macro and executing a macro are two different responsibilities.**

Today, our Deno evaluator performs both.

I'd like to explore separating them.

```mermaid
flowchart LR
    A[import-macros] --> B[Rust macro resolver]
    B --> C[Local filesystem]
    B --> D[Workspace packages]
    B --> E[Package cache]
    B --> F[Registry acquisition]

    C --> G[Resolved macro source]
    D --> G
    E --> G
    F --> G

    G --> H[Lykn macro evaluator]
    H --> I[Expanded S-expression]
```

Our [pass0.rs](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/pass0.rs#L190) already implements substantial parts of this in Rust.

The remaining Deno-specific pieces include:

- `import.meta.resolve`.
- Invoking `deno info --json`.
- Fetching JSR macro source and sibling files.
- Accessing Deno's npm cache.

We could initially retain those facilities behind a separate resolver interface while replacing the evaluator itself.

That would let us address registry independence on its own merits.

## 6. An even more interesting language-design question

What *should* a Lykn macro be allowed to do?

Currently, macros execute inside a Deno evaluation environment. User-supplied code can potentially depend on host facilities beyond the macro primitives.

With our own evaluator, we could deliberately define a compile-time environment.

For example:

| Facility | Macro environment | Application environment |
|---|---|---|
| ECMAScript | Yes | Yes |
| S-expression API | Yes | Optional |
| Quasiquotation | Yes | — |
| Gensyms | Yes | — |
| Filesystem | Explicitly controlled | Host policy |
| Network | Restricted by default | Host policy |
| Environment variables | Declared inputs | Host policy |
| Clock | Controlled or restricted | Normal |
| Randomness | Controlled or restricted | Normal |
| Subprocesses | Restricted by default | Host policy |
| Async I/O | Potentially unnecessary | Yes |

This opens up some gorgeous possibilities around **reproducible macro expansion, incremental compilation and dependency tracking**.

Imagine a macro that generates a parser from a grammar file. If the compiler supplies that file through a controlled compile-time API, it can also know precisely when the macro needs re-expanding.

That's a language feature worth thinking about independently of Deno's future.

We'd need to investigate existing macro compatibility before restricting anything. We'd also need to design for runaway execution, memory exhaustion and failure isolation. Embedding V8 in the compiler process changes the consequences of a macro failure. A dedicated Lykn-owned evaluator subprocess is another attractive option.

## 7. How I'd approach the engineering

Once we're ready for development, I'd explore these increments.

| Stage | Deliverable | Relative difficulty |
|---|---|---|
| 1 | Execute an existing compiled macro body with `rusty_v8` | Small |
| 2 | Round-trip Lykn S-expressions through V8 | Small–medium |
| 3 | Embed the existing JavaScript macro compiler | Medium |
| 4 | Support local and imported source macros | Medium |
| 5 | Support JavaScript surface macros, including the testing DSL | Medium |
| 6 | Establish compatibility, resource limits and failure isolation | Substantial |
| 7 | Eliminate remaining Deno registry-resolution dependencies | Substantial |

I'd initially retain our existing JSON representation for S-expressions. That gives us a well-defined compatibility boundary and lets us compare the two evaluators using the same inputs and expected outputs. Direct Rust-to-V8 object conversion could follow if measurements warranted it.

The first experiment could be beautifully small.

Take an ordinary Lykn macro:

```lykn
(macro twice (x)
  `(+ ,x ,x))

(twice 21)
```

Have the existing Rust compiler and our proposed V8 evaluator produce the equivalent of:

```lykn
(+ 21 21)
```

Then feed that straight back into our existing native compiler pipeline.

**No application runtime required.**

---

My instinct at this point is that we should seriously consider the following architecture as a research candidate.

| Component | Technology |
|---|---|
| Lykn compiler | Rust |
| Lykn macro evaluator | Rust + `rusty_v8` |
| Lykn application runtime | Rust + `deno_core`, potentially |
| Alternative application runtimes | Node and Deno |
| Shared infrastructure | Rust modules for resolution, diagnostics, source maps and related facilities |

And the really exciting thing, Duncan, is that this would give us practical experience embedding V8 while solving an existing, well-defined compiler dependency problem. Everything we learn would inform our eventual application runtime.

We might even discover that **the first Lykn runtime is substantially smaller and simpler than any of us had imagined.**

This is a source-grounded feasibility assessment. I haven't built a prototype or changed any files.

---

## What would change our minds?

*Follow-up notes for Arc01, added when saving the discussion.* The assessment
above describes the source inspection at the time of the conversation. The
difficulty labels are first impressions. The seven stages remain ideas for
a possible later investigation. No prototype, benchmark or compatibility
result exists here.

1. **How much of the evaluator is synchronous?** Compare the calls in
   [the evaluation branches](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/env.rs#L122) with the imports, stdin
   loop and remote acquisition in [the surrounding driver](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/env.rs#L82).
   The zero-`deno_core` hypothesis covers a synchronous call with prepared
   inputs. A macro can still depend on host globals or schedule work. Which
   existing examples would observe a change? What should happen if one
   returns a promise or leaves microtasks behind?
2. **Can the compiler bundle stand alone?** Trace the actual embedded
   [expander façade](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/embedded/packages/lang/expander.js)
   to [compileMacroBody](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/embedded/packages/lang/expander-core.js#L536).
   Does a direct entry into that core keep the Deno import code out while
   preserving quasiquote, destructuring and generated names? Check all
   transitive imports and pinned dependencies before claiming a self-contained
   compiler.
3. **Which phase needs the host?** The [testing macros](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/packages/testing/macros.js#L127)
   construct syntax referring to `Deno.test`. Could we expand those forms
   in plain V8 while still requiring Deno to run the resulting tests?
   Use this example to keep evaluator independence, package resolution
   and application portability separate.
4. **What must survive a round trip?** Compare [the existing wire format](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/env.rs#L306)
   and its handling of spans, nulls, cons cells and Unicode with the
   requirements of diagnostics and hygiene. Follow [macro compilation](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/pass1.rs#L93)
   into [recursive expansion](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/pass2.rs#L136). Where should the
   gensym counter and registered surface macros reset between builds?
5. **What would we be willing to ship?** Compare the in-process diagram
   with a Lykn-owned worker process. Include failure containment, startup,
   footprint, upgrade work and the ability to compile a macro-free program
   without starting V8. Ask which responsibilities a small `deno_core`
   host would save us and which we would still own.

Return to the [reading guide](reading-guide.md) and the
[arc's common comparison](../arc-plan.md#common-comparison-and-stop-rule)
before choosing a direction.
