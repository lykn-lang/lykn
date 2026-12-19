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

Proposed first API:

- read-file: required :path expression, static :format :text/:bytes
  (default :text), static :mode :sync/:async (default :async).
- write-file: required :path and :data expressions, the same
  format/mode choices, and a static creation/replacement choice
  whose exact spelling/default must follow accepted Deno file
  behavior and the AT-01 investigation. Explicitly demonstrate
  both creation and replacement with distinct physical files.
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
operand. Write may need a hygienic scoped let staging of operands
when data appears before path; use existing gensym and scoped-let
lowering rather than reorder observable effects. If order already
matches host argument order, emit the direct call. Retain exact
lazy, error/throw and await behavior for argument expressions.
Do not blindly synthesize a new function with changed control-flow
or Promise identity. Prove actual emitted source and effects on
both backends before claiming correctness.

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
