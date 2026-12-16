# Arc01 — How much runtime does Lykn want to own?

**Planned research and discussion · 16 December 2026 · No development**

Take one line of proposed Lykn and follow it down to the operating system.

```lykn
(bind text (await (runtime:read-text-file "./notes.txt")))
```

Who resolves the import, decides whether the program may read the file, starts
the read, wakes the promise and decides the program can exit? Now put a macro
in that same file. Who runs *that* code, when, and with whose authority?

Those questions anchor the arc. The example uses the proposed
[Project13 interface](../../project13-pluggable-runtimes/artifacts/runtime-selection-and-portable-api.md).
We will reason from existing source and documents. We will not build a runtime
or treat the sketch as an executable example.

## What changed

In the [9 October announcement](https://deno.com/blog/cloudflare), Deno's team
committed to continued support for `rusty_v8` and described plans to integrate
it into `workerd`. It also said JSR would continue operating. The
[15 October follow-up](https://github.com/denoland/deno/issues/37030)
describes monthly Deno 2.9.x LTS fixes and security updates until October 2027,
with future governance under consideration. As of this planning pass we have
no confirmed successor in those statements. Treat the ongoing maintenance of
`deno_core`, `deno_runtime`, extensions, binary archives and registries as
separate questions. Record changes at the first and last meetings.

The decision is whether Lykn benefits enough from owning an execution host to
justify its continuing cost. A useful initial conjecture is that a Lykn-owned
module loader and a few host operations on top of `deno_core` might give us
most of what we want. Try to disprove it. A stable community Deno, high demand
for Node packages, a costly core upgrade path or a compelling need to control
scheduling directly could each change the answer.

## How we read together

Suggested budget for Duncan to adjust at kickoff is **six reading discussions
and a seventh synthesis meeting**, each about 45–60 minutes. Allow up to two
hours of source preparation per meeting. Spread them through 2027 at our own
pace. Aim to revisit the decision while the 2.9.x maintenance window is still
open. This is a proposed limit for later work, with no automatic schedule.

For each meeting Sophie brings a short excerpt or code path, one diagram or
trace if useful, and a serious objection to the prevailing view. Duncan chooses
the part worth lingering over. Start by predicting what the source will do,
then read it together. End by recording what changed our minds, what we still
disagree about, and which question is worth the next meeting. Preserve Duncan's
own assessment separately from Sophie's inference. Leave unread sources marked
unread. A meeting can end with a better question.

The [reading guide](artifacts/reading-guide.md) pairs each meeting with sources
and a place to start. Treat the seven entries below as proposed research slices.
No slice is open. When undertaken, keep notes and annotated references in the
owning slice's `artifacts/`. Give each finding a source and location, version
or commit, access date, evidence type, counterexample or limitation, and the
decision it affects. Link to authorised texts. Keep quotations brief.

### 01 · What do we want to keep?

Read the announcement alongside Lykn's philosophy and Project13. Imagine the
Discord developer choosing Node, a library author publishing ESM, and a Lykn
developer installing a single tool on a fresh machine. Which experience would
make a new runtime worthwhile? Would our answer change if community Deno
thrived? What would we decline to maintain even if it came for free today?

Agree on essential, desirable and dispensable behaviours for the first host,
acceptable maintenance effort and platforms, and the meaning of “Lykn runtime”.
Record separate expectations for a standalone executable, an embedded engine
and a host for compiler macros. Carry that shortlist into every comparison.

### 02 · What does the Rust compiler actually need?

Follow two cases on paper from the same pinned Lykn source revision.

- **A, application.** Start with a macro-free typed function and ordinary ESM.
  Extend it to an imported workspace helper, a UTF-8 file read and awaited
  stdout. Follow emitted checks, import resolution, permissions, success,
  a missing file and a denied read. Mark where Project13 is hypothetical.
- **B, build.** Add one user macro, first local and then imported. Trace what
  is expanded, what JavaScript is evaluated, what crosses the subprocess
  boundary, what is cached or fetched and what survives in the application.
  Ask whether macro isolation and application execution should ever share a
  process. Keep that decision independent of the application engine.

Draw a dependency map by phase. Include build/staging, tests and doctests,
plugin providers, package acquisition, publishing and browser tooling. Distinguish
production calls from test helpers, stale comments and optional paths. Inspect
the public JS compiler and browser path for constraints on the shared output.
For each dependency record caller, job, observed source, required behaviour,
current provider, alternative and remaining uncertainty. Identify Deno uses
that survive a Node launch. Return this early finding to the Project13 discussion.

### 03 · Where does Deno earn its keep?

Follow A from the Deno CLI through worker bootstrap, extension registration,
permission checks and filesystem ops. Trace the return through the executor,
event loop and promise jobs. Mark what belongs to the CLI, `deno_runtime`,
individual extensions, `deno_core`, Rust bindings, V8 and the OS. Repeat the
relevant parts for B. Distinguish policy decisions from engine mechanisms.

Build a table with one row per required behaviour from 01–02. Mark each Deno
facility **keep, replace, omit or unresolved**, with evidence and consequences.
Include ESM identity and cycles, dynamic imports, top-level await, data modules,
diagnostics/source maps, resources, cancellation, timers, streams, Web APIs,
network/TLS, package resolution and permissions. Trace one dependency that
looks removable but is pulled back by another feature. Counts of crates or
lines alone cannot establish usefulness.

### 04 · How far down would we enjoy going?

Read the embedding examples from the bottom up. Annotate where an isolate,
context, handles and callbacks enter, and which component must make progress
after JavaScript yields. Compare Deno's custom runtime tutorial to the current
source. Use the async semantics paper to predict what observable differences
a different scheduling policy could produce. What happens to a pending promise
when no live I/O can wake it?

Sketch three Rust boundaries for A and B using `MainWorker`, `JsRuntime` and
the `v8` crate directly. Assign an owner to each responsibility from 03. Cover
host callbacks and buffer lifetimes, exception conversion, cleanup, pending
work, rejection reporting, debugging and snapshots. Discuss passing emitted
ESM and source maps in memory versus preserving an ordinary module graph and
a process boundary. Pin what `lykn-lang` can already provide and what would
have to be invented. Record which choices keep the compiler usable on its own.

#### One engine, two environments?

Start with [Could Lykn's first runtime be its macro evaluator?](artifacts/rusty-v8-macro-evaluator.md).
The discussion follows the existing seven evaluator operations through four
diagrams and asks how far synchronous macro expansion could go on plain V8.
Bring its open questions to the comparison below.

Could the Rust compiler carry a small evaluator for user macros while
applications run in a richer host selected through Project13? Explore this
as a separate design choice across the five candidates. Sharing an engine
implementation, sharing a process and sharing live state are three independent
decisions.

| Question | Compile-time environment | Application environment |
| --- | --- | --- |
| What crosses the boundary? | Trace syntax, source locations, declared inputs, expanded forms and diagnostics. | Trace emitted ESM, source maps, application arguments, output and exit status. |
| What can it access? | Which macros need files, environment variables, a clock or network access? Could the compiler supply declared inputs and handle acquisition separately? | Which operations come from the portable API and which require explicit host facilities and grants? |
| How long does it live? | Compare fresh evaluation per build with reuse in a watch session. What must reset between projects, failures or cancellations? | Follow pending I/O and shutdown for a short CLI and a long-lived service. |

Draw three arrangements on paper. Start with today's Deno evaluator and an
independently selected application host. Then compare a common Rust engine
with distinct isolates in one process against separate processes built from
shared Rust components. Consider reusing module identity rules, source mapping
and diagnostic formatting. For each arrangement mark who owns globals,
module caches, open handles, permission decisions and recovery after failure.
Identify the cost of duplicated machinery and what evidence would favour
keeping a single host implementation.

**A thought experiment for us.** An imported macro reads a schema and emits a
parser. The application reads only a user's notes. Switch the application from
Deno to Node, edit the schema, then rebuild a second project in the same
session. Predict which changes should alter the expansion, which should
invalidate cached inputs and which permissions belong to each phase. Could
the application grant accidentally authorise the macro, or the macro's file
contents leak into the shipped program? Repeat with a failed expansion.
Distinguish deliberate target-dependent generation from accidental host
dependence. Record any incompatibility with existing macros.

### 05 · What would a fork cost on an ordinary Tuesday?

Compare tracking community Deno, carrying a small downstream patch set and
maintaining a Lykn-specific fork. Choose one actual upstream update and trace
its release notes, changed components, tests and binary supply chain on paper.
For each embedding route repeat the same exercise down to the engine and
bindings. Who notices an upstream fix, adapts it, builds for each platform,
tests, distributes updates and responds if a prebuilt archive disappears?

Record a maintenance table covering upstream activity and ownership, divergence,
platform coverage, transitive licensing and attribution questions, distribution,
patch turnaround, CI resources and available maintainers. Distinguish documented
costs from estimates and unknowns. Reconsider a fork both with a healthy
successor and with no successor. Use the subprocess paper to examine trust
boundaries for compiler inputs and third-party packages. A V8 isolate alone
does not establish an application permission policy.

### 06 · Can a third host fit Project13?

Take the shortlist through the same proposed CLI and library contracts as Node
and Deno. Walk a portable library used by two applications, a host-specific
import, and a relocated artifact. What breaks if a library needs `node:`, a
Deno import map, JSR or a native package? How do we report unsupported
operations or permission flags? Separate registry availability from resolver
and lockfile behaviour. Keep ordinary ESM export and browser consumers visible.

Write a short compatibility note for Project13. Identify decisions worth
preserving in a possible 0.7.0, constraints a third host would impose and
choices safe to defer. Sketch the first program a possible 0.8.0 host would
run, what a user installs, and what still needs Deno or Node. Include the
case where applications move first and macros stay put, and the reverse.

### 07 · Which path would we choose, and why might we be wrong?

Recheck stewardship and the selected upstream revisions. Revisit the priorities
from 01 before reading the comparison. Each of us makes the strongest case for
a different option. Record both views before agreeing on a recommendation or
a bounded deferral. Include what evidence would reverse it.

Give separate recommendations for macro evaluation and application execution.
Identify which Rust components to share, which state must remain private,
and whether the benefits justify two environments. Include the possibility
that Lykn's first owned host serves only the compiler while users keep running
applications on Node or Deno. Explain what each path would let users install
or omit at build time and at deployment.

## Common comparison and stop rule

Use the same required behaviours, input cases, platform assumptions and update
in every column. Keep the following five alternatives visible through synthesis.

| Candidate | Question that could rule it out |
| --- | --- |
| External Deno and Node via Project13, including a community successor | Which essential Lykn experience remains impossible or fragile? |
| Maintain a Deno fork | Which indispensable features justify tracking the entire distribution and its patches? |
| Embed `deno_runtime` and selected extensions | Can we separate the worker and needed facilities from CLI policy and unwanted dependencies? |
| Build on `deno_core` | How much host policy, async integration and extension maintenance comes back to Lykn? |
| Embed V8 through `rusty_v8` directly | Which necessary control warrants owning module loading, host bindings and scheduling integration? |

For each behaviour and option mark **supplied, configurable, Lykn work,
incompatible or unknown**. Cite the evidence, uncertainty and responsible
maintainer. Separate application and macro answers. Discuss startup, memory,
binary size and throughput as unknowns until genuinely comparable measurements
exist. Flag tutorial age, different engine versions, platform gaps and missing
evidence. Avoid aggregate scores that hide an unmet essential requirement.

Prefer the smallest continuing obligation that meets the agreed essentials.
An unsupported essential or unowned patch path blocks a positive recommendation
for that scope. If the result hinges on an unknown, identify one discriminating
question, the evidence needed and a revisit trigger. Stop at synthesis or the
agreed budget, whichever comes first. Return uncovered questions to Duncan
before extending the reading or proposing any experiment.

The proposed final record belongs in this arc's `artifacts/`. Include the
dependency map, annotated bibliography, comparisons, Project13 note, decision,
dissent and review date or trigger. Link the underlying notes. Review against
the [arc ledger](ledger.md) with Duncan. No outcome starts development.

## Version history

- 2026-12-16 v1.2 — Preserve the macro evaluator feasibility discussion and
  diagrams for meetings 02 and 04. The research scope stays open.

- 2026-12-16 v1.1 — Add the two-environment comparison to meeting 04 and
  separate host recommendations to meeting 07.

- 2026-12-16 v1.0 — Plan seven shared discussions and a research decision.
