# Reading together — Lykn, Deno and V8

A starter shelf for the [seven conversations](../arc-plan.md), assembled
16 December 2026. These are reading invitations. We have yet to discuss them
or validate a design together. Read the first item in each section together
and dip into the companion references as needed.

## 1 · Begin with the opportunity

- [Ryan Dahl, *Deno is joining Cloudflare*](https://deno.com/blog/cloudflare)
  (9 October 2026) and [the maintainers' follow-up](https://github.com/denoland/deno/issues/37030)
  (15 October, living issue). Read the commitments for the runtime, JSR and
  `rusty_v8` separately. Distinguish the maintainers' statements from community
  suggestions. Which parts of the stack have no comparable commitment?
- [Lykn's philosophy](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/docs/philosophy.md) and
  [Project13's proposal](../../../project13-pluggable-runtimes/artifacts/runtime-selection-and-portable-api.md).
  Compare a seamless `lykn run` with an application distributable to someone
  who has never installed Lykn. Which goal needs an engine of our own?

**A first meeting we could do over coffee.** Spend ten minutes on the two
announcements, ten on the Lykn principles, then take turns finishing “The one
thing I'd love to do with our own runtime is …”. Pick one promise each that
we would be willing to maintain. Keep the answers for meeting seven.

## 2 · Read our own Rust first

Read [the macro evaluator discussion](rusty-v8-macro-evaluator.md) alongside the
source. Predict which of the seven operations the `twice` example needs.
Revisit the engine diagram in meeting 4 and challenge the zero-`deno_core`
hypothesis with an imported macro.

Source pointers use `.worktrees/0.6.x`, branch `release/0.6.x`, commit
`d7ab04f41c6e3b52706956a65ff3a0fb457fa457`. Refresh the baseline when we
start and record differences from this snapshot. Treat later release branches
as separate evidence if we consult them.

- Start at [cmd_run](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/main.rs#L760). Follow the workspace and single-file
  paths into [build_project](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/dist.rs#L2033) and
  [prepare_source](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/compile.rs#L120). Find the point at which the
  compiler has finished but the application host has yet to do any work.
- Read [expand](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/mod.rs#L63) alongside
  [the evaluator command](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/deno.rs#L47).
  Find the early return, then follow a macro through the child process. Compare
  compiler-owned configuration with the application's configuration.
- Follow one example each of [tests](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/command_host/native/test.rs#L546),
  [plugins](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/plugins.rs#L870) and [dependency management](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/add.rs#L158).
  Check actual callers before declaring a required dependency.
- A useful surprise in the [protected host contract](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/docs/host-contract.md)
  is that some compiler-owned references can involve a `data:` module. Ask how
  a minimal loader would handle the emitted program even when the author wrote
  no explicit host import.

## 3 · Descend through Deno

- [Deno’s runtime README](https://github.com/denoland/deno/blob/main/runtime/README.md)
  introduces `MainWorker`. Take a single path through the tagged
  [run command](https://raw.githubusercontent.com/denoland/deno/v2.9.0/cli/tools/run/mod.rs), [worker](https://raw.githubusercontent.com/denoland/deno/v2.9.0/runtime/worker.rs)
  and [filesystem ops](https://raw.githubusercontent.com/denoland/deno/v2.9.0/ext/fs/ops.rs). Find who supplies the module
  loader and who checks the requested path. Compare the
  [documented permissions](https://docs.deno.com/runtime/fundamentals/security/).
- **Keep versions together.** [Deno v2.9.0](https://github.com/denoland/deno/tree/v2.9.0)
  is a reproducible starting point. Its [manifest](https://raw.githubusercontent.com/denoland/deno/v2.9.0/Cargo.toml) lists
  `deno_runtime` 0.260.0 under `runtime` and `deno_core` 0.405.0 under
  `libs/core`. Its [lockfile](https://raw.githubusercontent.com/denoland/deno/v2.9.0/Cargo.lock) records `v8` 149.4.0.
  Locate the matching source from that tree before drawing conclusions.
  Recheck the available 2.9.x maintenance tag when we meet. Keep moving
  `main` and `latest` examples distinct from the pinned release.

## 4 · Climb back up from V8

- Bartek Iwańczuk's *Roll your own JavaScript runtime*
  [part 1](https://deno.com/blog/roll-your-own-javascript-runtime),
  [part 2](https://deno.com/blog/roll-your-own-javascript-runtime-pt2)
  and [part 3](https://deno.com/blog/roll-your-own-javascript-runtime-pt3).
  Start with the small file program. Skim the later additions for the costs
  of fetch, transpilation and snapshots. Read the 2022–23 tutorial as design
  history. Which components can our Rust compiler already supply?
- Compare [V8's C++ embedding overview](https://v8.dev/docs/embed) with the
  [Rust hello world](https://github.com/denoland/rusty_v8/blob/main/examples/hello_world.rs)
  and [rusty_v8 build notes](https://github.com/denoland/rusty_v8). Mark the
  responsibilities still missing between evaluating a script and running A.
- Read [JsRuntime](https://docs.rs/deno_core/latest/deno_core/struct.JsRuntime.html)
  around module evaluation and polling. Find the equivalent calls in the
  chosen source version. Draw the point where a Rust future completes and
  JavaScript gets its next turn.
- [Loring, Marron and Leijen, *Semantics of Asynchronous JavaScript*](https://research.google/pubs/semantics-of-asynchronous-javascript/)
  (2017). Use its event relationships to draw a possible trace of A.
  Check assumptions against ECMA-262 on [jobs and host hooks](https://tc39.es/ecma262/multipage/executable-code-and-execution-contexts.html)
  and [modules](https://tc39.es/ecma262/multipage/ecmascript-language-scripts-and-modules.html).
  Which parts belong specifically to the Node model studied in the paper?

**Read across the two environments.** Return to the evaluator command from
meeting 2 with the V8 embedding example open beside it. For the
[schema macro thought experiment](../arc-plan.md#one-engine-two-environments),
draw the smallest set of inputs that could reproduce an expansion on another
machine. Circle anything shared with the running application. Which circles
represent reusable Rust code, and which represent live data or authority?
Bring that drawing to the subprocess reading in meeting 5.

## 5 · Read like the next maintainer

- Choose an entry from [Deno releases](https://github.com/denoland/deno/releases).
  Follow its diff and lockfile to the layer affected. If it never touches the
  engine, mark engine-update costs unresolved. Read the [Rust bindings'
  build instructions](https://github.com/denoland/rusty_v8) with a second
  operating system in mind.
- [*Cage4Deno*](https://cs.unibg.it/seclab-papers/2023/ASIACCS/paper/cage4deno.pdf)
  (ASIACCS 2023). Read the architecture and subprocess trust assumptions.
  Compare them to today's macro evaluator and plugin boundary. Which assumptions
  have aged? Which still matter when a compiler runs user code?
- Optional discussion of responsiveness from [Davis, Williamson and Lee,
  *A Sense of Time for JavaScript and Node.js*](https://www.usenix.org/conference/usenixsecurity18/presentation/davis)
  (USENIX Security 2018). Ask how a long-running callback affects cancellation
  in a CLI versus a long-lived embedded host. Keep those workloads separate.

## 6 · Return to the programmer

- Compare the [Project13 API table](../../../project13-pluggable-runtimes/artifacts/runtime-selection-and-portable-api.md)
  with [Node ESM](https://nodejs.org/api/esm.html), [Node filesystem promises](https://nodejs.org/api/fs.html),
  [Deno file operations](https://docs.deno.com/api/deno/file-system/) and the
  [Project12 staging work](../../../project12-language-workflow-hardening/project-plan.md).
  Follow the same import after moving the application out of its workspace.
  Compare a dependency-free program with one using a registry package.
- Revisit [Project07's library direction](../../../project07-core-library-research/project-plan.md)
  and [Project08's command providers](../../../project08-cli-plugins/project-plan.md).
  Identify what a new host would have to implement and what can stay in an
  optional library or separate tool.

## 7 · Reread our own disagreements

Bring the two promises from the first meeting, the obligation table, the
strongest counterexample to each preferred route and any upstream changes.
Read the least convincing link in our argument together. If we would still
disagree after resolving it, name the difference in values driving the choice.

## How to grow this shelf

Follow citations from one anchor paper and one upstream design discussion
per topic. Search ACM Digital Library, USENIX, Google Scholar and arXiv for
“Deno runtime embedding”, “Rust V8 bindings”, “JavaScript host jobs” and
“JavaScript module loader semantics”. Search maintainers' repositories and
release notes for the exact crate and symbol as well. Add a reading when it
changes a live question or supplies contrary evidence. Within the agreed
budget favour primary sources and accessible full texts. Record a paywall or
empty search as a limitation. The three papers above address related design
questions. None settles the choice of a Lykn host.

Use a short note for each reading. Record **title, author, date, URL and
section**, **revision and date consulted**, **read in full, excerpt or
abstract**, **claim**, **contrary evidence**, **consequence for A or B** and
**question for Duncan and Sophie**. Keep historical results separate from
claims about current versions.
