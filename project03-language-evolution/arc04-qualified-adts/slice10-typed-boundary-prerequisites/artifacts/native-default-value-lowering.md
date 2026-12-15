# Native Source default-expression lowering

[Delivery 20](../cc-prompt-iteration20.md) repairs the native
default-expression gap reproduced on published release
`8c687e5451ed4266f6d2b43f2a329b243912b20c`. Luna 6 High implemented
the repair on `codex/adt-typed-boundaries-13`. Source candidate
`c04a4660ccdf5e906ecc0884c2e096b47074105c`, tree
`3b7eee17ef102511ef6a233c92af21f6f3636fa9`, contains the native emitter change,
two Source fixtures and their integration with the existing kernel writer test.

The expander and resolver already visit the default-expression slots
in the owning parameter scope. Native formal preparation had copied
those expressions directly into emitted patterns. For example, a user
macro successfully expanded in an array default, then the native emitter
left its resulting `do` unlowered. The original nested `do` and `reset!`
program failed when Deno parsed both checked and stripped output.

The common native Source emitter now lowers each resolved default
through its existing value-expression path before formal preparation.
Ordinary and generator callables share that operation for typed defaults.
The original parameter shapes still supply the admission checks for
formal control effects. The lowered expressions retain declaration
order, callable name inference and the existing initialization scope.
Discard and nested values receive the same value lowering. Callables
without defaults use the borrowed parameter shapes.

The permanent generator regression preserves the original reported Source
byte-for-byte. It exercises ordered nested defaults and a closure that
escapes before a later parameter finishes initializing. The ordinary
fixture covers a shadowed Source form name, a function-valued default,
the array-overload macro, a discard default and an async function.

## Independent acceptance

Sol 6.1 High accepted the exact clean task commit. Independent
`make check` passed after rebuilding the debug CLI. The first attempt
stopped at two binary freshness checks because the last fixture edit
was newer than the warm debug executable. The targeted dev rebuild
and the complete rerun receipts are retained.

The successful run covered 2,173 Rust tests across 59 groups, including
1,338 native language tests, as well as 1,754 JS and Lykn tests with
91 steps and 486 documentation tests. Six cold M6 populations and
20 byte comparisons passed. The actual focused transport test passed
from an empty Deno cache. It ran 44 executions across eleven fixtures
and both checked and stripped modes through native JS and the public
kernel writer. Its npm cache contained Astring, and compile-time user
macro evaluation used the frozen standard-library dependencies.

The independent audit covered 48 Source compilations and 24 native
kernel JSON transports. Source execution matched 40 expected traces
and eight formal-control SyntaxErrors. Kernel transports matched 20
expected traces and four formal-control SyntaxErrors. The original
program, lexical shadowing, overloaded array macro, anonymous async
generator and explicit fallback all passed their applicable routes.
The packet retains the replay author's initial syntax error and
macro-registry reuse failure. Fresh processes supplied the final
public/browser comparison for the macro cases.

GitHub verified the repair at `c04a4660` on
`codex/adt-typed-boundaries-13` and release at `8c687e54`.
[Accepted task commit](https://github.com/lykn-lang/lykn/commit/c04a4660ccdf5e906ecc0884c2e096b47074105c)

The [release promotion](release-native-defaults-promotion.md)
subsequently published `c04a4660` on `release/0.6.x` after fresh
validation.

## Replay evidence

The [replay packet](native-default-value-replay.tar.gz) contains
1776 files with SHA-256
`5ebd2a5eab0a06fb3852877580e89b64e99fb86294f85bbaa2c5158b6d84a710`.
Every packaged file matched byte-for-byte after extraction.
Start with `cdc/review.md` for independent validation and file
locations. The packet also retains the root published-release
reproductions and Luna's focused development receipts.
