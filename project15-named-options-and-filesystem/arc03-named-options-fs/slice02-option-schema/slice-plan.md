---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
slice: slice02-option-schema
status: closed
version: "1.3"
depends-on: [slice01-opt-in-companion-producer]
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

S02 needs the independently accepted S01 producer before activation.
The scratch schema and companion preflight already executed under
accepted Arc01; this pure parser and fixture expansion need no
filesystem await generation. Continue on the isolated producer task
branch while public Arc02 advances independently. Create real helper
package and fixture consumers, producer tests and documentation.
Demonstrate reusable schema construction, defaults, validation,
operation selection and source-order access on both actual backends
from staged outputs. Root owns Git, source lease and exact pins.
S03 requires linear composition of the independently accepted
producer/schema and both-backend Arc02 before fs public operations.

Activated at exact independently accepted producer source
`3bd322475ab881060020eeb11b3913c3fe7ec284` /
`d4cbd80f7f0fc469072ce08ccff82b32c8c5d4da`, published dedicated
producer branch. Luna 6 High CC owns isolated producer source lease,
Sol 6.1 High independent review follows. Main source remains
leased to public formal-origin CC.

CC proposed NS-01–03 done at exact
`e35321d0bb1eb852ae2c39bf0bc107a073829a39` /
`9c4d1b493f500841ac5ca1bb547e18e1459a373a`.
All 19 source hashes verified. See [CC evidence](artifacts/cc-results.md).
Independent review is queued; no main source composition inferred.
The original canonical log's final blank line is retained; the
authored whitespace gate excludes only that raw capture.

Independent functional review accepted NS01/02 and held NS03 only
for the uncreated fs path cited in the committed guide.
[Correction01](cc-prompt-correction01.md) is documentation only,
with exact committed full gate required before closure.

Guide-only correction frozen at `5af89fb9c8992387bec22dce57b3f70981d519ea`
/ `8494919c565857d0aecac9c05b8d0f04c1605399`.
CC runs the exact committed gate before independent review.

Independent correction accepted NS01–03 and exact task branch
published. See [closing report](closing-report.md).
Both raw correction canonical logs retain their final blank
line; authored whitespace check excludes just those two captures.
