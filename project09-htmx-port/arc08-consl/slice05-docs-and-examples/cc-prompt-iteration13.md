# Slice05 iteration13: shared-format chapter references

Root and the SAME independent reviewer both inspected actual EPUB files and
the untouched c76ab71 baseline. The EPUB backend retains source .md hyperlinks
while producing only .html chapter files, and omits the target heading ids.
HTML links/anchors work, but the newly added EPUB links do not. Preserve this
verified baseline limitation separately; no backend/config fix is authorized.
This is conservative corrective review cycle FOUR of five for the submitted
Book candidate. Language acceptance/promotion remain unchanged.

## Agreed bounded format fallback

Root recommended and assigned reviewer expressly accepts named chapter/section
references navigable through the actual EPUB TOC. CDC read ALL FIVE complete
current files and queried the entire c76..cacd added-link diff: SIX new links.
Main CC owns ONLY these prose changes on the existing Book task branch:

1. `src/part0/chapter1/1-installing.md`: replace the new Running Lykn in the
   Browser hyperlink with explicit `Chapter 27, "Running Lykn in the Browser",
   "Which to Use"` reference.
2. `src/part0/chapter1/2-first-program.md`: replace the new local-package setup
   hyperlink with explicit `Chapter 1, "Installing Lykn", "Using the local
   @lykn/consl package"` reference.
3. `src/part6/chapter27/1-running-in-browser.md`: replace BOTH new local-package
   setup hyperlinks with that same explicit Chapter1/page/section reference
   (a later "that section" is fine once the full name is stated).
4. `src/part6/chapter27/2-dom-selection.md`: replace its new browser-route
   hyperlink with explicit Chapter27/page/Which to Use reference.
5. `src/part6/chapter27/4-events.md`: replace its new browser-route hyperlink
   likewise.

Use natural prose and preserve voice. These are named references, not invented
URLs. Keep every Lykn/JS/HTML/JSON/shell snippet, the mkdir precondition, package
paths, module-map order, headings and existing baseline hyperlinks byte-identical.
Do not try speculative .html# URLs: EPUB heading ids are absent. Do not remove
the recipe, invent a runtime/global, add format-specific scaffolding, touch the
backend/config or repair unrelated baseline hyperlinks. The earlier iteration11
request for new reciprocal hyperlinks is superseded ONLY for these six new
references by this explicitly agreed format fallback. Rendered references must
remain useful and exact in both formats; source/kernel/browser contracts remain.

## Real final proof and disposition

Read this whole refinement and each affected reference's actual prose; record
readback in reproduction.md. The same plan/ledger/AGENTS/quality rules apply.
Commit only the five files with normal hooks/explicit --only/message file and
physical trailers; do not amend. Send frozen SHA promptly. Final whole-Book
fence gate and original-config HTML+EPUB build must identify the final commit.
Reviewer may retain native recipe and440-fence behavior by unchanged code
identity as appropriate, but checks final rendered names, TOC chapter entries,
HTML section headings, absence of these newly broken hrefs, and EPUB integrity.
Root independently checks actual final rendered outputs. No new CUA gate.

Preserve actual c76/current archive observations and open D-2612-BEIL for future
Book maintenance. The existing EPUB internal-link issue is NOT fixed, waived,
or falsely claimed to be regression-free globally. Removing these newly broken
hrefs in favor of accurate named TOC navigation does not hide the baseline issue
or authorize broader repair. All four CD rows/whole-S05 still await final review.
Book remains unpromoted; accepted language/release gates need no rerun.

All helper/orchestration/validator/evidence/JSON/command logic stays Lykn; no
Python execution or authored JS/Node/Ruby/etc. Shell only direct invocation and
simple lifecycle. No mocks/fake CLI/logger/services/harness, second repo behavior
implementation, Git identity/config changes or contributor integration/remote
action. Preserve other contributors' work and every useful actual failed gate.
