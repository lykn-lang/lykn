---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
slice: slice02-option-schema
status: planned
version: "1.0"
depends-on: [slice01-opt-in-companion-producer, arc02-await-context-validation]
---

# Reusable named-option schema

Implement the generic pure-Lykn parser as a library in
`lang/lib/named-options`, with opted-in compile-time integration
through the independently accepted S01 producer. Freeze independent
positive/negative coverage for two real macro module consumers with
different schema choices, including the planned fs selectors and a
different small fixture dialect. The [schema preflight](../artifacts/schema-preflight.md)
demonstrates exact callback transport and the source/runtime error
boundary. The [selected design](../artifacts/named-option-design.md)
fixes required raw expressions, finite static literal selectors with
defaults, and expression-order retention. The shared helper's schema
is generic data, not a fixed enum of fs selections. Use private
Required/Choice ADT variants internally where actual typed support
permits; expose ordinary checked helper functions with appropriate
validated data so imported nominal ADT support is unnecessary.

The parser must receive actual raw AST keyword/value pairs, reject
odd counts, non-keyword or unknown/duplicate key, missing required
value, unadmitted static selector or dynamic expression in selector
role, and a shifted pair where a required value is itself a keyword
node. It never evaluates runtime expression ASTs during expansion or
reorders the retained expression occurrences. Preserve exact spelling
of keys and selectors. Contextual diagnostics identify operation and
offending option with actual available source location. No dependent
return types or universal language-level keyword argument semantics.

S02 needs the independently accepted S01 producer and composed
native/public Arc02 checkpoint before activation. Create real helper
package and actual fixture consumers, producer tests and documentation
for macro authors. Demonstrate reusable schema construction,
declarations/defaults, validation, operation-specific selection and
source-order access on both actual backends from staged outputs.
No fs public operation until S03. Root owns Git, source lease and
selection of exact accepted composed source.
