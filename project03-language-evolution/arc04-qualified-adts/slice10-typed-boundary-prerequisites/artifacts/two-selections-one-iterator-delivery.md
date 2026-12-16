# D28 two typed selections through one generator iterator

[Delivery 28](../cc-prompt-iteration28.md) follows the
[bounded scope and release baseline](two-selections-one-iterator-scope.md).
Luna 6 High authored the compiler and Book work in separate task
worktrees. Sol 6.1 High reviewed the Source boundary and Book example and
reproduced the provisional native scope controls. Root reproduced the
verification on the final commits.

## Exact local candidates

| Work | Commit | Tree |
| --- | --- | --- |
| Compiler, `codex/s10-two-generator-selections` | `7c939a36e90c7dd16e5cc4142a867e6f4a42ce28` | `50ed1e0a5ea073b3af3aa4e82028b71bc72f2fd5` |
| Book, `codex/s10-two-generator-selections-book` | `7f130e1e19c49120fd9571d12708eeaac35a1c04` | `91c719efc0a938e715cf1429dcce2b64472f3fe3` |

The Source worktree is `/private/tmp/lykn-s10-two-selection-impl/source`,
based on published `d7ab04f41c6e3b52706956a65ff3a0fb457fa457`.
The Book worktree is `/private/tmp/lykn-s10-two-selection-impl/book`,
based on Book main `28d1e050a36a82c6ee5f4fc3f08737a522fae30d`.
The final optimized CLI SHA-256 is
`cfc1870e97d0176be1f33addd47e40fc12a9a588bad9e97983b480af8b520a6d`.
Runtime replays used Deno 2.9.6.

## Result

The named synchronous `genfunc` lane admits exactly two static typed
parent selectors with flat named leaves in one array formal. The emitters
reuse one real iterator assignment and allocate one distinct capture per
selected parent. Selection, leaf access, and closing occur during the
call. The original generator owns the later guard and body effects.
Public guards use each private Source origin. Existing one-selection
callers, other callable kinds and wider geometries retain their prior
admission. D27 ordinary typed discards remain a distinct delivery.

The [frozen Lykn witness](two-selections-one-iterator-baseline.lykn)
has unchanged SHA-256
`d1d7b11c191a9476f82ec3c98d8c1c55c8d9dcf29fb0ed3e870ff9c39c90a84a`.
Checked native, public, browser, and native KJSON through the real public
writer match stdout SHA-256
`bb5f858c1580e3566ee6dfe7065ba1ed0fb08fe6ecf1b245be5b3cd4ffeadf9b`.
Each invalid parent raises `TypeError` at first advance, after both
selections and iterator close, with no body effect. The stripped native
and stripped KJSON routes match the released unguarded baseline
`9c9410b5bb46177f586a752ff55f515c5c67ba4d29a0875dfb81f2da4902f640`.

Native, public, and browser execute the second control fixture with
byte-identical checked stdout. The left parent fails first when both
are bad. An elision advances without reading its value. Returning before
first advance leaves only setup effects. A right-leaf error retains its
identity through a throwing close, while close-only and exhaustion cases
retain their distinct behavior. The original receiver, argument count,
arity and generator prototype remain observable. The separate nominal
replay changes the getter sources after selection and observes checks on
both original parents, left first, on all three checked routes.
Sol's scope controls also matched on the final native, public and browser
routes. Exported synchronous generators and synchronous generators nested
inside an async callable use the new lane. Named async, anonymous,
ordinary, three-selection, and repeated-selector inputs retain their
previous behavior.

## Verification

- Canonical `make check` passed build, lint and test. It ran 2,174 Rust
  tests across 59 result groups, 1,757 JS and Lykn tests with 98 steps,
  and 486 documentation tests. All six M6 materialized populations and
  20 byte comparisons passed. The generator population is five tests
  and eight steps.
- The existing cold native/KJSON transport test passed from an initially
  empty Deno cache. A separate standalone CLI replay with a cold XDG cache
  and a real macro trigger passed and materialized byte-identical public
  classifier and helper mirrors.
- `make bundle-size-check` passed at 78,614 gzip bytes against 81,920.
- Book §21.3 passed seven executable fences with zero skipped. Running
  the new example logged both selections and close during the first call,
  yielded `alpha` on advance, and reported `TypeError` with setup-only
  effects for the invalid parent. `make test-build` passed 15 protocol
  tests. Configured HTML and EPUB both rendered and were inspected.
  The final Markdown SHA-256 is
  `ca7cbe9ab9731687e04ee436209db21922de58b74177f78c057cb64bc9088745`.

The ordinary sandbox blocked the existing loopback-listener test and
an isolated dependency DNS request. The unchanged canonical gate passed
with scoped host execution, and the unchanged cold transport gate passed
with its pinned dependency preparation. The Book's configured EPUB
required access to its existing public badge. The final render retained
the existing mdbook-mermaid version warning. No Python was used.

The accepted evidence is bounded to D28. The wider Slice 10 rows TB-02,
TB-04 and TB-05 remain open. The source and Book commits are local task
commits and require separate promotion authority.
