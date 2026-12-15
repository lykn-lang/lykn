# Native lexical lookup for declaration fields

Published baseline `345cdfcd30edd6e26a16e7713780d64ab6df9433`,
tree `f01fa4529faa36518a67c2f7090d8964a6860176`. This increment captures
top-level native owner lookup where a real consumer can already use it:
named annotations on fields of direct type declarations. Native DTS
renders a captured owner as the type declaration's name in both the tagged
union field and exported constructor parameter. Runtime lowering stays on
the existing flat native contract. Qualified expressions, patterns, function
headers, nested scopes and final named field type semantics are later work.

## Source and baseline

`compile::prepare_source` and the native dist path already expand once,
resolve the source forms, classify them and invoke `analysis::analyze`.
The classified vector preserves source order, and `Bind` and `BindGroup`
retain pattern, initializer and optional type annotation. The preceding
accepted `LocalTypes` table owns typed local owners and cases and locates
their actual analyzed Type and direct Export(Type) forms.

The source owner's analyzed declaration, not its emitted JavaScript spelling,
is the source of a name returned to DTS. In the current emitter,
`lykn_type_to_ts` maps built-in keywords and otherwise copies a name.
Consequently, these actual baseline fixtures compile, but the first two
refer to an alias with no corresponding TypeScript type declaration:

| Baseline fixture | Observed constructor field/parameter spelling |
| --- | --- |
| `(type Label Missing)` followed by `(bind Alias Label)` and a field of type `:Alias` | `Alias` |
| `(bind Direct Label Chain Direct)` followed by a field of type `:Chain` and the later type `Label` | `Chain` |
| Alias initializer reads a later ordinary alias | Original name `Never` |
| Earlier ordinary `Label` value precedes the initializer and later type | Original name `Alias` |
| Two field sites before and after a later ordinary binding of lowercase `alias` | Original name `alias` in both sites |
| Member, bracket-index and computed initializers | Original names `member`, `index` and `dynamic` |

The checked baseline binary SHA-256 was
`c835adeb55be01947fc2b5f866be99862944f22f0f3022ad2313d3de431ddcfa`.
The [baseline archive](native-lexical-field-baseline.tar.gz) includes the
sources and receipts at SHA-256
`95bb91ac7e0f5d3beb7ed5cfdaead83f5323ec35a129b2ae5735f07b55ad2629`.
These prospective namespace alias specimens exercise compile and DTS
artifacts. The separate ordinary-object controls are suitable for
execution on the current flat runtime.

## Lexical model

1. In the first type collection pass,
   build a temporary exact-source-name map from the established local
   Type and direct Export(Type) entries. The map refers to the existing
   unit-owned `OwnerRef` values. This is the only forward lookup source.
   Prelude metadata does not enter it. No new AST, second macro pass or
   source span identity is needed. Consume this map in the existing
   second analysis pass. Only the completed successful unit retains
   resolved field facts.
2. Walk the classified top-level forms in source order with one visible
   map. A visible entry is either its captured owner or an ordinary
   binding. Look up an exact spelling at the current frontier. An
   ordinary entry blocks the forward map. An absent entry may use the
   earlier collected exact owner table. Earlier successful alias
   captures are reusable, even if their underlying owner is declared
   later. A later alias is never a fallback candidate.
3. A scalar direct Source `Bind` with a single atom initializer resolving
   to an owner records that owner on its scalar binding. The initializer
   must be a plain identifier, excluding member and index spellings
   containing `:`, `.`, `[` or `]`. Other initializer shapes add
   ordinary bindings.
   Process a classified `BindGroup` pair by pair, adding each binding
   after reading its initializer. The same alias rule applies to a
   direct inline export of a Bind or BindGroup. Reuse
   `binding_names_in_pattern` for all other bind leaves and exclude
   discards. Ordinary top-level function, generator and named class
   definitions block their exact names. Actual Export/Async wrappers only
   project the classified declaration they expose. Async or raw kernel
   declarations can introduce ordinary names but do not produce aliases
   in this tranche. For `KernelPassthrough`, use
   `resolver::enclosing_declaration_sites` on the already resolved raw
   form with the incoming exact visible names. A shared predicate overload
   can let this query use the existing exact-name map without cloning the
   scope per form. Reuse the helper's import, kernel
   binding, label and wrapper distinctions. A classified call never
   introduces declarations just because of its spelling. Do not traverse
   raw bodies or descend into a scoped `do` to collect siblings.
4. When visiting a registered type declaration, resolve its constructor
   field annotations against that frontier before introducing its owner
   for later siblings. Built-in annotations bypass owner lookup using
   the same keyword recognition consumed by DTS. Unshadowed annotations can resolve to the same
   declaration or a later owner through the forward map. Short flat
   constructors are compatibility output and do not define owners or
   aliases in the new map. Keep only successful field captures in the
   immutable analyzed unit keyed by type form, case and field ordinals.
   These are structural locators in the paired unit's owned AST, not
   semantic identities. Return a target name through the validated
   `LocalTypes` owner identity, never from a different unit or by
   normalizing a query before lexical lookup.

## Declaration projection and verification

Use the existing native DTS built-in mapping as the first spelling
choice. When it has no built-in result, use the field's captured owner
declaration name. With no resolved target, keep the existing annotation
spelling, including ordinary/imported/type names handled by the existing
flat declaration output. The public low-level DTS helpers preserve their
current signatures and fallback. The lexical fact is a named-owner
candidate for the supported field consumer; full Builtin/Adt field typing
and alias/qualifier runtime reads remain later scope.

Prove changed tagged-union payload and constructor-argument DTS on the
first two baseline forms. Check raw fallback when an ordinary declaration,
a future alias, an import or a raw mutable value blocks owner lookup.
Exercise exact spellings, grouped sequencing, direct inline export and
an actually expanded macro-produced alias. Use an ordinary member/object
program for real runtime parity and compare JS and kernel JSON artifacts
for the lexical-only specimens. Preserve library-owned pairing, warnings,
use order and output files on unaffected routes. The published checkpoint's
fielded type macro limitation is a separate witness; alias macro tests
should emit a direct bind, without transporting fielded Type syntax.
