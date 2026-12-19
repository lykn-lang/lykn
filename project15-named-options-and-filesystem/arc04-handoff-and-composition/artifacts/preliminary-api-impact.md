# Preliminary public API and authoring impact

2026-12-19 UTC; independent CDC. Read-only source comparison of release
`44630d6c93f9e0a162894435f075a72b386a495e` with accepted read-composition
`52172fdf65165026982496114717f4fe12dfa73d`. All source locators below refer
to the latter immutable ref. This is an impact inventory, not acceptance
of filesystem write, final Book composition, FH-01–03 or publication.
No source/Book/Git changes, builds or runtime probes were performed.

## Externally reachable Rust changes

`crates/lykn-lang/src/lib.rs:4,9` publicly exposes classifier and expander;
their public items cannot be described solely as private implementation.

| Locator | Source-observed impact |
| --- | --- |
| `expander/mod.rs:34–55` | `CompiledMacro::js_body: String` is replaced by `implementation: MacroImplementation`. New public `MacroImplementation::{Lykn(String), Surface(SurfaceModuleId)}` and opaque `SurfaceModuleId`; `MacroEnv` remains a public map alias. External struct construction/field access requires migration. |
| `expander/deno.rs:194–255` | New `allocate_surface_module` and `bind_surface_macros`; existing `eval_surface_macro` and `load_surface_macros` gain a module handle argument. Handles belong to one evaluator lifetime. External callers must allocate/bind/load/evaluate with the owning handle; no global same-name fallback. |
| `classifier/mod.rs:153–155` | New public `validate_await_context(&[SExpr]) -> Vec<Diagnostic>`; documented input is expanded, resolved Source. This is additive, not a general raw-AST validator contract. |

The module handle preserves the original callback and its private helper
closure when imported under aliases or beside same-name registrations.
Cache module representation remains unchanged apart from the compiled macro
value type. Pattern-role projections, `pub(crate)` binding paths, resolver
helpers and the private classifier implementation are internal. No new CLI
command/argument or default workspace native-bundler requirement was found.

## JavaScript entry and language behavior

`packages/lang/mod.js:4–24`, `packages/browser/compiler.js` and package
entry metadata have no diff: exported `read`, `expand`, `expandExpr`,
`compile`, `compileExpr`, `lykn` signatures remain intact. New helpers
exported by internal modules (`source-formal-origins.js`,
`source-execution.js`, binding helpers and prepared-unit inspection) are
not added to the package's primary export surface or an author annotation API.

- Macro imports: explicit exported macros are portable; other local/imported
  macros remain private in explicitly exporting modules. Native legacy
  non-explicit-export behavior remains intentionally distinct. Canonical
  `(alias original local)` and compatibility `(as original local)` require
  exact three-atom structure. Public ownership is in
  `macro-imports-deno.js:418–429,501–568`; native ownership is above.
  This adds no namespace syntax or browser filesystem import support.
- Await: expanded effective suspension uses lexical execution roles, including
  macro output at the call site; no automatic async conversion. Explicit
  async ordinary methods/callbacks have their own authority; synchronous
  constructors/accessors, formal initializers and fields cannot suspend.
  Public dispatch is `expander-core.js:2470,2528`, with error text in
  `source-execution.js:49–52`; native shared CLI integration is
  `crates/lykn-cli/src/validation.rs:12`. Strict bare-kernel admission keeps
  its diagnostic priority. Applicable browser/fragment/lax expansion behavior
  is covered by accepted Arc02 evidence; low-level raw `compile(read(...))`
  remains a writer route, not an await admission validator.
- Previously recorded quote, typed generator instrumentation, ungrouped
  native class-base output and native typed-formal role limitations remain
  separate from this policy; final release/handoff must not imply their repair.

## New optional author-facing packages

`lib/named-options/mod.lykn:6–10,108` exports `required`, `choice`,
`parse-options`. The latter returns `{values: Map, order: Array}` with
original Required AST nodes and literal Choice strings/defaults. Supplied
order is retained; evaluation/order/single evaluation of generated runtime
expressions remains the macro author's responsibility. Private `Role` is
not an exported schema-constructor ABI. Ordinary runtime calls gain no
keyword argument protocol.

