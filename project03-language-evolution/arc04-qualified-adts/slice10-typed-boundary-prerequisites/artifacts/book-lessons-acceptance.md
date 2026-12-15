# Early Book lesson acceptance

Sol 6.1 High CDC accepts the D14 Book leg at
`dad3b23de9066f2bf95367a5f3331dd454597ee3`, paired with source
`70db112d703b360a7735f8223c42ad25c674974b`. Luna 6 High
`void_book_preparation_cc` authored only Chapter 10 section 2 and Chapter 14
section 3 in the dedicated Book worktree. The commit has both contiguous
trailers and the tracked worktree is clean. Nothing was pushed or integrated.

Chapter 10 now shows valid Count construction, its exact caught field error
and zero-field Unspecified as a value. Stripped execution visibly permits a
string field. Chapter 14 shows one actual getter selection per call, the
selected-parent object check, the leaf binding and a distinct outer value.
Both use the real local consl package and complete copyable modules.

CDC reviewed the complete final diff and independently ran the actual focused
docs wrapper on both files. It generated two test files and passed eight blocks
with zero failures and zero skips. This is the compiler documentation gate,
not proof of runtime output. CDC separately compiled and ran the reviewed
Chapter 14 module through native checked and public Source. Both returned 7,
caught the exact parent TypeError and retained outer child value 999 with the two
getter events. Root independently ran both modules through native checked,
native stripped and public Source, all six compile/runtime legs passing.

The [exact modules](book-lessons/) preserve those inputs. Significant output
includes `Count: field 'value' expected number, got string`, stripped
`invalid { tag: "Count", value: "twelve" }`, and
`selectedChild: arg 'nested' expected object, got string`. The existing native
unused Measurement warning was retained.

Luna's Book `make test-build` passed all 15 protocol tests. Root independently
ran the same unchanged tools gate. The configured HTML and EPUB build passed
without renderer/config changes. Root inspected both formats and archive
integrity, then read both actual pages in-app at loopback port 5099. The complete
examples, selected-value distinction, checked/stripped prose and immutable
setup link were visible. The task-owned preview was stopped afterward.

| Artifact | SHA-256 |
| --- | --- |
| Chapter 10 Markdown | `a1f8c74c36f7ced166ee87022613f32a5d8ceed6ea072d7948b7917e9d8f85be` |
| Chapter 14 Markdown | `2599b7b1bfaa6b85987cd4ba31ba8da4040f9faadb42707fc5914ed2896797a7` |
| Chapter 10 HTML | `4c0d6fb5c39dff2c44ed1b7bddd0a4e6149aa1146c40dfd8a343148d0ea34080` |
| Chapter 14 HTML | `b18685c9dcb500dbe8e2e5d56b62cd98139e7e127d1d8330f3fb3f07a091d625` |
| Configured EPUB | `e7cefb144830cb4334bb7de34d606858ace3b457406be574e061b3b15e5b6158` |

The original CC receipt in Book target predates root's completed in-app review.
It retains failed sandbox writes, renderer DNS and loopback attempts rather
than counting their zero/no-test outcomes as passes. Successful authorized
reruns established the actual gates. The existing mermaid version warning
remains disclosed. Root separately verified the pinned README via GitHub's
contents API after the earlier web-open failure.

This accepts the early Book leg only. TB-04 remains open for final source
composition re-pin and the wider native/public/browser/embedded checks.
Generator design and void admission are not accepted by these lessons.
