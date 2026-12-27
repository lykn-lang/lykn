# Which part of composition ships?

[Local contract](../../slice02-local-owner-selection/artifacts/local-contract.md) · [Module contract](../../slice03-imported-owner-selection/artifacts/module-contract.md) · [Release](../../release-87359a59.md)

Review boundary on 2026-12-27. Compare the forwarding change ac262de0,
local selection 9bfb6d09 and imported selection 87359a59. The interleaved
Arc22 grammar change has its [own review](../../../arc22-required-constructors/closing-report.md).
The findings here refer to the development branch release/0.6.x.

## User and host boundaries

| Caller | What changes |
| --- | --- |
| Lykn author | The literal named import from `@lykn/fp` selects binary prefix operations. Choose a subset or an alias. Earlier expressions and nearer bindings retain their meanings. A selected operation with insufficient proof diagnoses the call. Keep unselected shifts and assignments. The intrinsic itself cannot escape as an ordinary function. |
| Library owner | Put `:implements ((>>= and-then))` on the type with its required constructors. A checked implementation fixes the owner and all but one argument. The changing argument need not be first. Derive `>=>` from that operation. Neither algebraic laws nor exception handling are inferred. |
| Consumer | Use `>>>` for whole outputs and `>>=` with a value. Save two contextual stages with `>=>`. For imported use, import the owner and its actual checked operation. The compiler can follow proved aliases and re-exports. It cannot reconstruct a checked mapping from a JavaScript name or a copied product. |
| CLI and module hosts | Existing native resolved manifests and opt-in Public and browser modules accept the proved binding. Default local compilation still handles local examples. No new CLI switches, host entry points or package manifests. No implicit loader. Native declaration files and Public interface data have distinct contracts. |
| Rust clients | `lykn_lang::ast::surface::SurfaceForm::Type` gains `implements: Vec<(String, SExpr)>`. Source-breaking for direct constructors and exhaustive field patterns. Supply an empty vector for an unmapped declaration or match with `..`. `ast::sexpr::NameRes` adds `IntrinsicBind`, `IntrinsicKleisli` and `IntrinsicForward` behind its existing non-exhaustive boundary. Inspectors should preserve these distinctions. |
| Compiler maintainers | `fp`, the intrinsic identity and the call table in `AnalyzedUnit` are private. JS helpers `extractFpImports` and `importedMappings` are internal module exports outside the public package export map. No new public wire schema or ambient instance registry. A stable callback forwarded into another checked call now retains its parameter evidence. |

Compare `crates/lykn-lang/src/{ast/surface.rs,ast/sexpr.rs,lib.rs,fp.rs,analysis/mod.rs}`
and `packages/lang/{deno.json,fp-import.js,modules.js,checked-imports.js}` at 87359a59.
Review the examples, Guide 06, skill and Book with the new syntax.
The ordinary implementation still has library cost. There is no new
library here to publish, install, shake or test in a fresh package dist.

## Compiler and application cost

Pinned Deno 2.7.7 reports 117,923 gzip bytes for the [Arc22 baseline](../../../arc22-required-constructors/release-d0ef1e3d.md),
121,048 for [local selection](../../release-9bfb6d09.md) and 121,410
for the imported work. The respective increments are 3,125 and 362.
Remaining budget is 1,470 bytes. These are browser compiler figures.

For a consumer, compare the release packet's `probe/data` outputs.
Every number below is raw bytes of emitted main.js. No bundling or
minification. Each unused pair compares byte-identically on every route.

| Consumer pair | Native | Stripped | Public | Browser |
| --- | ---: | ---: | ---: | ---: |
| Owner only, with and without unused operators | 1,316 | 1,118 | 1,066 | 1,066 |
| Owner plus operation, with and without unused operators | 1,325 | 1,127 | 1,075 | 1,075 |
| Direct and-then, also using saved composition | 4,690 | 3,131 | 4,364 | 4,364 |
| Selected bind, same saved composition | 4,709 | 3,150 | 4,376 | 4,376 |

The last pair differs in the identifier at one call to an already
captured function, adding 19 or 12 bytes. Neither figure estimates the
cost of all composition. An explicit operation import remains an
ordinary import. Unused operators add zero bytes here. Producer mapping
erasure and actual native declarations were compared independently.
See `cost/bytes.log` and `cost/diff.log` in the [lead trial](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/lead-trial.tar.gz).
