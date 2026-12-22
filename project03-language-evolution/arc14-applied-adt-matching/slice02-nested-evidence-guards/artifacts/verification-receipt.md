# Slice 02 candidate verification

Compiler `09e7f233a07c4e652e27029fed807b29d1fc4b3c` on private
`codex/p03-a14-s02-nested-match`. Book `92919b4` on private
`codex/p03-a14-s02-nested-match-book`. Release binary SHA-256
`c4af77a80b57ca645ed0158df99206f1f0df64b85eb300589fc471a75102a46d`.
Public, embedded and staged expander SHA-256
`204babdb15f86bccf7db52d91a872cc08a4af2994ac64e0c2c48dd48e1fd55ee`.

## Nested coverage and guards

- Real workspace and staged replays used 31 Lykn sources through five
  routes and both producer profiles. Each matched 310 oracles. After
  sorting warning lines from successful compiles, the 310 route
  observations were identical.
- The complete nested example prints `0 g`. The incomplete match
  reports `Result:Ok -> Option:None` in native and
  `Result:Ok Option:None` in Public. Wrong concrete sinks, wrong
  nested owners, correlated product and recursive gaps, and constrained
  literal gaps reject. Unknown nested host values retain their fallback.
- A failed guard can change what a later arm reads. A primitive captured
  by the original arm keeps its captured value. A [named opaque guard](opaque-failed-guard.lykn)
  that writes an ordinary case invalidates its later numeric use.
  Selecting a frozen `Option` preserves its own scalar and prints `7`.
  A writable child under a frozen outer can still change and loses its
  concrete payload evidence.
- The in-app browser matched all 11 cases using the real classic
  bundle from `lykn build --browser`. The retained Slice 01 replay
  exercised 48 witnesses and 380 observations, with 287 passing oracles.

## Recursive check cost and route limits

Caching exact usefulness queries within one match reduced the depth-32
[generated frontier](recursive-frontier-generator.lykn) from 2,503 ms
to 464 ms in the coordinator's optimized CLI measurements. The promoted
check on the same witness was 13 ms. These are wall-time observations,
with concurrent tests during the final candidate run. The independent
check also completed, in about 0.22 s. This records the remaining cost
without making a performance claim for deep emission.

Native direct local formals have an inherited narrower proof envelope
for nonliteral guards. The [typed formal witness](pure-formal-typed.lykn)
fails the checked return proof on both promoted and candidate builds.
The [wrong-sink witness](pure-formal-bad-sink.lykn) with no return
annotation retains the old absence of guarded-formal payload proof.
This limit is distinct from the proved local value guard cases.
[Direct throw in a guard](../../../../backlog/discoveries.md#d-2612-gthr--direct-throw-in-a-match-guard-emits-invalid-javascript)
remains an open inherited emission defect.

## Integrated gate and Book

`make check` passed on the exact compiler commit, including build,
format, Clippy, compiler tests and 495 documentation examples. A fresh
`lykn dist` from that binary matched the replayed stage apart from build
timestamps. The scoped Book gate used the same binary.

The five paired sections teach the nested result, missing inner case,
and ordered guard fallthrough. The scoped native test passes 38 fences,
with four intentional skips. HTML and EPUB built. EPUB integrity
passed and both formats contain the explicit nested lesson anchor.
The in-app replay followed §5.5's link to the new §10.8 lesson.

## Browser budget

Pinned `make bundle-size-check`, Deno 2.7.7 and esbuild 0.27.4 with
the frozen lock measured 100,530 gzip bytes. The 98 KiB limit is
100,352 bytes. The recipe exited 2 at 178 bytes over. This gate holds
the slice open pending the Operator's budget decision.

## Iteration 04 disposition

The 98 KiB result above records the hold at the technical candidate.
The Operator subsequently approved the temporary 108 KiB cap. The
[final size receipt](browser-size-close.md) records both passing runs
against the private close candidate and the unchanged bundle size.
