# Filesystem read pre-composition evidence

The exact clean candidate is `f7aaf37a161a698f4f6ce32731add4bd181c88dc`,
tree `f7a5faf0c9d2ddecf495b3eebf08c3fc5374620d`, based on accepted
schema/producer `5af89fb9`. The [14-path source inventory](source-sha256.txt)
has SHA-256 `1531e4c8bd8bb72bbcaecb32f7211dbdfead13b53121009d73aaaef3b176497d`.
All hashes matched before and after the committed gates. Root owns the
source commit. Independent composed RF acceptance remains open.

## Scope

The opt-in `fs-workspace.json` selects the real `lib/fs` and
`lib/named-options` packages. The ordinary workspace is unchanged.
`read-file` requires a path expression, defaults to text and awaited
async, and accepts literal text/bytes and sync/async choices. The
companion emits the selected direct lexical Deno call with the original
path once. Async emits explicit await in the caller. The macro does not
change the caller signature or add a runtime helper.

The source guide `docs/guides/19-filesystem-macros.md` and standalone
source example document local staging, explicit alias,
and bounded read permission. The example printed `Hello from Lykn.`.
The no-library control printed `42`.

## Gates

- [Cited paths](receipts/p15-fsread-committed-cited.log) passed for
  66 documents and 601 historical census citations.
- [Full offline check](receipts/p15-fsread-committed-make-check.log)
  passed 1809 Lykn tests across 117 steps and 491 documentation tests.
- [Committed read harness](receipts/p15-fsread-committed-harness.log)
  passed. The [cold read proof](receipts/cold-read-proof.tar.gz)
  retains three fixtures across native checked, native stripped and
  public compilation, nine successful runtime paths, eight invalid
  cases on each compiler, and one browser-adapter rejection.
- The matrix covers all four read selections, defaults, reordered
  options, synchronous and async callers, and once-only path effects.
  Host missing/denied errors were observed in both modes with
  bounded read permission. The lexical Deno mock received the calls
  and preserved the thrown error identity.
- The [producer proof](receipts/cold-producer-proof.tar.gz) retains the
  real staged package, command receipts and manifest snapshot. The
  emitted consumer code contains no runtime helper or companion import.
  Native macro errors report 0:0 and public errors identify the macro.
- Source format, lint and staged source checks passed. See
  [source check](receipts/p15-fsread-source-check.log) and
  [receipt hashes](receipts-sha256.txt).

## Attempts and limits

The [earlier attempts](receipts/earlier-read-attempts.tar.gz) retain
the initial successful read proof, the added async host-error checks,
and the replay after renaming the manifest from `fs-read-workspace.json`
to `fs-workspace.json`. The earlier inventory and logs remain available.
The source formatter initially rejected an unmatched parenthesis in
the harness, which was corrected before execution. An unstaged
standalone check in the sandbox reported `Operation not permitted`;
the actual staged checks succeeded with local subprocess access.

The immutable Arc01 compiler is `ee3ee6e4`, SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Native esbuild 0.25.5 is source
`ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
The host was darwin/aarch64. The two pending sync-caller sources are
frozen for composed lexical validation. Arc01 is not an await-policy
oracle. No RF row is closed until the accepted Arc02 compiler and
this source are linearly composed and independently replayed.

## Replay

```sh
CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check-cited-paths
CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check
"$COMPILER" build
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  tools/fs-read-test.lykn -- \
  "$COMPILER" "$COMPILER_SHA256" "$ESBUILD" "$ESBUILD_SHA256"
"$COMPILER" run --no-prompt --cached-only \
  --allow-read=examples/surface/fs-read-file.txt examples/surface/fs-read-file.lykn
```
