# Reconcile final source guidance and legacy fixture

The first editorial commit `b26a9877` produced the required lesson
changes, but its message lacked both coauthor trailers. Reword just
that fresh commit and compare raw messages, Git-parsed trailers,
and the exact source tree. `9986cade` is the resulting equivalent
commit and preserves tree `e70dc84b1e3bcb269c99ee7827a440fe25123226`.

CDC reproduced `ReferenceError: str is not defined` at the first
normal invocation of the legacy threading example on the actual
release baseline and the editorial candidate. The failure occurs
before the changed blocks. Restore the release example exactly,
leaving other verified changes in place. `92b9854d` is the isolated
restoration. The older [threading discovery](../../../backlog/discoveries.md)
owns the independent legacy issue.

Make the core binding guide's opening policy consistent with the
new scope guidance. Keep a single surrounding declaration with
`bind` and related body-local calculations with `let`. Explain that
deliberate groups at module scope get a short reason in both the
guide and Lykn skill. Independent declarations need no routine note.
Keep binding immutability, object reference mutation, intentional cells,
and explicit kernel declarations distinct. Preserve the runnable
guide fences and lesson outputs. The last follow-up is editorial
only, with exact real gate and independent review.
