# M3 release integration · 2026-12-23

Duncan authorized a fresh fetch, fast-forward, validation and ordinary push
of the [private pair](closing-report.md), including compiler CI, Book Pages
and the rolling EPUB. Wait for green before changing ADT behaviour.
Neither registry publication nor a versioned release is part of this work.

The clean GitHub and local bases were `6f2774dd` in lang/.worktrees/0.6.x
on release/0.6.x and `d305b49` in Book main. Each private tip was ahead by
one commit with no divergence. Integration uses `9640eba2` and `4befccc`.
Planning stays in lang/.worktrees/planning. The coordinator owns Git,
make check, package and browser gates, the combined Book sweep and hosted
receipts. No source edits during validation.

## Autonomous assignments

Per the Operator's existing configuration, OpenAI Luna 6 High CC
checks the exact Book delta, builds the Book and tests the rendered
lesson and downloads. OpenAI Sol 6.1 High CDC independently checks both
deltas, a fresh reading case, and the dependency rebuild. Read both
AGENTS.md files, the framework and relevant testing, verification and
language references. Keep evidence under release target/promote-m3
in cc and cdc respectively. No delegated Git writes, publishing, or
tracked edits. Retain diagnostics, failed checks and counts. Direct
native commands only for invocation and filesystem operations. Author
all research tools in Lykn. No Python execution or exception, Ruby,
Fennel, handwritten JS tooling, Node or new dependency.

## Local result

Make check passed, including cited paths (66 documents), Rust unit
groups of 123, 297 and 1,482 with integration tests, 1,960 JS and Lykn
tests (121 steps), and 500 runnable documentation examples. The
separate publishing pipeline and fresh local dist passed. DD-37 with
Deno 2.7.7 reports 114,682 bytes gzip under 114,688. The release
compiler passed 543 runnable Book fences. Book rendering produced
valid HTML and EPUB, with all three new headings, the measurements
and 15 build tests passing after a sandbox lock denial and retry.

CDC reproduced the reading replacement in all four modes, detected
the altered transitive declaration on used and unused import paths,
ran the stale installed file as a positive control and recovered after
rebuilding. The report records the rejected output flag and route
probes. Both fetched targets remained one commit behind the approved
pair. Ordinary pushes advanced only those refs and ls-remote confirmed
the exact heads. The first run-list query was empty during startup.

## Hosted checks

[All six compiler jobs](https://github.com/lykn-lang/lykn/actions/runs/51464847973)
passed at `9640eba24a5268a27f9582011d5c0240899eeb70`.
[Book build and deployment](https://github.com/cnbbooks/lykn/actions/runs/51464854705)
passed at `4befccc0672d5d1dce86dfb2d2e95951d220599b`. Live HTML and
the rolling EPUB have the three new sections. The ZIP test passed and
asset 931129228 matched GitHub's SHA-256
`9d2f4e166f13fb27bbe89f12b641c2b5251cffb0026daff757e4576571b04039`.

[Receipts](artifacts/promotion.tar.gz), excluding the EPUB binary,
SHA-256 `7bb4c5f7aa696e8f4fbce4cafc383d12caebe1a43b125beed5fdcc81b253da57`.
See cc/cc.md, cdc/cdc.md, lead/*-result.json and live/*.log.
[Default activation](../arc20-immutable-adt-default/arc-plan.md) follows.
