# Rust mechanisms for CLI plugins

Date: 2026-12-08. Author: Sofie / Codex. Status: source/documentation assessment,
doer-attested; no prototype, benchmark or mechanism selection is implied.

## Question and scope

After endorsing the outlined core principles and developer experience, Duncan
asked which mechanisms Rust provides for supporting Cargo-like or Rebar3-like
plugins. This note answers that design question through inspected Lykn source
and primary Rust/crate documentation. It stops at available mechanisms and a
recommended composition. No dependencies are added and no arcs, slices or
implementation assignments are opened.

Source remains `release/0.6.x`, worktree `.worktrees/0.6.x`, at
`82f1b65b92529979afd6c624183912ca31453927`, rechecked clean for this follow-up.
The planning baseline before this note is `61eea727ece781d058227af880c27c3ebc9dcbb2`.
The [initial assessment](initial-assessment.md) records earlier CLI witnesses.
Public `latest` documentation was consulted on 2026-12-08 for mechanism
availability; it is not an installed dependency or compatibility witness.

## Separate discovery, parsing and execution

Rust can implement explicit manifest registration, naming-convention lookup
of executables, or both. Discovery policies do not determine whether the
selected tool must be a process, native library or hosted module.

Lykn already depends on Clap, Serde and serde_json, and launches Deno with
`std::process::Command`. A manifest/process design can start from those pieces.
Registration, validation and invocation contracts remain work to implement;
their primitives are not the completed feature.

