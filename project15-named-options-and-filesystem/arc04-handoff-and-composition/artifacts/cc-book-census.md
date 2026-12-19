# Project15 Book impact census

## Baseline and scope

Read-only inspection of the Book content at
`56ccd982b6496b936205dbc4351da780d147253c` in
`/Users/oubiwann/lab/cnbb/lykn`, using Git object reads. The published
commit is *Order the packaged ADT example for Book doctests*. The Book's
AGENTS.md and the Project15 preliminary census were read in full. The
Book owns content, Project15 owns the plan and evidence. No Book edits,
Git writes, publication or rendering occurred in this census.

The following locators use paths relative to the pinned Book. Section
names identify the intended insertion points. Dispositions are
provisional until accepted compiler and package evidence exists.

## Core reading and proposed edits

| Locator and read extent | Existing teaching | Provisional disposition |
| --- | --- | --- |
| `src/part2/chapter7/6-parameters.md` complete | Typed pairs, defaults and runtime destructured object arguments. It calls the latter idiomatic named parameters. | Retain all examples. Qualify the phrase as runtime object parameters and cross-link a short explanation of compile-time macro options once Arc03 defines them. Do not imply general keyword arguments. |
| `src/part3/chapter15/3-parameter-destructuring.md` complete | Typed leaves, default values after JS destructuring, nested alias selectors and array patterns. | Retain runtime behavior. Add a brief cross-reference only if needed to distinguish a literal macro option from an object property or typed parameter default. Preserve nested getter/check and strip semantics. |
| `src/part3/chapter16/2-import.md` complete | Named/default imports, camelCase conversion, alias and banned namespace imports. | Add a small separate macro-import example using `(alias original local)`, including a qualified local name. Exact macro spellings are preserved. Runtime import rules remain as written. |
| `src/part3/chapter16/3-export.md` complete | Inline runtime export examples and no wildcard. | Explain explicit macro export in the macro lesson and link it here. Check the accepted macro spelling before teaching it. Ordinary top-level `exports` guidance in Book AGENTS stays intact. |
| `src/part3/chapter16/5-alias-everywhere.md` complete | Universal alias in destructuring and ordinary imports, historical `as` origin. | Add macro imports as another use, documenting `as` compatibility only if accepted. Do not equate macro name lookup with runtime namespace imports. |
| `src/part3/chapter16/6-module-design.md` complete | Named runtime exports, ADT owner identity, member/root mappings, public package paths versus private files. | Add a concise macro-entry visibility paragraph. Preserve distinct runtime package exports and private helper paths. No inferred macro re-export facility. |
| `src/part7/chapter33/3-macros.md` complete | Pass 0 imports, pass 1 described as expansion, pass 2 recursive walk, synchronous JS evaluation, quasiquote example. | Correct pass 1 to compile local macro definitions and pass 2 to expand calls to a fixed point within the recursive walk. Explain explicit export, private names, original-to-local binding and the actual cache policy. Add accepted option validation/defaults and emitted code only after implementation. Retain synchronous macro execution. |
| `src/part3/chapter17/3-async-await.md` complete | Explicit async wrapper, unary await and module top-level await. | Add lexical-context checks after Arc02, including generated await and nested synchronous functions and formal defaults. An explicitly selected async macro mode may emit await at the call site only in an allowed region. It must not silently make the enclosing function async. Show the real diagnostic. |
| `src/part3/chapter17/4-error-handling.md` complete | Catch around awaited work, Result example, shallow await and error propagation. | Add a checked FS read/parse failure example after the package contract settles. Distinguish compile-time invalid options, permission/I/O rejection and JSON SyntaxError. Keep actual error values and causes observable. |
| `src/part6/chapter28/3-file-system.md` complete | Direct Deno async text I/O, Node comparison and explicit read/write grants. | Add opt-in package setup and the accepted read/write examples, all supported mode/format combinations and default behavior. Preserve direct host calls and first-class promise access. Verify permission error name on the measured Deno version and show narrow real grants for the executed files. |
| `src/part5/chapter25/2-json.md` complete | JSON parse/stringify, invalid input, reviver and data conventions. | Cross-link a tested read/edit/write example; parsing stays an explicit runtime step. Project07 owns broader JSON/YAML library research. No invented JSON package or implicit conversion. |
| `src/part8/chapter36/5-cli.md` complete | Async main, direct Deno read/write, command-line parsing and match. | Consider replacing one pair of direct calls with verified optional FS calls and a setup note. Preserve stdin/stdout and error behavior. Recheck the whole program if changed. |

## Adjacent reading

