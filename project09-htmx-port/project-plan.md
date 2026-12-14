---
project: project09-htmx-port
status: active
version: "1.1"
planned-release: null
depends-on: []
blocks: []
related: [project03-language-evolution, project07-core-library-research, canopy-sse-htmx]
---

# htmx port to Lykn

Build a complete surface-Lykn port of the selected htmx core release and the
official SSE extension. Preserve consumer-visible behavior across HTML,
JavaScript, HTTP, browser history, and extension interfaces. Ship it as an
optional Lykn standard-library package. Canopy is the first intended consumer
and supplies a real application check. The upstream surface defines the port's
scope.

Planning lives on branch `planning`, in `.worktrees/planning` under
`project09-htmx-port/`. The operator requested the full port and the planning
project on 2026-12-13. This project opening authorizes planning. The source
checkout, execution mode and contributor assignments are selected when work
is authorized. Lykn release version, registry publication and Canopy adoption
each require their own decision.

## Compatibility baseline

- **First implementation target proposed by this plan.** htmx 2.0.11 at
  `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`, with official SSE 2.2.4. Freeze
  that target during the first slice and settle any scope change before
  dependent source work. The input sources, dist artifacts, declarations,
  docs, tests and notices get immutable identifiers and checksums. Chase
  new upstream fixes as explicit version updates with retained evidence.
  [2.0.11 release](https://github.com/bigskysoftware/htmx/releases/tag/v2.0.11) ·
  [Pinned core tree](https://github.com/bigskysoftware/htmx/tree/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1) ·
  [Pinned SSE package metadata](https://registry.npmjs.org/htmx-ext-sse/2.2.4)
- **Consumer reference.** Canopy currently uses core 2.0.8 and SSE 2.2.4.
  The locally inspected Canopy feature revision is `8385f2888f60b9203c43b6b3a7e421941b679eac`.
  Keep its vendored pair as the second control. Separate changes between
  upstream 2.0.8 and 2.0.11 from changes introduced by the translation.
- **Version boundary.** htmx 4.x has its own event, inheritance, history and
  streaming contracts. Record the version decision before claiming compatibility
  with that line. The first plan is built around the 2.x stack already discussed
  for Canopy. [Upstream 4.x migration notes](https://four.htmx.org/docs/#migrating-from-htmx-2x-to-4x)
- **Extension boundary.** The v2 core extension API and its ordering, payloads,
  cancellation and lifecycle are in scope. The official SSE extension is itself
  translated in full. Inventory other first-party extensions as consumers of the
  extension API and use representative unmodified ones for compatibility proof.
  Translating those separate packages is an additional scope decision.
  [Extension catalog](https://htmx.org/extensions/)

Full core parity includes every attribute and its aliases, parsing and defaults,
imperative functions, extension callbacks, request and response headers, event
names and details, history behaviors, settlement and cleanup, and documented
configuration and error paths. Record intentional version or platform boundaries
by case. Unexplained differences or required cases without observations leave
the parity claim open.

## Package and engineering direction

Use `lang/lib/htmx/` with the proposed JSR name `@lykn/htmx`. Keep SSE at the
same package's opt-in `./sse` entrypoint. The core import graph must exclude
SSE. An app that imports neither must acquire zero stdlib payload. Preserve
stable named public exports and the behavior of observable initialization.
Apply the [approved stdlib model](../project07-core-library-research/project-plan.md#core-library-research)
and its [packaging and effect contract](../project03-language-evolution/project-plan.md).
Verify actual `lib/` build and package support before relying on it.

Author the runtime and new research tooling in surface Lykn. Use the compiled
output, a classic browser script that supplies the expected `htmx` global,
and an explicit ESM package interface. Reconcile each pinned distribution
form and public declaration with the delivered forms. Upstream also ships
AMD and CommonJS adapters. Inventory them, keep any compatibility claim
specific to the forms verified, and settle their delivery requirements in Arc01
against Lykn's ESM and Node policy. Package assembly and optional minification are
build concerns. The deployed browser assets use browser APIs and require no
Node runtime or package install. Preserve upstream provenance and notices in
derived source and packages. Decide the licensing and notice treatment of new
work and reused code before release.
[Upstream dist inventory](https://github.com/bigskysoftware/htmx/commit/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1) ·
[Upstream license](https://github.com/bigskysoftware/htmx/blob/v2.0.11/LICENSE)

Use the real upstream scripts as the reference and the generated Lykn assets
as the candidate. Reconcile the upstream test inventory to original executable
tests or equivalent cases whose asserted behavior is preserved. Upstream's
reference test tooling is separate from the Lykn product and its build. Decide
how to consume that tooling under repository policy in Arc01. Require real
HTTP, browser DOM, history and EventSource observations for boundary claims.
Keep original trials, failed checks and unresolved cases attributable.

## Roadmap

| Arc | Deliverable | Prerequisite | Status |
| --- | --- | --- | --- |
| [01 Compatibility baseline](arc01-compatibility-baseline/arc-plan.md) | Pinned upstream artifacts, full surface/test inventory, parity protocol, package and host feasibility decisions | Known upstream inputs and existing Lykn source | Planned |
| [02 Core request and swap](arc02-core-request-and-swap/arc-plan.md) | Executable Lykn slice for native activation, request construction, response selection, swaps and settlement, with upstream comparison | Arc01 contract and compiler/backend feasibility | Complete for its scoped core behavior. [Close and verification](arc02-core-request-and-swap/closing-report.md) |
| 03 Full core parity | Remaining triggers, inheritance, validation, synchronization, history, redirects, OOB and partials, configuration, lifecycle, imperative API and extension host | Arc02 baseline and Arc01 inventory | Planned |
| 04 SSE extension | Full SSE 2.2.4 lifecycle, swapping, event triggers and close/reconnect behavior. Show core alone has no SSE graph and official extension consumers can use the port | Core extension and swap interfaces from Arc03 | Planned |
| 05 Package and verify | Complete parity reconciliation, stdlib package and browser distributions, declaration/consumer checks, documentation and reproducible builds | Arc03 and Arc04 | Planned |
| 06 Real Canopy acceptance | Compare Canopy with its own vendored pair, the pinned upstream target and the port. Demonstrate an asset-only swap and rollback in local Canopy | Arc05 candidate and permission to exercise a separate Canopy checkout | Planned |

## Definition of done

The pinned inventory maps every required behavior to independently reproduced
evidence or an explicitly agreed contract decision. Real browser comparisons
cover the accepted browser matrix and retained upstream cases. The two
package entrypoints and supported script artifacts preserve their import and
effect contracts. Local Canopy verifies native forms, real protected screens,
history, request races, failure and recovery, SSE reconnect and authorization
end behavior. The package has version mapping, provenance, documentation,
a supported compiler range and a repeatable update and validation recipe.
Project acceptance uses the [ledger](ledger.md). A release or remote action
requires separate authority.

## Version history

- 2026-12-14 v1.1 — Record the completed core request and swap arc and its
  independently reproduced package and browser evidence. Full-core and SSE
  compatibility remain open.
- 2026-12-13 v1.0 — Open the planning project for the complete port. Record
  the recommended 2.x baseline, first-slice plan and package boundary.
