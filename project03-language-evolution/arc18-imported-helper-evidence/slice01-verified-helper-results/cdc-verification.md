# Independent checks · M2 implementation

Luna 6 High CC worked in separate native and Public contexts. Sol 6.1
High CDC authored a second corpus, checked both worktrees and traced
the native projection failure to its downstream use. The coordinator
also ran the combined checks. See the [review history](cdc-retrospective.md).

## Pins and evidence

Public `31950a46f4188c543f3be5516705148798f47604` (short name
`31950a46`) is incorporated in compiler
`6f2774dd9334347ab28066280d5d21c33db54060`. The native executable used
for the final independent replay had SHA-256
`bcf4c5bfc66c695c671ece028fd0740e96062a1cc90bdb95becab8e94a950163`.
Check its five source hashes with `lead/native-pre03d.sha256`. Rebuild
the executable locally. No review binaries ship in the packets.

| Probe | Observation |
| --- | --- |
| CC focused | 8 native closure and 62 parametric tests, 29 JS tests. Workspace fmt and Clippy passed. |
| Native CDC | 321 CLI observations apiece for checked and stripped producer inputs. Each exercised checked and stripped consumers. Both paths checked 13 malformed producers. |
| Differential | All 20 focused checks and 71 lexical checks met expectations. Both inner shadow and subsequent outer invalidation are tested. |
| Public CDC | 86 observations per combination of source and browser-platform ESM with mutable and frozen owner. Each includes 36 branch, value and import cells and 44 executions. Both profiles also passed the six focused differentials. |
| Coordinator | In both native modes and both JS entries a forwarded call with two `do` arguments printed first, second and paid once in order. The counter printed paid and zero. Explicit declaration consumers preserved the callable and singleton. |

## Interpret the mismatches

The broader probes deliberately included unimplemented expectations.
Keep **16 mismatches per native sweep and five per JS sweep** in the
record. The replay script counts them. They have two causes.

- The general checker can accept an ordinary foreign result, a copied
  shape or a shadowed callable in an open match without a fallback.
  The stronger typed tests reject those sources. Native does require a
  fallback on an explicit `:any` formal. Public still accepts its omission.
  The ordinary foreign ESM client with an explicit fallback took the
  foreign branch. A neighboring declaration cannot enroll a JS file as
  a verified producer. General open-match enforcement remains outstanding.
- Calls with opaque argument producers, including a typed let around
  those calls, fail conservatively. The native route also rejects reliance
  on an ordinary formal whose runtime check can be erased. Checked Public
  admitted the typed-caller witness. Both paths admit the independent
  ordered-effects example with statically proved argument results.

These cases delimit the supported claim. A checked helper application
has a proved source and current product, a lexical reference and proved
actuals. There is no guarantee for arbitrary open values or every call
form. See [composition](../slice02-composition-and-teaching/closing-report.md).
