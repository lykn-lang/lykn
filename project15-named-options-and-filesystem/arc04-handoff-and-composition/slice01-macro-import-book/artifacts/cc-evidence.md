# Book S01 author evidence

Base Book 56ccd982b6496b936205dbc4351da780d147253c, branch
codex/book-named-options-fs. Source contract ee3ee6e42f984605b121e0e45bed2694ef76b463.
Pinned native CLI SHA256 761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b.
Book file hashes and extracted tutorial hashes are in the adjacent manifests.

BM-01 proposed met. Chapter 16 import, export, alias and module design
distinguish runtime exports and explicit macro exports. Chapter 33
explains import, registration and recursive expansion, with the actual
paired tutorial and native legacy/public compatibility boundary.
Browser file-backed import remains unsupported. Architecture, classifier,
pattern analysis and parallel compiler passages were reviewed and need
no further changes for this contract.

BM-02 proposed met. Extracted the two literal lisp,skip fences from
src/part7/chapter33/3-macros.md into measure.lykn and main.lykn.
Pinned lykn compile main.lykn -o main.js produced exactly
console.log(41 + 1); and lykn run main.lykn printed 42, exit 0.
A separate private import compiled with exit 1 and reported
macro 'secret' not exported by ./measure.lykn (available: increment) at 1:34.
Public compiler from git archive of the exact source commit, using
read/expand/compile with filePath, produced the same call and rejected
the private import. Initial public run failed with missing astring mapping
under --no-config. Retried with existing source import mapping and
--cached-only, exit 0. No new dependencies.

Targeted lykn test --docs for both chapter directories --fence lisp
generated 8 files, 20 blocks, 3 skipped and reported 20 passed, 0 failed.
The original attempt from Book failed because project.json was absent.
Scratch configuration retry failed for missing packages/lang, then for
missing astring mapping. Final retry used the immutable archived public
package and existing source mapping in scratch project.json. Full raw
protocol logs are retained alongside this record.

make test-build exit 0 including 15 protocol tests. mdbook build -d
/private/tmp/p15-book-lesson/render exit 0 with configured HTML and EPUB.
Rendered chapter exists in HTML and EPUB and contains the new tutorial.
No deployment or whole-Book fence claim. Unrelated baseline examples
remain owned by the full composition review. No compiler or Git commits
were made by the Book author.
