# Named-option Book closing report

BA-02/03 independently accepted at exact Book
`181c5c00b4c4742d9bd3e7ce71611ad0dccc2332` /
`2fb60c04a8e0caf13bc86c496b30a5f345367928`, published on
`codex/book-named-options-fs`. Producer/schema pin `5af89fb9`,
accepted Arc01 compiler `ee3ee6e4`. Book main remains `56ccd982`.

[Independent review](cdc-verification.md) and
[CC report](artifacts/cc-results.md) record the two lesson edits,
real literal producer/staged native/public runs printing both
`[42,"text"]` and `[7,"bytes"]`, independent six rejection
controls per backend, 5 executable chapter fences and 5 contextual
skips. Book tooling passes 15 tests; real HTML and EPUB were
rendered and independently inspected.

Retrospective: literal source and generated output establish the
actual supported opt-in schema workflow; contextual fences are
explicitly paired with separate execution, not counted as normal
fence successes. Provenance preserves initial setup/platform/fence
issues and render network retry. No new source/compiler API or
future fs/await claims. BA-01 and final fs Book/complete HF-03
remain open in S03, followed by full composition and handoff.
