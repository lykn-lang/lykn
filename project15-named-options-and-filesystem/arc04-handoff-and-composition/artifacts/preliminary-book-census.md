# Preliminary Book census at 56ccd982

Read-only inspection of published Book main
56ccd982b6496b936205dbc4351da780d147253c (local Book main is older).
The separate Book repository remains the content home. Re-pin and
read complete relevant chapters in context before editing. This
preliminary census supplies design inputs, not Book acceptance.

| Read complete | Observed claims and initial disposition |
| --- | --- |
| src/part2/chapter7/6-parameters.md | Destructured typed options and defaults already taught; ordinary callers pass obj. Retain this and distinguish the forthcoming macro schema semantics. |
| src/part3/chapter16/2-import.md | Named/default/alias imports; explicit visibility motivates tree shaking. Teach explicit selected macro aliases alongside this, with no namespace wildcard. |
| src/part3/chapter16/3-export.md | Explicit surface exports, default and no export-all. Add precise macro export boundary or cross-reference. |
| src/part3/chapter16/5-alias-everywhere.md | Explicitly teaches alias as universal rename form. It motivated canonical macro import alias spelling, with as compatibility in Arc01 S01 iteration01. |
| src/part3/chapter17/3-async-await.md | Already says await belongs in async functions or ESM top level. Add actual lexical diagnostics, nested functions, macro-introduced await and formal-default rule after Arc02. |
| src/part3/chapter17/4-error-handling.md | Awaited errors and Result pattern; use the final FS API example only after contract verification; preserve qualified ADT evolution ownership. |
| src/part5/chapter25/2-json.md | Parse/stringify and expected failure; add or cross-link tested JSON file read/edit/write after Project15 package composition, retain Project07 deeper JSON library ownership. |
| src/part6/chapter28/3-file-system.md | Direct Deno text read/write; Node comparison is separate runtime policy. Add optional Lykn FS interface with actual named options, mode/format semantics and permission flags. Verify permission error naming at exact Deno version before correcting text. |
| src/part7/chapter33/3-macros.md | Pass0 imported macros, pass1/pass2 descriptions differ from actual local registration and fixed-point recursive walk; review architecture and correct only supported claims. Add module export/import alias and compile-time selection example. |

Full follow-through also reads the adjacent chapter openings/closings,
Chapter15 destructuring, Chapter14 interop, Chapter16 §6 module design,
Chapter17 promise/combinator/event-loop material, Chapter28 environment,
Chapter30 CLI and project structure, Chapter33 architecture/classifier/
three phases/parallel compiler, Chapter34 errors and package/build
chapters where actual public invocation changes. Produce exact source
and fence census with edits, execution and independent review upon
accepted compiler/package pins.
