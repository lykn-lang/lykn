# Binding discoverability retrospective

The source guides already documented grouped `bind`. They left the choice
spread across a syntax reference, mutation guidance and an example. The
new authoring and review routes place a scope and effect-order decision
where an LLM looks for implementation and review guidance. The matched
Book examples and real source controls make the distinction observable.

The census found two useful grouped changes among 27 examples, which
supported a targeted teaching refactor. The message-channel case retained
its separate declarations around sends and awaits. The independent reviewer
applied the choices to real source rather than relying on headings or keyword
hits as evidence of discoverability.

Preparing the Book on its own worktree while the example census ran
reduced coordination without weakening the final source and Book gates.
The closure retains the previously failing threading baseline and
width-60 status so changes to those cases can be verified separately.
