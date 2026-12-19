---
project: project15-named-options-and-filesystem
arc: arc02-await-context-validation
status: closed
version: "1.3"
planned-release: unassigned
depends-on: [arc01-macro-import-parity]
---

# Await context validation

The original check accepted an ordinary typed function with
`(await (Deno:read-text-file path))`. Native and Public emitted
await inside a non-async function; Deno rejected the generated
program. The same outcome occurred with macro-produced await.
The asserted contract is lexical: module top-level ESM and an
async function/body permit await; ordinary synchronous nested
functions do not inherit async authority merely by nesting or
macro origin. A value/statement region introduced by compiler
lowering must preserve the actual enclosing execution context.
The current source must be inspected and its complete admitted
callable and kernel/fragment shapes classified before changing
validation. Class method/default-parameter/control-flow policy
follows the actual existing language and JS semantics; check
both accepted and rejected shapes. A raw AST/kernel route may
have a separately specified admission boundary. Avoid false positives
from quoted data, static keys, or shadowed names; preserve the one
macro-expansion pass and original source diagnostics. No implied
async inference or automatic changes to function signatures.

| Candidate slice | Outcome |
| --- | --- |
| [S01 native context repair](slice01-native-await-authority/slice-plan.md) | Establish lexical validation in the shared native semantic preparation used by check, compile and assertion-stripped output. Probe direct/macro, top-level, nested async/sync, generator/default and prior scoped-let/try completion controls. Prepared pending Arc01 acceptance. |
| [S02 public formal origin](slice02-public-await-authority/slice-plan.md) | Establish source formal-occurrence transport and per-clause binding visibility through early lowering; resolve observed bound-call timeouts and same/other-clause behavior without prematurely enabling await policy. |
| [S03 public enforcement and composition](slice03-public-await-enforcement/slice-plan.md) | Apply matching policy to actual public Source/browser/compiler entry points, kernel and fragment dispositions; carry all original public parity rows and independently replay native composition. Update guides and Book impact record. |

Open detailed prompts against the accepted Arc01 source. If evidence
shows the current prepared role model supports one bounded cross-backend
delivery, consolidate with an explicit plan record. Do not claim
production fs support from this compiler repair alone.

Pre-implementation public research (104 observations, eight watchdog
timeouts) demonstrates source formal binding visibility and provenance
need a prior independently testable checkpoint. Split the originally
planned public S02 before activation. The three original PA criteria
remain open in S03; S02 carries only its formal-origin prerequisite.
The full public/browser native composition and project gates remain.

During S02 CC activation, two timeout fixtures were shown to contain
unmatched closing delimiters. Eight corresponding balanced
counterpart routes still failed the exact baseline async-wrapper
dispatch, and candidate repairs print 8. The formal-origin scope is
supported by the corrected valid inputs; reader nontermination is
recorded as a separate historical observation.

Deliver corresponding runnable surface examples and guide/SKILL
clarifications for the diagnosed lexical boundary, including positive
async and synchronous controls. Arc04 owns the thorough Book census
and necessary paired lesson corrections using the accepted compiler.

The [independent preflight](artifacts/preflight.md) on the prior
release reproduced nine source cases on both compiler paths. It
identifies the native shared preparation insertion point, the
public formal staging boundary and the historical default-await
admission test requiring an intentional negative-oracle update.
Refresh those findings on the accepted Arc01 checkpoint before
implementation.

Arc01 has now independently closed at `ee3ee6e4`. Activate
[native S01](slice01-native-await-authority/slice-plan.md) from this
exact source with the same Autonomous Mode settings. Retain S02
public/browser parity, original project and Book gates.

Native S01 independently closed at `adfd8747`, satisfying AW-01.
Activate [S02](slice02-public-await-authority/slice-plan.md) from
this exact source with the prepared formal-origin prompt.
The [S03](slice03-public-await-enforcement/slice-plan.md) enforcement
and composition remains required for AW-02/AW-03 and FS-02.

S02 formal-origin closed at `8c669908` with independent
PO-01–03 acceptance and published task branch. Activate S03
from that exact pin. All original PA rows remain open.

S03 independently accepted at `ff3617b8`, closing all AW rows.
See [Arc02 closing report](closing-report.md). Actual library
composition in Arc03 and Book lesson follow-through remain open.
