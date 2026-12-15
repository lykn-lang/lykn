# First native owner and case checkpoint

The first NO-03 increment gives local declarations typed identities and
uses them in the existing native analyzer and declaration emitter. Source
occurrence queries, alias semantics, forward references, field type
resolution and nested reconstruction remain subsequent S08 work.

## What the current source establishes

- `analysis::analyze` receives classified, post-expansion forms. Its
  first loop uses `SurfaceForm::collect` to register bare and direct
  inline-exported Type forms, while prelude metadata is inserted separately.
  `AnalyzedUnit` privately owns original forms and the legacy
  `TypeRegistry`. Native check, compile, DTS and dist consume that analysis.
- `TypeRegistry::register_type` indexes owners and constructors by raw
  spelling. Repeating the exact owner name with disjoint cases can overwrite
  one definition while leaving old case entries pointing to that name.
  The released binary compiled `(type Packet First) (type Packet Second)`
  and printed `["First","Second"]`. The same spelling provides no unique
  owner key. It will be a native semantic error at the later declaration.
- The released CLI already rejects distinct spellings that collide at
  JavaScript owner or case names in the tested bare examples
  `lower-case`/`lowerCase` and `Red-blue`/`RedBlue`. Direct classified
  Rust input can bypass that CLI binding check. The typed declaration
  table checks its own uniqueness and keeps the original source spans.
- `emit_dts_module` walks the analyzed forms and handles direct and
  inline-exported Type forms in separate arms. This is a production
  consumer for the new table. `DeconPattern` and exhaustiveness still
  use the existing flat registry projection in this checkpoint.

The [released CLI baseline packet](native-owner-case-baseline.tar.gz)
contains the three collision sources and their compile/runtime receipts.
Its SHA-256 is
`6460449a6b1e9625081b12f302f4ca418b8e4bf17b63f5a36537fed643056f3d`.

## Design

Use the accepted [qualified ADT contract](../../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
and [native unit design](../../slice03-local-qualified-nominal-core/artifacts/b2b-owner-unit-preparation.md).
An anonymous unit has a fresh, private Rust allocation whose identity
uses `Arc::ptr_eq`. A private owner reference contains that module
identity and a `DeclarationId` derived from the existing
`to_js_identifier` normalization of the owner name. A case reference
contains its owner and a separately typed normalized case key. The module
identity has no path or source-text component. The raw spelling, declaration
order, and spans originate in the unit's AST.

Keep a single private local-declaration table in `AnalyzedUnit`. It owns
keys and indices into the unit's forms and constructor lists. It does not
clone the AST or duplicate field metadata. Index source ordinals only as
locators. Check module/domain identity before resolving any foreign
handle. Keep resolution tied to the unit's own forms. Ordinary source
bindings and future lexical queries continue to use exact spelling.

The first analysis pass recognizes only a bare Type or the Type inside one
direct inline Export. Validate normalized owner uniqueness across these
declarations and normalized case uniqueness within each owner. Duplicate
exact keys count as collisions. Report errors at the later source name
span and do not publish a partial invalid declaration. A separate owner
can contain the same case key in the private table. The current flat
registry still rejects duplicate short constructor bindings across owners.
Prelude Option and Result remain registry metadata with no local owner
references. Preserve raw field metadata and existing flat JS emission.

Project the existing registry definition and constructors from these
typed references during analysis. Keep existing legacy diagnostics and
scope effects for valid declarations. In DTS, take the declaration through
a private `AnalyzedUnit::declared_type_at` by source ordinal before other
dispatch. Bare aliases stay local and only named bare constructors export.
Inline type aliases and all their constructors export in their original
order. Keep the unit's public pairing API and raw kernel contract.

The exact owner/case table supports only the native default anonymous unit
at this checkpoint. Named module IDs, package interface graphs and
cross-module resolution retain their later scope. Keep the previously
reproduced fielded macro transport failure as a separate open witness.

## Discriminating checks

- Analyze two independent units from identical classified declarations.
  A same-unit cloned handle resolves its original declaration and case.
  The corresponding handles from the other unit compare unequal and
  fail resolution in either direction. Repeat after a failed analysis.
- Check that distinct owners distinguish equal short case names at the
  typed-table boundary, while the real flat registry still rejects an
  attempt to activate both short bindings in one compiled native unit.
- Exercise exact duplicate names and normalized collisions on actual
  classified and CLI routes that admit the input far enough to reach the
  changed phase. Check the later owner/case span and diagnostic. No stable
  owner is constructed for the inline duplicate, a quoted type, or prelude.
- Exercise checked and stripped native JS, kernel JSON, and output with
  declared types. Compare unaffected flat declaration output and real
  runtime values with the accepted baseline. Verify actual native check,
  compile with declarations, flat exhaustive matching and a macro-produced
  zero-field inline export. Preserve old duplicate short constructor and
  prelude-shadowing controls.

A Rust compiler scratch proof confirms an external struct-update attempt
from a genuine analyzed unit can fail with only E0451 after adding the
private table field. Make the actual Rustdoc use that failure oracle.
