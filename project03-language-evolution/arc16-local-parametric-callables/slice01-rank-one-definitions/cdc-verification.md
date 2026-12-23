# Independent verification · December 22, 2026

[Sol 6.1 High CDC](artifacts/independent/cdc-verification.md) independently
reviewed the two Luna 6 High implementations and the paired teaching.
[Coordinator verification](artifacts/verification-history.md) pins
the same 17-file delta to private compiler `4c124abf` and Book
`9472482`. Review the [earlier findings](artifacts/independent/cdc-checkpoints.md)
separately from the final replay.

| Criterion | Disposition on the private pair |
| --- | --- |
| C1-01 | Accepted. Explicit type binders have lexical scope. Malformed heads, unused parameters and unsupported modes fail early. Ordinary calls, keys and method controls retain their roles. |
| C1-02 | Accepted for admitted bodies. Both an unused and a numeric-only constant identity fail. Boolean same-instance self-recursion works. Changed instances and mutual groups fail. Unsupported syntax is a separate rejection. |
| C1-03 | Accepted. Repeated arguments and result contexts show the competing types and their origins. The empty Option gets its type from a typed result. The unsolved case names A and suggests a typed binding. Nested and mutation cases retain the prior proof boundary. |
| C1-04 | Accepted. Two separately annotated bindings can choose distinct instances. An untyped escape, wrong arity or incompatible use of a stored instance fails. |
| C1-05 | Accepted. The 59-case matrix and two mutation controls yielded 305 build and 305 dist observations including the shared native routes. Classic contributes 61. Checked and stripped identity both use one erased definition. The browser products ran under Deno. |
| C1-06 | Accepted. The independent 35 lesson observations accompany the coordinator's exact sources, executable fences, guide and Book review, HTML and EPUB navigation checks and 15 Book tooling tests. |

The [teaching packet](artifacts/teaching/README.md) and full
regression counts are supplemental. These counts overlap by design.
There is no hosted CI or deployment claim for the private pair.
