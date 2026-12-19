# Proposed named-option and compile-time package contract

Draft based on the original four-way fs macro proof, the accepted
Arc01 macro instance contract, and the Lykn-authored companion
and cross-package native esbuild preflights. Freeze actual source/
tool and schema decisions at Arc03 entry. This does not authorize
changes to ordinary application bundling in Project03.

## Semantics

The opt-in macro sees exact raw syntax keyword/value pairs. Its
operation schema declares required runtime expressions and finite
static selector choices with defaults. Unknown names, duplicate
names, malformed pairs, missing required inputs, and invalid or
dynamic selector values diagnose during expansion before any
host-call expression is produced. Exact Lykn spellings are
preserved. Do not interpret every ordinary call's keywords as
named arguments or silently change JavaScript interop.

Use a pure Lykn parser with closed internal ADT variants for the
schema roles where the current local qualified ADT implementation
supports them. Reuse ordinary checked typed function boundaries.
Macros obtain parsed selectors and raw path/data ASTs from the
shared helper. Cross-package source helper exports can be ordinary
functions that construct and consume the private schema family
inside its own module; client macro modules do not need to match
imported ADTs or assume unavailable imported-owner analysis.
Keep syntax-tree objects, selector strings and validation failure
reporting explicitly distinguished. Macro authoring diagnostics
are contextual errors at compilation, not runtime file errors.
Use one reusable parser for read and write; a separately authored
fixture companion should consume the same implementation.

Selected first API following the
[schema preflight](schema-preflight.md):

- read-file: required :path expression, static :format :text/:bytes
  (default :text), static :mode :sync/:async (default :async).
- write-file: required :path and :data expressions, the same
  format/mode choices, and :if-exists :replace/:error (default
  :replace). Replace creates an absent file or truncates an existing
  file using the host default. Error maps to createNew true.
  Explicitly demonstrate both creation and replacement with distinct
  physical files and exclusive creation refusal.
- :mode :async expands to explicit await in the current source
  execution region; :sync expands to the direct blocking call.
  The await validator diagnoses an illegal caller context.
  The macro never changes the caller signature or infers async
  from await placement. Direct Deno APIs remain available for
  first-class Promise composition. Read returns the chosen string
  or byte-array data; write returns the host completion value.
  Native error causes and permission requirements survive. Host
  validation and returned values must be tested; no unproven
  type-level dependent return inference or atomicity guarantee.

Named pairs may appear in any permitted order. Dynamic expression
operands execute once, in caller source order, even when the
underlying Deno argument order differs; selectors are static
and have no runtime evaluation. Read has only one dynamic
operand. The actual scratch macro demonstrated capture by the
gensym and sequential-let approach, retained in the preflight
packet. For data-before-path, emit a raw arrow immediately called
with the two original expressions as arguments; only its own formal
references appear in the arrow body, in the host's argument order.
Apply await to the whole invocation for async mode, leaving any
awaits in operand expressions at their original caller site. Natural
path-before-data order emits the direct host call. Both compilers
passed the collision, ordering, awaited-operand and throw controls.
The small generated function is confined to the reversed case.

The shared schema helper's choices must be schema data, so an
independently authored macro can declare a different finite set.
Required/Choice are the generic private role ADT variants; the
filesystem-specific selectors can be converted to a private closed
ADT in its own companion where useful. Do not put the six fs
selector names in a generic helper. Required expression ASTs and
the original key order remain available without evaluation.
Reject a keyword as the required expression itself to diagnose
shifted named pairs, as the prototype does.

The actual preflight emits lexical Deno interop and an intentionally
shadowed Deno receiver received the calls. Preserve and document
this same existing lexical interop contract unless further reviewed
source evidence supports a better unambiguous host-receiver shape.
The shared named-option mechanism grants no special protected-host
capability to authored macros.

## Compile-time package architecture

The companion preflight proved that a normal Lykn source file can
define typed functions and register two macro callbacks with
macroEnv:set; the existing builder emits the companion JS and
the macro-module dist stages its source entry and generated
companion. The cross-package proof used a pure shared source
helper and two companion sources, with the previously accepted
native esbuild 0.25.5 producing standalone IIFE scripts. The
public and native loaders then emitted only the 21-byte consumer
call. Neither parser nor companion becomes an application runtime
import. Deno bundle internally fetched an npm executable even with
--no-npm; it is outside the selected build dependency boundary.

Proposed reusable helper source home under lang/lib (a small
compile-time-only named-options helper) and FS macro module under
lang/lib/fs. Use explicit opt-in companion bundling of compiler-
generated scripts, with current native esbuild pin/provenance and
a clear tool availability contract. Existing runtime package and
ordinary macro build paths must not require this tool or acquire
network dependencies by default. Source-local development and
installed/staged consumers resolve a compiler-owned macro entry
and matching generated companion; no generated JS adjacent to
owned .lykn source. Prefer staging/bundling through the normal
build entry points over requiring a hand-written companion or
manual editing of generated output. Inspect existing source/
package/lock/config and native-tool path conventions before
selecting the exact configuration mechanism. Prove clean/dirty
build, helper change invalidation, failure/no-stale publication,
safe relative paths and portable relocated package. CI or
repository checks should exercise the opt-in proof with the
pinned tool, and ordinary no-library compiler/application
builds must retain their current tool requirements. No JSR
publishing or general application bundler redesign is in
this draft.

## Acceptance

Before implementation, freeze exact parser schemas and independent
positive/negative options, source order and host result/error
oracles, raw typed/ADT choices, actual compile-time helper sharing,
build/staging and no-import baselines. Source, guides, examples
and the Book must teach precisely what the implementation
can do, including actual macro import and permission flags.
Use pinned native/public compilers from accepted Arc02,
the real native tool, runnable fresh fixture and installed
consumers. Retain source and compiler outputs and exact command
receipts. If cross-package helper delivery needs a new opt-in
build slice, split it before changing the parser or package
contracts. Preserve any discovered language or tooling issue
with real ownership and do not absorb another project's general
builder/ADT work.
