# Final macOS source/gate applicability —6884

CDC independently ran unchanged NO_COLOR=1 make check on clean
6884d0a65aa9f72877a3fb3047ac13cad48f7542, exit0. Original make-check.log is
copied verbatim, SHA256
2e3eecd250dceb271105720892e44efce758a83d4350446c9df115a521c2104d.
It includes library104, binary233, M6macro14, local override15, permissions16,
language1217; JS1578/67steps; docs482. Selected populations have0failed/ignored/
filtered. Docs15nonselected blocks/nine empty files remain separate. No warning
lines. External Mycelium render.lykn existed before this run; its DD53 single-
compile wrapper reports pass. No full Mycelium/Deno2.3/Windows claim.

Only the frozen/cached warm test changed from41a5. Native git diff excluding
that Rust harness returned0 for all other source/docs/config/assets. After the
gate, native cmp of target/release/lykn against the frozen actual-public41a5
executable returned0. Both SHA256 values are
0f90c818f3cec4a3a803684ca41336d0bf4f50c4363b3dc6ad4a5f486be1d202.
Thus [actual41a5 public executions](../public-final-41a5/receipt.md) apply to
identical final product bytes. They remain41a5 executions, not relabelled6884
runs. Source task stayed clean6884; release82 and Arc01dacb stayed unchanged.

C03 doer fresh-outer-cache target15/15 is copied separately, SHA256
1b1ef2b650c51f0cc3a9469d73300ea36067cc2a73c91d80fe72a3ac922e7f92.
Its first14/15 attempt is retained, SHA256
86904040d858ff7d160cddba5e937d63d7fa03a34201eeede3c8bb91d40558be:
two later calls initially omitted the owned per-test cache; now all share it.
The original formatting-only failure is retained, SHA256
04cde46914eace6f736f90c9f6de726174784d7506426ef1c9bff9a38ec670c2.
Final doer format/Clippy passed; CDC full gate includes both independently.
No C03 doer full gate is claimed. Earlier warm-green/cold-failure records remain.

The approved fresh reviewer independently rehashed the original CDC gate and
both executables, checked non-test source equality and read recorded native/
local/JS/docs summaries; no gate replay. It found no source or workflow blocker.
Actual Linux approval/execution and final fresh assembly still remain open.