| Locator and read extent | Disposition |
| --- | --- |
| `src/part3/chapter14/1-js-namespace.md`, `2-kernel-passthrough.md`, `3-library-patterns.md`, `4-interop-spectrum.md` complete | Retain direct host interop and callback/receiver examples. Optional FS output is ordinary host code; it does not abolish direct access or introduce a mandatory runtime. Only add a cross-reference if needed. |
| `src/part3/chapter17/1-why-async.md`, `2-promises.md`, `5-combinators.md`, `6-sequential-parallel.md`, `7-event-loop.md` complete | Preserve promises and explicit scheduling. Direct host async calls return first-class promises; use those for concurrent work. Do not suggest awaiting sequentially or that a macro automatically infers async effects. |
| `src/part2/chapter9/5-exceptions.md` and `src/part2/chapter10/8-option-result.md` complete | Preserve try/catch/finally and Result distinctions. The historical prelude description belongs to type/ADT policy; do not use this project to change it. |
| `src/part6/chapter28/5-streams.md`, `6-environment.md` complete | Buffering versus streams and environment grants remain separate concerns. The FS proof does not imply streaming APIs. |
| `src/part6/chapter29/2-writing-tests.md`, `7-running-tests.md` complete | Preserve testing macro imports and their special test-body async behavior. Distinguish that macro's established behavior from arbitrary async function inference. Keep lisp fence selection and project-context skips. |
| `src/part6/chapter30/1-workflow.md`, `5-project-structure.md` complete; `4-lykn-cli.md` reviewed for commands, staging, native permissions, member mappings | Add a minimal setup/CLI cross-link if needed. Preserve ordinary runtime/tooling metadata and plugin/native trust policies. The CLI's macro-module staging has distinct source-copy behavior. Do not claim a published package exists. |
| `src/part6/chapter31/1-pipeline.md`, `5-deployment.md` complete; `src/part8/chapter38/6-deploy.md` complete | Preserve staging, relocation and browser asset controls. If a package recipe is added, test source-to-staged consumer with real package metadata and relative payloads. Browser file-backed macro imports remain unsupported unless independently changed. |
| `src/part7/chapter33/1-architecture.md`, `2-classifier.md`, `4-three-phases.md`, `6-parallel-compiler.md` complete | Revise only demonstrated macro/await pipeline claims. Maintain native versus JS/browser diagnostic boundaries and the analyzer's existing scope. |
| `src/part7/chapter34/1-how-it-works.md`, `3-errors.md`, `5-dev-vs-prod.md` complete | Preserve browser shim versus compiled ESM distinction. Do not promise browser filesystem loading or broad diagnostic parity. Runtime errors and compiler errors remain distinct. |

## Contract boundaries

The source work currently establishes an explicit macro export/import
direction and a native legacy lane. It does not yet establish a public FS
API. In particular, test the accepted module declaration spelling and
macro alias against the final compiler before putting a runnable example
in the Book. General runtime `exports` conventions do not prove
`(exports (macro ...))` support.

Literal keyword/value options for an opt-in macro are a compile-time
contract. A destructured `(obj ...)` is a normal runtime argument.
Defaults, duplicate/unknown keys and accepted literal values must be taken
from the accepted schema. Check evaluation order and single evaluation
for path/content expressions. Verify which mode and format combinations
actually exist before describing them. Avoid claiming dependent types,
automatic async conversion, or an implicit mandatory library.

For `@lykn/fs`, distinguish compile-time macro resolution, generated direct
host operations, Deno runtime permissions, and package payload resolution.
A staged package's existence is not a registry release. Record exact
package identity/version and accepted compiler pin. For async modes,
verify emitted await in the lexical region, and show direct Deno calls
when a first-class promise is required. Runtime permission denial and
missing files remain observable; use narrow grants and noninteractive
execution. No general Node or browser filesystem support is implied.

## Executable and render plan

1. Once Arc01–03 are accepted, record exact compiler and package commits,
   source and staged metadata, and executable inputs. Recheck each
   candidate fence in its real project context. Retain independent
   positive and negative controls for alias visibility, options, lexical
   await, missing files and permissions.
2. Use `lisp` fences for this edition. Prefer standalone executable
   fences where possible. For multi-file examples use named, complete
   producer/consumer files and explicit shell commands, with
   `lisp,skip` only for fragments that cannot run alone. Run the full
   recipe using the Lykn CLI, then compile checked and stripped output,
   execute with narrow grants and verify actual contents. Record every
   skipped fence and its external execution evidence.
3. Run the candidate `lykn test --docs src --fence lisp` from the Book
   root with the pinned toolchain. Retain actual pass/fail/skip counts and
   baseline failures. Include both tags if a new `lykn` fence is used.
   Documentation compilation alone does not execute the asserted
   producer/consumer workflow.
4. In the authorized Book task checkout, run `make test-build` and
   `make build-mdbook` using the Book's installed tools. Inspect affected
   HTML pages and links and the generated `book/epub/Lykn.epub`, including
   code fences, navigation and images. Record tool versions, exits,
   output paths and actual EPUB inspection. The Book config enables HTML
   and EPUB renderers and the EPUB image-path preprocessor. Do not deploy
   or invoke publishing from these checks.
5. Route any reproducible compiler or tooling defect to the language
   discovery register and an owning slice or explicit deferral. Obtain
   independent review of exact Book changes and execution receipts.

No current Book acceptance is claimed. The preliminary census remains
preserved alongside this deeper readback.
