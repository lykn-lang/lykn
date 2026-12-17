# Focused active-fifth-pass profile review

2026-12-17, CDC and distinct no-fix CRC source inspection only. Source base15d0c811;
four-read fix source8357a8d6…5124ef, JS c3dbe5a7…fa4375e, kernel682883c9…0543c2.
CRC confirms four real named-array `.length === 0` checks. Actual focused
check/lint/compile/kernel outputs are retained in attempt21; no native pass.

One additional existing-profile blocker is confirmed. Upstream
`src/htmx.js:1527,2361–2365` adjusts every event-name colon when metaCharacter is
configured. Candidate `trigger-event` emits raw colons; observer `listen-runtime`
subscribes raw colons. The required `@` profile cannot deliver its expected
upstream phase observations through those listeners. This was not the earlier
observed startup failure, which occurred before enabling/listeners.

Other bounded profile checks align: no-inheritance/append control IDs and
method/path/query/header expectations match markup/server. CRC briefly suggested
an inherited-this target issue, then traced `__resolveTarget`'s `thisAttr` through
`__findAllExt`/`__findThisElements` and retracted it. The declaring container is
the actual target and its innerHTML swap detaches the button. No target or
markup change is warranted. No further confirmed blocker in this focused pass.

Root directed a minimal amendment of the active unreturned fifth pass, preserving
original05/no sixth: reuse the product's existing adjustment helper, observe
actual configured names while keeping canonical labels and all assertions.
The prefix two-ACK runtime-order risk and old staged-lock provenance caveat
remain explicit. New source/emission, affected package/served and IAB proof
remain required; this note accepts no RF or native outcome.
