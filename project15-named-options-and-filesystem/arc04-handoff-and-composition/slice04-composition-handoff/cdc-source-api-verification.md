# Independent final source/API documentation component

**Source/API documentation component ACCEPT**, exact source
`746202caef35ea18e27a3a20d7bff6b9fd4a3076`, tree
`1ea5e5d37acf1850eea0f635d53ab8d52c078952`, branch
`codex/named-options-fs`, worktree `lang/.worktrees/named-options-fs`.
Assigned independent Sol 6.1 High CDC, 2026-12-19. No blocking finding.
**FH-01–03 remain OPEN** pending final Book acceptance and actual handoff.
This is not whole-project acceptance, release integration or publication.

## Exact scope and API assessment

Only README.md and the explicitly draft release-notes-0.6.0.md differ from
accepted `77db2b42`, adding 59 lines. All implementation, compiler, package,
tool, source example, guide and SKILL paths are unchanged. Both declared doc
hashes and all CC final receipt hashes verify. Exact HEAD/tree and clean tracked
status were checked before and after review; Git whitespace check passes.
No source/Git edits or external publication were performed.

The public Rust migration text was checked against actual declarations:

- `lykn_lang` publicly exposes `expander` and `classifier`; `expander::deno`
  and `DenoSubprocess` are public. This is a real source API change.
- `CompiledMacro` has public name and implementation fields; the old js_body
  field is replaced by `MacroImplementation::{Lykn(String), Surface(SurfaceModuleId)}`.
  `MacroEnv` remains the HashMap alias. The named construction/matching migration
  is accurate.
- `SurfaceModuleId` is public with a private numeric field. Allocation is on
  the owning evaluator; bind/load/eval signatures now take that handle. The
  notes correctly require keeping it with its original module/evaluator lifetime
  rather than constructing an integer or serializing an assumed identity.
- `classifier::validate_await_context(&[SExpr]) -> Vec<Diagnostic>` is additive
  and documented for expanded, resolved Source. CLI shared source preparation
  invokes it; raw emission alone does not validate authority. Public JavaScript
  primary entry signatures remain unchanged.

README and draft notes accurately describe portable explicit exports,
canonical alias/compatible as, callback ownership/private helpers, native legacy
compatibility and strict lexical await/for-await-of authority, including macro
output at its caller. Raw-writer limits are stated in the notes. Actual optional
source packages are locally versioned 0.0.0 and unpublished. The producer route
adds no ordinary-workspace Node/npm installation step or runtime schema helper;
the existing compiler's dependencies are not represented as absent.

The original draft/publication disclaimer is preserved. No newly cut release,
registry availability or Book deployment is inferred. Existing unrelated draft
claims were not silently refreshed. Relevant guide00/SKILL native/public wording,
explicit async fetch-user and opt-in guide links were inspected again and are
byte-identical to independently accepted/tested S04. No outstanding relevant
source-guide contradiction was found within this bounded component.

## Independently executed current gates

Committed `CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` exits **0**:
native suites/build/lint pass, **1818 Lykn/Deno tests / 121 steps**, **491 docs**,
zero failures. Separate actual cited-path gate exits 0: 66 documents and
601 historical census citations. Rebuilt `bin/lykn` equals the supplied
`/private/tmp/p15-api-7462-bin/lykn` hash:
`336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`.

A newly authored Lykn observer invokes the actual producer with **746202ca full
source ID**, approved esbuild 0.25.5 path/hash
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`, source
`ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, and `darwin/aarch64`.
It stages current selected fs/helper packages, then runs both literal
`examples/surface/increment-json-{sync,async}.lykn` through the actual CLI with
read permission only for the input and write permission only for its distinct
destination. Both exit 0 and retain every original unusual own key, increment
n from 1 to 2, and leave input bytes unchanged. Both outputs have identical
SHA-256 hashes. Fresh files and command receipts are in
`/private/tmp/p15-source-api-cdc` and the retained compact packet.

Generated native application sizes remain **1766/1812 bytes** for sync/async,
without a macro/schema runtime import. Prior independent S04 cold native/public
package/no-library evidence (including 17-byte ordinary baseline, 60 KiB fs disk
allocation, full 66-case AT-01 protocol, actual lexical negatives, completion/
error/operand discriminators and literal SKILL execution) remains applicable to
**byte-identical functional source**. These are explicitly reused independent
results, not represented as newly executed full matrices here.

The CC final packet was independently hash-verified and inspected: all four
fresh producer/schema/read/write harness commands pass explicit current source
ID 746202ca and exit 0, with exact compiler/esbuild identities. The independent
prior S04 four-harness replay plus unchanged functional-source proof and the
current real staging/JSON commands supply the proportionate requested evidence;
no duplicate independent four-harness run is claimed.

## Evidence, boundaries and retrospective

Raw independent `artifacts/cdc-source-api-*` logs retain canonical/cites,
doc/CC/tool/file hashes, changed-path inventory and emitted sizes.
`cdc-source-api-package-proof.tar.gz` preserves current selected package and
Lykn observer; `cdc-source-api-command-proof.tar.gz` preserves actual current
commands, input/output bytes and generated applications. Receipt hashes are
`cdc-source-api-receipts-sha256.txt`. No failed current gate or source correction
was needed. Existing producer/compiler warnings remain in command receipts.

The preliminary API audit's concrete user-facing Rust migration and source
guidance obligations are now covered by accurate README/draft additions and
the accepted S04 guide/SKILL corrections. Final exact source/Book references,
Project07 reader handoff, retrospective/publication status and independent
FH dispositions remain with Arc04's final composition/handoff work.

Retrospective: distinguishing source API migration from ordinary application
behavior makes the handle/implementation break visible without claiming a new
runtime ABI. The explicitly draft release-note home preserves publication
history, while committed-HEAD validation and true-provenance staging establish
the current documentation's runnable references. Exclusive main source/build/
test lease released after verification.
