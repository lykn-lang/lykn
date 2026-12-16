# Typed generator projection through an iterator

[Delivery 24](../cc-prompt-iteration24.md) continues TB-02 from the
[published body-redeclaration repair](release-generator-body-hoist-promotion.md)
at `b131ac88647178a1eb3dbc6f34e44771d984dbd0`. Luna 6 High
implemented the native and public paths. The increment covers one
array formal with one object element selecting a flat object pattern
through a typed property. Fixed scalar elements and bare array
elisions are part of the admitted shape.

Sol 6.1 High independently accepted source
`42149063bcab0c6bddfc4a9c965106cf40f5a088` with tree
`017cf43ef4129f812474159ff39b5a17c2740cac`.

The original array assignment lets the engine advance and close the
iterator. Its selected property writes to a compiler-owned setter.
The setter saves that object and destructures its leaves before the
next iterator step. The existing call-time generator setup carries
the leaf values and private parent into the original generator body.
The checked guard reads that same parent at first resume, without
calling the property getter again. The stripped compiler still emits
the original signature and binding pattern.

The release baseline omitted the parent guard in native Source.
Public and browser Source checked an unrelated outer variable with
the selector's spelling. The actual runtime witnesses distinguish
both defects from the repaired behavior. The native, public/browser
kernel and native-kernel/public-writer mechanism traces agree on
partial closing, exhaustion, call-time getter order and original
error identity. A nested getter error wins when both it and iterator
close throw. A return before first resume retains setup effects and
skips guards and body.
[ECMAScript IteratorClose](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-iteratorclose)

This increment leaves nested/default/rest patterns in a crossed
signature, typed discards in this new shape, multiple projections or
iterator levels, formal/body overlaps on this path, and ordinary
callable iterator crossings open. Earlier accepted generator
families remain covered by their existing tests. Broader composition
and guidance remain under TB-04.

## Independent acceptance

Fresh canonical `make check` passed on its first attempt. It covered
2,173 Rust tests in 59 groups, 1,755 JS and Lykn tests with 93 steps,
and 486 documentation tests. All six cold M6 populations and 20
delivered byte comparisons passed. The browser bundle measured
76,771 gzip bytes against the 81,920-byte hard limit. Public, browser
and fragment checks passed with three tests and four steps.

The actual isolated kernel transport test passed from an empty Deno
cache with 84 positive module evaluations across 21 fixtures, two
assertion modes and two backends, plus the strict `arguments`
compile-negative. The independent audit matched 16 Source executions
and eight actual native-kernel/public-writer executions. The audit
verified the exact selected object even after changing the property
getter's return value, the encoded property key, and the original
error when iterator closing also throws. It also verified anonymous
async generator resume rejection and cancellation through the
original promise path.

The first independent Source replay placed a typed scalar immediately
after an array parameter. The native reader interpreted the colon as
a method on the preceding parentheses. The replay moved that scalar
to the first formal and kept the iterator geometry and expected
observations. The original input and rejection remain in the packet.
The nearby default-bearing iterator signature retained its held path.

GitHub verified the accepted task branch `codex/adt-typed-boundaries-17`
and release `b131ac88`.
[Accepted task commit](https://github.com/lykn-lang/lykn/commit/42149063bcab0c6bddfc4a9c965106cf40f5a088)

## Replay evidence

The [replay packet](generator-iterator-projection-replay.tar.gz) contains
1102 files, verified byte-for-byte after extraction. Its SHA-256 is
`385e0464962295550d3e4abfae65b38c549da5302dc6b891ef115b4ac8c0f058`.
Start at `cdc/review.md` for the commands, results and acceptance rows.
The packet includes the cold-cache inventory, original release
reproductions, and original failed authoring or validation attempts.
