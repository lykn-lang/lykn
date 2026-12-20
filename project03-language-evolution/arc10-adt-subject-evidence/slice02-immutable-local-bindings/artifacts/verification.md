# What the immutable-name proof buys us

A program constructs Value(23), gives it a second name, then handles
only Value. Running that path prints 23. It cannot tell us whether the
compiler checks Fault. The [new native decisions](routes-after.tsv)
reject the program whether the initializer selects the handled or
omitted case. The [old routes](routes-before.tsv) record both outcomes.
The complete program still runs. Nothing in this rule narrows a subject
to its constructor's observed case.

## Why lexical identity matters

The compiler marks qualified call occurrences after macro expansion. A
copied syntax tree retains the occurrence, even when several expansions
share a location. The existing owner resolver associates the validated
case with that occurrence. A local binding has a distinct root, path and
slot. It can alias an existing origin without creating another instance.
Reads through another name share the relevant escape state. A different
constructor invocation starts a separate origin. The representation uses
nonzero integer storage for the two optional occurrence IDs. This kept the
previous enum layout within Clippy's limit without a lint exemption.

The [expansion controls](expansion/after.tsv) include two expansions of
the very same macro. The receiver in the first is a local object. The
second uses the real type. There must be just one missing-case diagnostic.
The synthetic location remains 0:0. Location quality is separate from
identity. The [baseline](expansion/before.tsv) exercises the original
runtime behavior and both parameter-shadow controls.

For a call, the compiler observes argument evaluation separately from
execution of the callee. In `(sink x (match x ...))`, sink has yet to
receive control. In `(sink (escape x) (match x ...))`, escape has already
run. Capturing a local through a deferred function, including an access
through a member, drops evidence. A parameter with the same spelling
leaves the other binding alone. A payload write never proves the current
type of the field. Escapes, unsupported subjects and unqualified layouts
remain outside this new guarantee.

## Migration decision

The repaired baseline is [documented here](census.md). Comparing the
initial frozen compiler (SHA-256
`f989e90f19bd9afa48a49e6f9cb304b2338e0d0282f3ce847c8b1f047c0989b4`)
with the frozen input set preserved 387 accepted and 43 rejected source
files. All 976 extracted source texts matched. All 945 previously emitted
modules matched byte for byte. All 31 existing rejects remained rejects.
83 diagnostic streams only reordered whole diagnostic groups. No source
migration or warning exemption was required. The extraction on the paired
commits [replaces one block and adds two](paired-delta.json). All three
new texts compile. The optimized CLI compared with that new snapshot
reproduced 430 checks and 978 documentation outcomes, including all
947 emitted modules, with only 68 reordered diagnostic streams.

Independent review of `85599f0e` then found a completed function-local
binding that lost its active capture identity when a nested function was
introduced. The enclosing declaration list includes both future names
and already initialized names. Only a still-pending declaration may mask
the inherited origin. The [eighteenth boundary case](independent/replay-escape-boundaries.lykn)
and a permanent native regression cover the difference.

The corrected `c63d5f8b` CLI, SHA-256
`1947b994c9bf0700ee9d34596c034e49860a44d781674f7231c86c9357675bb0`,
repeated both comparisons. The original 430 + 976 and revised 430 + 978
populations had zero material differences against their respective
baselines. Only diagnostic order varied in 78 and 81 documentation
streams respectively. The checked package, expansion, reader and route
receipts reproduced byte for byte. Use this corrected compiler for S03.

## Reader and delivery evidence

The [real package gate](package/after.tsv) rejects partial code during
both build and a clean dist. The complete consumer prints `value 23`.
The [native Book driver](book-negative.lykn) uses both diagnostic
specimens verbatim and two further position controls. All [12 checks](reader/native.tsv)
name Collected. Two draft compile-fail fences initially failed because
the chapter harness calls the JavaScript compiler. Keep these two native
examples readable as text until S06 verifies strict Public and restores
the executable annotations. The compiler route distinction is explicit
in the lesson. See the [paired contributor receipt](reader/baseline-receipt.md).

## Replaying the independent controls

Use a scratch root containing fixtures/ and target/, an exact Book checkout
at book/, and the compiler workspace after its normal build. Compile each
[Lykn driver](independent/) with the pinned CLI. Run the result under
Deno with the workspace project.json, cached dependencies, scratch read
and write access, and permission to invoke the CLI and Deno. For immutable,
escape-boundaries and book the arguments are scratch root, CLI, Deno,
workspace and phase (before or after). For repair-preservation the last
two arguments are repair-before or repair-after followed by workspace.
For the reader controls run make-book-request with the scratch root first.
Supply target/book-doc-request.json to the real s25_extraction_request_report
test via LYKN_S25_DOCTEST_REQUEST. This intentionally extracts both the
lisp and text demonstrations. Use [the review](../cdc-verification.md)
for the final decision, separately from [the development snapshots](independent/prospective-replays.md).
