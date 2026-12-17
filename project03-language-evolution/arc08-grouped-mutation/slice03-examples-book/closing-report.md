# Examples, guidance and Book closeout

The final source candidate is `edc81976ab4aea0453c9ddb284e4af49d18dee0e`.
The Book candidate is `0cf05779d0a5a29aa3b5fdbe909ec4462e3dcabe`.
Both are local task branches.

- MB-01: the real runnable source example printed `Open Canopy 2 2`.
  The reference and Lykn skill teach ordered writes, current-value updater
  arguments and statement-only semantics.
- MB-02: the native Chapter 36 parser produced the heading, fenced code and
  blank block expected from the ordinary swap sequence. The two Chapter 38
  listings produced byte-identical native browser modules and the same actual
  in-app DOM. [Fixture observations](artifacts/book-baseline.md)
- MB-03: the repaired compiler and exact Book ran the normal source/build and
  Book verification gates. The checked public-loop correction retained
  callback semantics and rejected consumed values.

The first whole Book run isolated one actual compiler failure in the typed
parser's loop. The corrected compiler marks the expanded statement group
and checks the actual position at public code generation. The Book keeps
its typed function contract. Its two listings also contain the minimal
syntax changes required to execute the chapter's existing parser paths.
The earlier unsandboxed loopback and fresh-cache reruns exercised normal
test paths. The normal Book gate uses Lykn lisp doctests and HTML/EPUB
builds. The Book author's rustdoc run treated non-Rust fences as Rust.
[Independent review](crc-verification.md) · [Retrospective](cdc-retrospective.md)