`lib/fs/macros.lykn:1–25` currently registers only `read-file`: required
`:path`, `:format :text|:bytes` default `:text`, `:mode :sync|:async` default
`:async`; async emits explicit await. Lexical Deno permissions and host
errors remain applicable; emitted consumers import neither macro nor helper.
At this pin `@lykn/fs` is a locally staged macro package, not a published
registry promise. No write API/default is inferred from ongoing S04 work.

`lib/companion-producer/produce.lykn:148–227,297,365–411` is an explicit
10-argument opt-in producer, with selected root manifest, fixed @lykn/member
identity and canonical single companion entry, Apache-2.0 input contract,
used helper notice closure, legal comments retained, supplied tool provenance
and digests, fresh workspaces and current invalidation. Single cooperating
producer per source/output is documented. `fs-workspace.json` selects only
the helper and fs package; generated artifacts stay under target.

## Existing guidance and concrete reconciliation

Accepted source guidance already includes portable export/alias rules in
`docs/guides/00-lykn-surface-forms.md:1374–1441`, the producer contract and
command in `10-project-structure.md:580–671`, helper authoring/API/order in
`18-named-options.md:3–62`, and actual read import/staging/permission example
in `19-filesystem-macros.md:3–48` with `examples/surface/fs-read-file.lykn`.
Guide07 explicitly describes native and public lexical checking. Existing
macro-alias and await-context examples accompany the compiler changes.

Required final documentation reconciliation:

1. Surface reference `00-lykn-surface-forms.md:289–296` explicitly says the
   diagnostic currently applies only to native. This is stale after accepted
   public enforcement; reconcile with guide07 and preserve actual raw-route
   boundaries. `skills/lykn/SKILL.md:559–562` also needs public-path wording.
2. The pre-existing SKILL contract example `SKILL.md:548–551` defines an
   ordinary `func fetch-user` containing await. Its source contradicts the
   newly enforced policy. Give it explicit async authority and replay the
   corrected literal through the applicable compilers. This is a source-level
   finding here, not a newly executed negative receipt.
3. SKILL currently has no named-options/fs/companion guidance or links to
   guides18/19. Add concise discoverable opt-in authoring/staging guidance;
   retain the distinction from ordinary runtime options objects. Complete
   actual write API/options/order/error/permission examples only against its
   subsequently accepted implementation, and audit affected source examples.
4. `README.md` and draft `release-notes-0.6.0.md` are unchanged. Final handoff
   needs a public-facing impact/migration record for the Rust source break,
   export/alias and ownership behavior, stricter lexical await diagnostics,
   and optional helper/fs packages. Place it in the appropriate current
   release/handoff document; do not reinterpret the existing draft as new
   publication evidence or silently update an already-cut release history.

## Book and final composition obligations

Book macro teaching was accepted at `755ac9f7`; named-option teaching at
`181c5c00b4c4742d9bd3e7ce71611ad0dccc2332` (Ch7 parameters and Ch33 macros).
Await-only BA-01 is accepted at
`c2892be7d140c459be7f56eb08d5771e5716708e`, tree
`0714115aca36507397261b882b271e4feae8da02`: Ch17 async-await, Ch21 async
generators and Ch33 macros. The canonical independent records retain their
literal/native/public, fence, tooling and render evidence and limitations.
**BF-01–03 remain open**; these accepted lessons do not teach final fs/JSON.

FH-01 needs final exact source/Book pins, write/read composition, shipped
admission/no-runtime-import controls, ordinary no-use baseline, source-guide
and SKILL literal gates, and the above API reconciliation. FH-02 needs a
runnable Project07 AT-01 JSON example, import/producer/tool prerequisites,
permissions and failure paths, and explicit remaining JSON/YAML ownership.
FH-03 needs exact independent row dispositions, retrospective and actual
branch/source/Book/release publication status. Registry publication, Book
deployment and human source-review gates remain distinct. This audit adds
no acceptance claim beyond the referenced independent reviews.
