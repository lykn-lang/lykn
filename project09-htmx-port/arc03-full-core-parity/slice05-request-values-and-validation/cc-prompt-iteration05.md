# C1 shared collector boundary — static defensive correction

Root explicitly accepted this small correction within C1/RV01. Apply while
C1 is authored; no source behavior experiment or additional stimulus is needed.
The existing original C1 directive/allowlist/roles/pins remain unchanged.

Current get-input-values silently maps an unsupported Window include target to
document before querying descendants. Pinned asParentNode at source990–992
supports only Element, Document and DocumentFragment (including ShadowRoot),
and getInputValues does not reinterpret Window as document. This is an actual
static source difference, not a reproduced data-leak or browser result.

For every include target, first resolve a supported ParentNode by those exact
native categories. If unsupported, fail closed BEFORE collecting its subtree
or sending the request. Preserve the source TypeError category with an explicit
TypeError if needed; exact message/generic logging policy remains06. Do not
silently continue or translate it into a broader document query. Process the
Element view only where source uses asElement; query valid non-form descendants
through the actual supported ParentNode. Keep actual Element/form/dedup/include
order and Document/DocumentFragment/ShadowRoot behavior intact.

Do NOT construct a reproduction, exploit input, data-leak demonstration or new
unsafe-root negative fixture. Verify this branch by static inspection of source
and actual emitted code, plus normal valid-root include regression. No fake
substrate, Python execution/exception, handwritten JS/Node/Ruby helper, offensive
work, identity edit or external action. All research logic stays Lykn. Explicit
runtime-only source correction is allowed; no new file or public API.

Keep the existing metadata corrective-handoff1/5 record and every prior result;
no budget reset, candidate native failure or code-variant comparison is inferred.
Commit only explicit allowed paths via normal --only/body-file/hooks, actual
pre/post two-line trailer verification; no amend/reset/rebase/moving old refs.
This source obligation is not a reason to pause other C1 implementation.
