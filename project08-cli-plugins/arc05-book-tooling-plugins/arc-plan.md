---
arc: arc05-book-tooling-plugins
status: active
version: "1.0"
---

# Arc05 — The language CLI as a plugin host

## Capability and authority

Deliver the general tooling-chapter explanation and executable author/consumer
walkthrough required by project rows P08-14 and P08-A05. A reader can understand
the public extension boundary, create an ordinary Lykn plugin, build/test/stage
it, activate it from a separate consumer, and see how package sharing and local
development fit together. Retain the existing chapter's useful core workflows.

Operator Duncan on 2026-12-12: “Let's do Arc05 before Bitwig, then! Plan it down
to the first slice, then work through the whole arc in Autonomous Mode with the
same CDC/CC models :-D (Let's not mention Bitwig in the docs ... that's too
specific a use case, and we want the book to be fully general)”. This authorizes
this arc's planning, implementation, corrections (five per slice maximum),
independent acceptance, local commits, composition, closure and retrospectives.
No Arc04 start, other-project resumption, source implementation, merge, push,
publication, release, remote CI or source propagation follows.

Subsequent Operator steering: “also, we should leave the potential open for
follow-on work ... upon review of the material in the chapter, I may want to
change how the plugin system work (in little or maybe even big ways!), so let's
stay flexible :-)”. Arc closure accepts current documentation against its
recorded implementation, not a design freeze or project completion. Duncan's
chapter review may initiate small or substantial design follow-on; scope and
execution of such work need their own decision. Reader prose teaches current
behavior without internal planning speculation.

## Compact current preflight

| Concern | Current contract |
|---|---|
| Planning | `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch `planning`, intake `5902025b8c182e979d7821d3f199ed09e9d4b606`; CDC `/root/cdc_arc05` sole mutation/index owner. |
| Book | `/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`, dedicated `codex/book-cli-plugins`, clean baseline `f55da0e86068ce1aa27581fe1199b68258e64f3f`; root created/owns Git-metadata transport. CC gets exclusive source/build-output lease during assignment; CDC gets serial verification lease on return. Main unchanged. |
| Language input | Read-only source `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, local `release/0.6.x` `08a20a1aa6da782d01c17244377a4d8a60f3e698` includes accepted Arc01–03. `bin/lykn --version`=0.6.0; Deno2.9.6 aarch64 macOS. CDC ran one native `cargo build --release -p lykn-cli` against clean08 to establish runtime provenance (exit0,4.87s), then `cmp bin/lykn target/release/lykn` exit0. Both SHA256 `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`; source stays clean. Do not change frozen source or rebuild during CC. |
| Fetched remote distinction | Root fetched book origin and lang github, no merge. Book origin/main equals f55da; lang github/release/0.6.x is `99a09c7f`, separately divergent maintenance lineage (new `ec3a026a`, `99a09c7f`, `e941da4a`; common82). This arc does not integrate it or claim plugin behavior on that remote branch. |
| Models | Operator-selected OpenAI CDC/reviewer `gpt-6.1-sol`/high; CC `gpt-6-luna`/high. No fallback. Requested configurations, not invented backend attestation. Two contributors; this CDC independently reviews CC; fresh same-approved CDC context gates final arc composition because CDC assembles closure. |
| Endpoint and gates | Accepted task-branch chapter candidate with actual CLI walkthrough, affected/whole-book doctests, normal HTML/EPUB build, rendered navigation/content review, all rows, finding routing, slice/arc retrospectives and independent composition. No integration/publication promised. |
| Helpers | All new helper/orchestration/JSON/validation/evidence logic MUST be Lykn. Native direct CLIs/simple filesystem lifecycle allowed. No Python/Node/Ruby/awk scripting or edited/copied builders. Generated output stays ignored. |
| Ownership | Book files only CC during assignments; planning only CDC. Root handles necessary transport/network/escalation requests; no simultaneous mutation/checking of shared inputs. |

## Slice breakdown and sizing

| Slice | Usable increment | Status |
|---|---|---|
| [S01 — plugin authoring chapter](slice01-plugin-authoring-chapter/slice-plan.md) | Complete general extension narrative, source-first reference, create/build/test/dist/separate-consumer commands, ownership/permission/error boundaries and credited inspirations, checked as a rendered book section. | Open; initial assignment prepared. |

The existing named roadmap arc is retained. Its near-term content fits one
coherent authoring slice with implementation/review headroom; splitting prose,
execution and rendering into artificial activity-only slices would postpone
the usable teaching increment. Arc composition remains a distinct fresh gate.
If review reveals another substantive increment, amend openly before assignment.

## Dependency and edition coordination

Consumes accepted local08 public CLI/reference, source guides and Arc03 closure;
no Arc04 input is needed for general claims. The separate book repo remains
content owner. [Project02 Arc16](../../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/arc-plan.md)
is historically closed9/9, book de0342c and428/0/19skipped at its edition close.
That historical acceptance is not a fresh gate on f55da/current08. Append a
coordinated extension pointer to Arc16, preserve historical records and fences,
and route new book/tooling defects through `backlog/discoveries.md` under its
existing protocol. No competing book planning project or reopened Arc16 implied.

## Existing Python builder policy: unresolved, execution held

Normal `mdbook build -d book` invokes existing `scripts/mdbook-epub-image-paths.py`
for EPUB; `make test-build` runs existing `scripts/test_epub_preprocessor.py`.
Root inspected original programs without executing them. Frozen SHA256 values:

- preprocessor: `d89b7656dde17049ba4fc512281b17d8a7188389fb428d3062db20fff9ace520`;
- regression test: `7877fe5df31b3147639c050eef1094eb55b5435b274e843ac66a44d087a40be2`.

Root asked for an Arc05-only exception for precisely those unmodified programs,
normal HTML/EPUB build and existing regression test, with no new/edited/copied
Python, replacement builder or gate bypass. Operator did NOT approve; instead:
“hrm ... we need to find out when those checks were added: before or after the
update in the AGENTS.md file prohibiting Python? Iow, did a later change sneak
them in? Or were these overlooked from before?” Root's requested chronology
found preprocessor addition `57226d5f7e42cccfe768c117f4f3f83b35b081ca`
April19, modified `2eb24df8` April19; current preprocessor+test86lines+
Make test-build commit f55da November5 16:30:29 Chicago. Strict language AGENTS
ban ae51223089def7b7b3498519d9f51283b3a6065b November6 09:20:37 Chicago,
synchronized copies c7f3770/6ed2c587 November6. Both original scripts predate
the prohibition; awareness/intent is unknown. No execution exception follows
from chronology. Root owns obtaining the disposition; affected build gates
remain held. Planning, chapter authoring and permitted CLI checks can proceed.

## Verification and closure

S01 ledger maps claims to real commands and negative controls. Preserve command
exits, selected populations, warnings, failures and exclusions. Whole-book gate
is required even if affected examples pass; unrelated baseline failures need
an existing destination/owner and explicit re-entry condition, not prose repair
or an invented pass. Ordinary user workflows use `lykn`; do not use underlying
tools as a substitute. Builder execution cannot proceed until its policy
disposition is recorded. Rendered HTML/EPUB and existing SUMMARY navigation must
be inspected, not inferred from Markdown. Any fresh review finds actual
composition, rather than inheriting accepted children.

## Version history

- **v1.0 —2026-12-12:** under Duncan's Arc05-first Autonomous authority, inspect
  current local08/bookf55da/closedArc16 and prepare one complete teaching slice.
  Record source freeze, precise existing-builder blocker, upstream distinction,
  follow-on flexibility and independently gated task-branch endpoint.
