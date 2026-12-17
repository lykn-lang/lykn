# Bounded native-reference renderer check — 2026-12-17

Purpose: choose a functional reference for only the two new why-Deno/production
native links. No global navigation audit or publisher-tool implementation.
Original candidate Book2c51 and parent cdc01/book01 EPUB remain unchanged.

Actual owning mdbook-epub0.5.4 cached primary source:
generator.rs179 packages each source chapter with .html extension;
render_chapter211–249 passes pulldown events through quote/image/footnote
filters to push_html. filters/asset_link.rs37–48 handles Image/HTML events and
passes ordinary Link events unchanged. It does not rewrite chapter .md hrefs.
The actual full candidate EPUB already confirms .md# hrefs and no native id.

Separate static three-page input at
/private/tmp/lykn-p12-a02-reference-probe01 uses the exact source/destination
path shapes: part6/chapter28/1-why-deno.md,
part8/chapter37/8-production.md and part6/chapter30/4-lykn-cli.md. Each origin
contains one bare .md chapter link and one bare .html rendered-chapter link,
without fragments. Destination has the exact native heading. No logic was
authored in another language; inputs are static Markdown/TOML, command direct
native CLI. Same installed mdbook0.5.4 and mdbook-epub0.5.4 as owning build.

New target/render01 directory and target/render01.log checked absent first:
`mdbook build -d target/render01 > target/render01.log 2>&1`, exit0, both
HTML and EPUB. This minimal conversion probe does not replace final owning
Book build/config/format verification.

| Source relative href | Actual HTML href | Actual EPUB href | Resolves to packaged chapter? |
| --- | --- | --- | --- |
| ../chapter30/4-lykn-cli.md | ../chapter30/4-lykn-cli.html | ../chapter30/4-lykn-cli.md | HTML yes, EPUB no |
| ../../part6/chapter30/4-lykn-cli.md | ../../part6/chapter30/4-lykn-cli.html | ../../part6/chapter30/4-lykn-cli.md | HTML yes, EPUB no |
| ../chapter30/4-lykn-cli.html | unchanged | unchanged | Both yes |
| ../../part6/chapter30/4-lykn-cli.html | unchanged | unchanged | Both yes |

Actual target entry OEBPS/part6/chapter30/4-lykn-cli.html exists. Bare .md is
therefore not sufficient with this renderer. Use the existing rendered-chapter
href (.html, no fragment) and explicit native section-name prose. This targets
the renderer's actual document namespace; its source remains the tracked
src/part6/chapter30/4-lykn-cli.md declared in SUMMARY. Do not fabricate or
commit a source .html file, switch to internet-only links, or alter publisher
tools. Final actual Book HTML/EPUB must independently verify both destinations.

Coordination correction: issued03's plain-only direction was premature against
the original binding requirement to link the recipe. It was read but never
released or implemented; preserve that prompt/readback. Numbered04 supersedes
only its link direction after this actual check, not the original contract.
