# Final public API and guidance impact

Final verified source
`746202caef35ea18e27a3a20d7bff6b9fd4a3076` /
`1ea5e5d37acf1850eea0f635d53ab8d52c078952`. Actual read/write
implementation accepted at `77db2b42`; final source commit adds
README and draft release-note migration guidance. Compare original
published release baseline `44630d6c`.

| Surface | Delivered change | Migration or documentation |
| --- | --- | --- |
| Rust macro representation | `CompiledMacro::js_body` becomes `implementation: MacroImplementation` with `Lykn(String)` and `Surface(SurfaceModuleId)`. `MacroEnv` remains a map alias. | Construct/access the corresponding implementation variant. |
| Rust Deno-backed macro evaluator | `allocate_surface_module`, `bind_surface_macros`; `load_surface_macros` and `eval_surface_macro` require owning evaluator/module handle. | Retain the opaque `SurfaceModuleId` for the owning module and evaluator lifetime. |
| Rust classifier | Add public `validate_await_context(&[SExpr]) -> Vec<Diagnostic>`. | Use expanded, resolved Source input. Native shared preparation invokes it. |
| Public JS package entry | Existing primary entry signatures `read`, `expand`, `expandExpr`, `compile`, `compileExpr`, `lykn` remain unchanged. | Existing Source entry points now enforce expanded lexical suspension; low-level writer admission remains its documented route. |
| Lykn macro imports | Portable explicit export set, canonical `alias` and compatible `as`; imported surface companions preserve module closure/private helpers. | Source guide00 and Book module/macro lessons. Native legacy no-explicit-export behavior preserved. |
| Lykn suspension | Module and actual async callable body authority; sync callable, direct formal and class-field restrictions, effective macro call-site context and ordinary method authority. | Guide00/03/07/11, SKILL and Book async/generator/macro examples; source examples and diagnostic oracles. |
| Optional compile-time packages | `@lykn/named-options` exports `required`, `choice`, `parse-options`; `@lykn/fs` exports read-file, write-file. | Guides18/19, SKILL and source examples; explicit local producer and staged macro import. Private schema ADT and source-role mechanisms remain implementation details. |

The `lib/companion-producer/produce.lykn` opt-in command requires
compiler and standalone native esbuild paths, hashes and source
identities, platform and selected manifest. It uses actual staged
compiler and package artifacts with source snapshot provenance,
notice closure and single cooperating producer contract. It does
not change existing normal compiler build requirements. Application
code generated from fs macros has ordinary Deno I/O calls and no
runtime parser/companion import. Version 0.0.0 local source packages;
no registry release.

All relevant authoring-guide and SKILL findings were addressed in
source: [filesystem guide](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/docs/guides/19-filesystem-macros.md),
[named-option guide](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/docs/guides/18-named-options.md),
[SKILL](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/skills/lykn/SKILL.md),
[README](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/README.md)
and [draft release notes](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/release-notes-0.6.0.md).
The source/API independent review verifies the actual current
declarations, docs, exact source diff and current-provenance real
JSON workflow; [receipt](cdc-source-api-verification.md).
The historical preliminary inventory and proposed migration draft
remain in artifacts as design provenance.

Final Book `33abd0697ae2aba797a30240b2accbb018ab1ee6` /
`d633af445d756a89134210fcd94f3851e5279fc0` includes changed
parameter/macro/module/await/generator/error/JSON/filesystem lessons,
with independent native/public literal execution, full fence
484/0 (29 skipped), 15 tool checks, actual HTML/EPUB renders.
See [Book closure](../slice03-filesystem-book/closing-report.md).

The separate Project03 prior writer, quote/macro-result and native
typed-formal diagnostic observations remain open in their owning
register. No new YAML library or release/Book main integration
is inferred.
