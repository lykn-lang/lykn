# Slice 13 release preflight

2026-12-17. Compiler `89b1ad72f16d4d7a0e18a15e3bc55c9924ff862b`,
Book `56ccd982b6496b936205dbc4351da780d147253c`, and published planning
`79af01bfda3fe612a85f8adf4480bc94e0ca93f6` were verified against the
remote refs. The real release binary SHA-256 was
`925f55c90433ab7967df8be4c8521ee173029868a98ac41b52cfde4646b1d1e9`.
Runs used Deno 2.9.6 on macOS arm64. The CLI browser IIFE was built from
the exact Git archive using Deno 2.7.7.
The exact built browser IIFE SHA-256 was
`5df8c211bc0deb703d7259116f0e246a67490d8621637b5162aa147c60714dac`.
Source and Book worktrees were clean at the end. Scratch and logs are at
`/private/tmp/lykn-s13-preflight.FY8R369C`. No Python was used.

## Measured release behavior

| Control | Observed on the release |
| --- | --- |
| Compile the same two-owner producer | Native checked, native stripped, Public Source, the configured browser compiler ESM, the maintained JS writer of native kernel JSON, and the actual CLI-built browser IIFE all produced executable ESM. All six retained `UniqueUnusedCase` and emitted neither `PURE__` nor a source purity hint. Each logged `module-effect`, then `argument-effect`. |
| Select only `ready` from the native output and bundle | Actual esbuild 0.27.4, ESM, minify and tree shaking. The 1,521-byte bundle retained `UniqueUnusedCase`. Its output exactly matched the unbundled consumer, with `module-effect`, `argument-effect`, then `consumer-result`. Metafile contribution was 1,505 bytes for the producer and 15 for the entry. These are the control's emitted application bytes. |
| Forward qualifier TDZ | Actual native checked emission threw `ReferenceError: Cannot access 'Later' before initialization` with empty stdout. It did not evaluate the argument logger. |
| Checked and stripped selected getter effects | The existing D06 named-guard witness ran against the release. Checked output was `bind initializer,field,body`, `return initializer,field`, `caught true initializer,throwing`. Stripped output was `bind initializer,body`, `return initializer`, `passed initializer`. |
| Local `Symbol` and `Object` shadowing | The native shadowed producer ran as an actual ESM module. It uses the compiler-generated `data:` import for approved host intrinsics and preserves the local values in its exported status. |
| Native kernel JSON shape | The baseline probe serialized as lists, atoms and literals. The observed keys were `type`, `value` and `values`. The maintained Public writer read that exact JSON and ran the result. |

This is one unmodified release observation for a real application bundle.
The frozen Arc06 comparison remains at its separate approval gate.
The IIFE check ran the actual compile-to-ESM API in Deno. DOM and HTTP
are separate populations. The first scratch browser export omitted
workspace library configs. Re-exporting the exact `lib/` tree
completed the existing recipe. A supplemental contributor Node run
is outside the reported Lykn and Deno evidence.
The published compiler budget check measured 85,899 gzip bytes on Linux.
[Release CI job](https://github.com/lykn-lang/lykn/actions/runs/50229853750/job/154917046828).

## Source paths that constrain the plan

- Native association comes from the private `AnalyzedUnit` and active
  declaration ordinal before `emit_active_local_type` in
  `crates/lykn-lang/src/emitter/forms.rs`. The legacy flat emitter is
  a separate path. `emitter/mod.rs` rewrites names and lowers owned host
  references after the initial production. `codegen/host_references.rs`
  prepends local intrinsic aliases or a fixed data-module import.
  A public `SExpr::List` exposes mutable structural input; copying a
  callee would not establish provenance for the rest of a call.
- In Public, `packages/lang/classifier.js::emitNominalNamespace`
  prepares an owner token and namespace. The sealed
  `surface-type-context.js::activateQualifiedDeclarations` selects the
  actual owner, and `expander-core.js` rewrites the result and lowers
  host references before the real writer. The ordinary
  `packages/lang/compiler.js::compile` accepts a public kernel tree
  and uses astring. Source-browser ESM and the bundled browser adapter
  are both real routes. The bundled route uses the browser pass-0
  adapter and the small host-invocation adapter.
- Native `emitter/json.rs` lowers host references and emits public
  structural JSON. The macro protocol and format/reparse similarly
  work with structural syntax. A plain serialized attribute cannot
  distinguish compiler-owned authorization from caller input. The
  trust decision belongs to the producer and writer together.
- `docs/host-contract.md` protects selected exact writes and documents
  scope-correct capture. It explicitly leaves dynamic aliases and
  foreign mutation outside that protection. The initialization graph
  includes eager support reads as well as the namespace expression.
  Retained factory calls and match guards can read the same support.
  A call-site hint alone cannot establish elimination of that graph.
- Chapter 33 §4 already distinguishes Source analysis, kernel emission
  and writing. Its `type` bullet currently summarizes the classic
  constructor path. Chapter 16 §6 already teaches the promoted
  `(exports (type Outcome))` and adjacent declarations. They give the
  reader the two perspectives needed for the paired lesson.

## Reproduction inputs

Save the two snippets below as `producer.lykn` and `consumer.lykn`.
Compile with the release binary, using `--strip-assertions` and
`--kernel-json` for the corresponding extra outputs. With the
promoted project's import map, run the real
`lang/mod.js::lykn`, `lang/compiler.js::compile` on parsed native
JSON, and `browser/compiler.js::compileLykn` on the same source.
Build the real browser IIFE with `lykn build --browser` from the
complete Git workspace and call its `lykn.compile` in Deno. Run
each compiled module with Deno. Run esbuild 0.27.4 on `consumer.mjs`
with `bundle: true`, `format: "esm"`, `treeShaking: true`,
`minify: true`, and `metafile: true`. Execute the output and compare
it with the unbundled consumer. These are native CLI, Public and
esbuild operations, with no substituted compiler or runtime.

```lisp
(type Spare UniqueUnusedCase)
(type Outcome Empty (Accepted :number value))
(exports (type Spare) (type Outcome) ready)

(func announce :args () :returns :number
  :body (console:log "argument-effect") 7)

(console:log "module-effect")
(bind ignored (Outcome:Accepted (announce)))
(bind ready "consumer-result")
```

```lisp
(import "./producer.mjs" (ready))
(console:log ready)
```

The qualifier control is the forward-alias example in the
[accepted runtime contract](../../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md#runtime-representation-match-guards-and-mutation).
The checked and stripped getter control comes from the
[D06 named-guard witness](../../slice11-local-qualified-nominal-activation/artifacts/witnesses/d06-named-guards/named-order.lykn).
The shadowing control declared a public `Shadowed` owner with a
zero-field case and exported a status array containing the module's
own `Symbol` and `Object` bindings. Execute its native ESM and
inspect the generated named `data:` import.
