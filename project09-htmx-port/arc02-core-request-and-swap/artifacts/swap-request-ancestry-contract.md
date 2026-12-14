# Native completion when the request target is removed

Independent fresh Luna 6/high pinned-source preparation, transcribed by CDC.
This is source fact and a bounded composition recommendation, not candidate
execution or a new policy gate. Source is htmx2.0.11 exact fa978b24 (full
immutable identifier in arc plan), `src/htmx.js`.

xhr.onload captures hierarchyForElt(elt) before response handling (4620–4623).
The hierarchy is [elt,parentElement,…] (4151–4157). It dispatches afterRequest
and afterOnLoad on elt after handling; if bodyContains(elt) is false, it shifts
the saved hierarchy to the nearest surviving ancestor and dispatches both
there too (4627–4643). bodyContains uses the composed root equality to document
(785–787). These are real bubbling events; an event on a detached element no
longer reaches its former ancestors. Both dispatches reuse responseInfo, and
triggerEvent sets detail.elt to each current dispatch element (3156–3176).

Self-target outerHTML inserts replacements, removes the old target from
settleInfo and adds each inserted top-level Element, recursively cleans up
the old element and removes it (1692–1721). Self-target delete cleans/removes
the target but retains it in settleInfo, so afterSwap/afterSettle fire on that
detached target (1761–1768,2032–2057). The inserted outerHTML nodes have queued
load tasks; settlement removes added class, processes their subtrees, handles
focus and emits htmx:load before afterSettle (1575–1581,1601–1610).

The S03 ordinary-style/composed-request contract therefore benefits from a
self-target outerHTML or delete case, not only an external destination. It may
combine with the existing style and inserted-control scenario, preserving the
matrix size. Use normal direct listeners for detached swap events and a normal
ancestor listener for fallback request completion; deduplicate only identical
observed event objects where attached listeners overlap. Keep scalar identity/
connectivity/phase projections and do not synthesize lifecycle events.
