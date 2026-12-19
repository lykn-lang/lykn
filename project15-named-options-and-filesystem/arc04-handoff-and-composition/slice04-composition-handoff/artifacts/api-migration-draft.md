# Project15 API migration draft

2026-12-19 UTC. Draft for final source/Book reconciliation, not acceptance or
publication. Source inspected through immutable Git objects only: release
`44630d6c93f9e0a162894435f075a72b386a495e` to pending write/composition
`77db2b42e51b0acbcc1eafeb650a7155a8baf489`, tree
`91cb356fdf7b6c42f23e768e37a0a96ae6a626cc`. Accepted read checkpoint is
`52172fdf65165026982496114717f4fe12dfa73d`; its compiler core incorporates
accepted Arc02 `ff3617b80df3223f7aea0bc190aa5ba9ba80cc2f`.
Final accepted source and filesystem Book pins remain **unresolved**.

## Rust callers

These are externally reachable source API changes, because `lykn_lang`
publicly exposes `expander` and `classifier` in `src/lib.rs:4,9`.
Locators below are under `crates/lykn-lang/src` at the pending ref.

| API | Migration |
| --- | --- |
| `expander/mod.rs:34–55` | Replace `CompiledMacro { name, js_body }` with `CompiledMacro { name, implementation: MacroImplementation::Lykn(js_body) }` for a compiled Lykn body. Read the enum instead of assuming every macro stores a JS body. `MacroEnv` remains a map alias. |
| `expander/mod.rs:41–52` | Surface callbacks use `MacroImplementation::Surface(SurfaceModuleId)`. The new public handle has a private numeric field; obtain it from the evaluator, not an integer or a serialized cache. |
| `expander/deno.rs:194–255` | `DenoSubprocess::allocate_surface_module()` and `bind_surface_macros(module, &env)` are new. `load_surface_macros(module, module_dir, js_rel_path)` and `eval_surface_macro(module, name, args)` now require the owning module handle. Retain one handle for that module's bindings/companions within that subprocess lifetime. |
| `classifier/mod.rs:153–155` | New additive `validate_await_context(forms: &[SExpr]) -> Vec<Diagnostic>` expects expanded, resolved Source. CLI shared validation already invokes it. Calling a raw emitter alone is not equivalent. |

An alias changes the caller spelling, not the callback's owning module or
private helper closure. Unknown module handles do not fall back to another
module's same-named callback. Existing macro cache values contain the new
compiled representation. Pattern projections, lexical source-role transport
and subprocess JSON protocol details remain compiler internals; this draft
does not promise a stable external protocol or serialization ABI.

## Language and JavaScript callers

The public JS primary entry signatures (`read`, `expand`, `expandExpr`,
`compile`, `compileExpr`, `lykn`) and browser entry exports are unchanged.
Compiler-internal source-origin facts are not user annotations.

Portable macro libraries explicitly export definitions, for example
`(export (macro answer () \`41))`. Other local/imported macros remain private
in an explicitly exporting module. Surface companion registrations remain
available. Native legacy modules with no explicit macro exports retain their
existing compatibility behavior. Imports accept canonical
`(alias original local)` and compatibility `(as original local)` with exact
three-atom structure. This adds no namespace syntax or browser filesystem
macro imports.

Native and applicable public expansion paths reject effective `await` and
`for-await-of` in synchronous callable bodies, formal initializers and class
field initializers. Macro output has its actual call-site context; expansion
does not make a caller async. Explicitly async ordinary methods and nested
async callbacks have their own authority. Constructors/accessors remain
synchronous. Existing strict bare-kernel admission priority and the low-level
raw writer distinction remain. Previously recorded quote, generator
instrumentation, native class-base and typed-formal writer/role limitations
are not repaired by this policy.

## Optional library authors and consumers

`lib/named-options/mod.lykn` exports `required`, `choice`, `parse-options`.
Parsing returns a `values` Map and supplied-name `order` array; Required
values retain original AST nodes, Choice values are literal spellings/defaults.
Macro authors still own generated runtime expression order/single evaluation.
Ordinary runtime calls do not acquire a keyword argument ABI.

Pending `lib/fs/macros.lykn` registers `read-file` and `write-file`.
Both require `:path`; writes also require `:data`. Both default to
`:format :text` and `:mode :async`, with `:bytes` and `:sync` alternatives.
Writes default to `:if-exists :replace`; `:error` uses host exclusive creation.
Required expressions evaluate once in written order. Async expansions contain
explicit await; host calls use lexical Deno and retain permissions/errors.
There is no additional atomicity/durability guarantee or runtime macro/helper
import. Packages are locally staged, version `0.0.0`, and unpublished.

The explicit producer uses the selected Apache-2.0 workspace manifest,
approved local compiler/native esbuild 0.25.5, captured input bytes, notices
and a fresh dist staging path. It does not add a default root build/CI native
tool requirement, Node runtime or npm-install step. Existing compiler
dependencies are unchanged. One cooperating producer per source/output is
the documented concurrency contract.

## Proposed public draft release-note text

Keep the existing `release-notes-0.6.0.md` draft/publication disclaimer intact.
Owner must choose the correct unreleased document before insertion; do not
rewrite a cut release's history. Proposed wording after final acceptance:

> Macro imports now preserve each callback's original module and private
> helpers, including aliases and same-named macros from different modules.
> Export portable macros explicitly and rename imports with
> `(alias original local)`; the older `as` spelling remains accepted.
>
> Native and public compilation diagnose suspension in synchronous callable
> bodies, formal initializers and class fields. Use explicit async callables
> or module-level await. Macro expansion retains the caller's context.
>
> Optional Lykn-authored named-option and filesystem macro packages can be
> staged locally with the companion producer. Filesystem macros expand to
> direct Deno reads/writes; no runtime schema helper is imported. The producer
> is opt-in and uses a supplied native esbuild, without a Node installation.
> These source packages have not been published to a registry.
>
> Rust API migration: `CompiledMacro::js_body` becomes
> `implementation: MacroImplementation`; surface evaluator load/evaluation
> calls now require an evaluator-owned `SurfaceModuleId`. The public
> JavaScript entry signatures are unchanged.

## Proposed README addition

> Optional named-option macros are described in
> [the authoring guide](docs/guides/18-named-options.md). To stage and use the
> local `@lykn/fs` read/write macros, follow the
> [filesystem guide](docs/guides/19-filesystem-macros.md), including its tool
> pins and Deno permissions. The package is opt-in and locally staged;
> applications that do not import it keep their ordinary build path.

## Reconciliation before publication

Pending candidate corrects the preliminary audit's native-only reference,
adds SKILL links and gives its `fetch-user` example explicit async authority
and a supported precondition. CC reports both compilers exercised that
literal. Those source observations do not substitute for the separate S04
independent disposition. Final source examples/guides/SKILL, actual optional
package, no-use control and final native/public JSON handoff must pass FH-01/02.
Accepted Book pins remain `755ac9f7` (macros), `181c5c00` (named options),
`c2892be7` (await-only BA-01); BF-01–03 and final Book pin remain unresolved.
No release merge, registry publication or Book deployment follows from this
draft. Preserve human source-shape review and Project07 research owners.

Evidence: [preliminary impact](../../artifacts/preliminary-api-impact.md),
[pending S04 CC proof](../../../arc03-named-options-fs/slice04-write-file-and-composition/artifacts/composed-write-results.md),
[accepted read review](../../../arc03-named-options-fs/slice03-read-file/cdc-verification.md),
[accepted await Book review](../../slice03-filesystem-book/cdc-await-only-verification.md).
