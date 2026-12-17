# D04 paired Book constructor lesson — independent review

2026-12-17. Read-only review of the dedicated Book task worktree on parent
b69fa883, current sole changed page src/part2/chapter10/2-type.md, SHA256
2923f72275f0cfd3422542c88dffe5ef4f918ba33827bf581b82145e98b1b13b.
**Content and independently reproduced execution/render-text checks pass.**
Exact joined/compiler/Book commit and canonical full gate remain root-owned.
No Python, CUA, tracked edits, commits, mocks or publication.

Read the complete old/new page and diff. The lesson teaches namespace member
construction, ordered payload fields, direct singleton reads, detached fielded
constructors, separate families with the same short case, mutable payload with
fixed tag, and checked versus explicitly stripped field behavior. All four
fences are complete, independently executable programs with exact text output.
It does not teach a cross-module owner ABI, nominal matching, named membership,
anti-forgery or deep immutability. The construction-checkpoint selection bridge
is not presented as permanent user language semantics. Older matching lessons
remain explicitly outside this paired constructor step.

Independently ran the real CLI docs extractor against this actual Book page
from reviewer scratch with an exact copy of the stable canonical Public source
(classifier SHA c7440d31..., context SHA145c56d1..., canonical import map).
The CLI-generated test imports that actual compiler copy; no copied behavior or
replacement harness was authored. **4 passed, 0 failed, 0 skipped**, with all
four expected-output assertions executed. Scratch output is under
d04-review/book-check/target/lykn/test/doctest. This docs path exercises Public
compilation, not native compilation, and is labelled accordingly.

The actual native checked field program separately executes `TypeError`, and
its stripped counterpart executes `twelve`; these independent runtime proofs
are in native-independent-review.md. The broader constructor packet also
independently proves the namespace/tag/brand/data claims of the prose across
native/Public/browser, including separate real module evaluations.

Read the full rendered chapter text in root's configured HTML output and the
packaged EPUB XHTML at d04-root/candidate/book-render:

- html/part2/chapter10/2-type.html
- epub/Lykn.epub entry OEBPS/part2/chapter10/2-type.html

Both preserve every constructor example, expected output, frozen/singleton and
mutable-payload explanation, detached/direct call distinction, and exact CLI
strip/run commands. No new prose links are present, avoiding the earlier D02
EPUB link-resolution issue. Independently ran `unzip -tq` on the actual EPUB:
exit0, no compressed-data errors. This is textual rendered-content review, not
a visual layout claim.

Root's configured mdBook run and Book protocol15 test log are inspected as
root evidence, not repeated independent build claims. The existing Mermaid
preprocessor version0.5.0 versus mdBook0.5.4 warning remains visible. No content
finding remains for this bounded constructor lesson. The rest of Book nominal
migration, matching/guards and full S11 activation remain open.