Owning source: [dependencies](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/Cargo.toml),
[current runner](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/main.rs#L568).

## Command parsing and help: Clap

Two useful mechanisms are available:

1. External-subcommand capture: derive supports an external variant containing
   `Vec<OsString>`. Lykn can resolve an unknown command and forward its tail.
2. Runtime command construction: the builder API can augment derived core
   commands using metadata. This supports integrated names, groups and help.

We can retain core derive parsing while constructing extension definitions at
runtime. The contract must decide how much provider argument grammar the host
understands versus forwards. Parse failures for known core commands must not
become external-provider execution.

References: [derive reference](https://docs.rs/clap/latest/clap/_derive/index.html#mixing-builder-and-derive-apis),
[external commands](https://docs.rs/clap/latest/clap/struct.Command.html#method.allow_external_subcommands).

The checkout resolves Clap 4.6.1, builder 4.6.0 and derive 4.6.1. Local builder
source verifies external capture, command/alias inspection and the `--` escape
trap recorded in the initial assessment. Its `builder/str.rs:1–22` documents
the `string` feature for owned runtime strings. Lykn currently requests only
the `derive` feature explicitly: a metadata-built tree should enable owned
dynamic names deliberately rather than leaking strings to obtain static
lifetimes. No feature change has been made.

## Execution choices

| Mechanism | Rust facility | Fit and consequence |
|---|---|---|
| External program | `std::process::Command`, `Child`, `Stdio`, `OsString`, paths and environment APIs | Strongest initial fit: independently built providers and normal CLI I/O; lifecycle and permissions remain explicit design work. |
| Internal compiled providers | Traits, dyn-compatible trait objects, enums/function pointers | Useful dispatcher/adapter structure. Implementations compiled into the host require rebuilding it when changed. |
| Native shared library | `libloading`, C-compatible exported functions, or `abi_stable` interfaces | Runtime native loading is possible, with explicit binary/ownership/lifetime compatibility obligations. |
| Embedded JavaScript | `deno_core::JsRuntime`, modules and Rust host operations | Could execute Lykn-generated JS inside the CLI; makes the host responsible for VM/module/service integration. |
| WebAssembly component | Wasmtime Component Model, WIT and generated Rust bindings | Explicit guest/host interfaces; requires a compatible producer and host integration. |

### External process: recommended starting point

`Command` configures an executable, arguments, working directory, environment
and I/O. `status()` inherits standard streams and waits; `spawn()` returns a
child handle. Arguments are supplied separately without shell interpretation.
An unsuccessful child exit is a status to inspect, not necessarily a spawning
error. Windows batch/shell entrypoints have special argument rules.
[Standard-library documentation](https://doc.rust-lang.org/std/process/struct.Command.html).

One adapter could launch a resolved executable; another could compile/run a
registered Lykn entrypoint through the chosen Lykn/Deno route. Both can share
naming/context/lifecycle policy without sharing a native ABI. The latter still
needs provider/consumer build and configuration ownership decisions.

For ordinary commands, argv plus explicit context and standard I/O may suffice.
If a provider later needs repeated host calls, a versioned message protocol over
pipes or a socket is possible. Keep framing separate from user output and
diagnostics. JSON/JSON-RPC is an option, not a selected API. Calling the actual
invoking Lykn binary through its public CLI is another route to host services.
Do not assume a resident daemon or shared compiler objects.

A process is not a sandbox. Interrupts, process trees, cancellation, output
ownership, numeric exits versus signal termination, and cross-platform behavior
need validation. Successful spawning alone does not establish these contracts.

### Internal Rust traits: an implementation seam

An internal provider interface can have executable and Lykn-source adapters.
A dyn-compatible trait allows heterogeneous dispatch; an enum is also reasonable
for a small known set of execution kinds. This internal choice need not be the
third-party plugin ABI.

Registration helpers such as [inventory](https://docs.rs/inventory/latest/inventory/)
collect registrations from linked code. They can organize compiled-in providers;
they do not by themselves let a user install an arbitrary new binary
implementation into an already built Lykn executable. Dynamic dispatch,
registration and code loading are distinct mechanisms.

### Native libraries: feasible with a deliberate ABI

[libloading](https://docs.rs/libloading/latest/libloading/) loads shared
libraries and obtains symbols. The [Rust Reference](https://doc.rust-lang.org/reference/items/external-blocks.html#abi)
gives Rust's native ABI no stability guarantees. An ordinary Rust trait object
is not a portable, independently versioned native plugin interface by itself.

A C ABI using FFI-safe functions/data, explicit ownership/deallocation and
careful library lifetimes is one route. A specialized alternative is
[abi_stable](https://docs.rs/abi_stable/latest/abi_stable/), supplying FFI-safe
types/interfaces and load-time layout checking; its documented plugin use case
does not support unloading. Neither isolates arbitrary native code from the
host process. Consider these for a demonstrated native integration need;
they are not prerequisites for arbitrary CLI commands.

### Embedded JS and Wasm: possible future adapters

[deno_core::JsRuntime](https://docs.rs/deno_core/latest/deno_core/struct.JsRuntime.html)
provides a JavaScript execution context with module loading, host operations
and event-loop APIs. Since Lykn produces JS, it is relevant. Embedding it would
be a distinct runtime project: it does not automatically reproduce the full
external Deno environment, module policy or permission contract. No size,
startup or dependency measurements have been made here.

[Wasmtime's Component Model API](https://docs.rs/wasmtime/latest/wasmtime/component/index.html)
uses WIT to describe guest exports and host imports, with `bindgen!` generating
Rust types/traits. Lykn's inspected compiler targets JS, not Wasm; selecting
Wasm as the only plugin format would introduce a new production route rather
than directly support existing Lykn-authored tooling. This could be another
adapter; it is not required to deliver the requested CLI experience.

## Recommendation and remaining decisions

Recommend the following composition for design discussion:

- Serde-backed static metadata and explicit activation/ownership validation.
- Existing core Clap declarations combined with metadata-aware extension
  parsing/help and raw argv forwarding where appropriate.
- A narrow internal runner abstraction backed initially by process execution,
  with external-program and Lykn-source forms considered explicitly.
- A versioned public invocation/context contract rather than dependence on
  compiler internals. Add richer host services for concrete provider needs.

This preserves the endorsed independence and developer experience. It does not
settle manifest syntax, ambient PATH activation, scope precedence, supported
provider forms in first delivery, or a host API. Decide these before decomposition.

No source edits, dependency installations, new executable helpers, prototypes,
benchmarks or implementation tests occurred. New findings are documentation/
source-attested. Availability is not measured suitability or independent
project acceptance.
