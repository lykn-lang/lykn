# Slice 11 rebased D05 compiler and Book

The Operator authorized a private rebase followed by matched verification and
D06. GitHub's live compiler release tip was `d8a4e4e47dd9835f705518fa73c0531e706eea2f`
and the Book main tip was `ea141dc1f9c87fc2d83084d162d39cb955ac8eb9`.
The four original commits in each repository have exact `=` range-diff
entries against the rebased series. The local recovery branches are
`codex/s11-compiler-pre-rebase-d05` and `codex/s11-book-pre-rebase-d05`.

- Compiler `275dfcb6979be94dbfb1befc3ea2ad9bdf5d37b1`,
  tree `1506cf53e25dde552859648e49bd8c6124eaa054`.
- Book `d58e744c500fedba39474b697c4ee0dffa8eda21`,
  tree `153d67ece2f306127d1ff049cb94af243df56bd3`.

Full `make check` passed 2,218 Rust tests in 62 groups, 1,785 JS/Lykn
tests with 98 steps, 490 documentation tests and the cold embedded
Public run of 108 tests with six steps. Full gate log SHA-256 is
`e859ad6e98eb8f6926e418c7ded0ed4174934cef79144603931c12310668967a`.
The rebuilt compiler SHA-256 is
`155b8c3d137666acc1688fcdc7f485412a3b005809bbf846997992671d1c3c72`.
The existing 21 D05 outputs passed each maintained compiler route:
native and JavaScript kernel writer in checked and stripped modes,
Public Source, browser wrapper and browser expander. The 39 native
diagnostic replays passed. Book fences passed 9/9 and the 15 Book protocol
tests, configured HTML and EPUB renders, and EPUB integrity passed.

Sol 6.1 High independently verified the two histories and real checked
and stripped getter ordering, closed alias coverage, open nominal
membership, and missing-tail and mixed-root diagnostics on the
rebased binary. The verified D05 pair is the D06 parent.
