# Named-option schema CC evidence

Luna 6 High CC worked from accepted producer
`3bd322475ab881060020eeb11b3913c3fe7ec284`, tree
`d4cbd80f7f0fc469072ce08ccff82b32c8c5d4da`.
Root froze source candidate `e35321d0bb1eb852ae2c39bf0bc107a073829a39`,
tree `9c4d1b493f500841ac5ca1bb547e18e1459a373a` in
`lang/.worktrees/named-options-fs-producer`. All 19 source hashes match.
Independent Sol review remains pending.

## Scope and proof

`lib/named-options` is the only new permanent library. Its private
`Required` and `Choice` roles are constructed by ordinary checked
`required` and `choice` functions and consumed by `parse-options`.
The parser validates the schema once, retains required AST objects by
identity, returns choices as strings, and exposes supplied key order.
It rejects malformed pairs, unknown and duplicate keys, missing required
values, shifted keyword values and invalid or dynamic selectors.

The harness copies the authoritative helper into a disposable source
root alongside two independently authored fixture companions and an
unrelated ordinary package. The explicit Apache manifest selects only
the helper and the companions. The accepted S01 producer builds and
bundles that selection. Only the two staged macro packages move into
the consumer location. Neither emitted program imports the helper or
the companion.

- 2 relocated consumers, 5 positive macro invocations, 4 successful
  native/public compile-and-run paths.
- 25 negative cases on each backend, comprising 9 file, 7 palette and
  9 schema cases. All 25 native compilations fail without an output
  program. All 25 public expansions fail without an emitted program.
- The file probe uses required `path` and `data`, `format`
  `text|bytes`, `mode` `sync|async` and `if-exists`
  `replace|error`. Defaults are `text`, `async` and `replace`.
- The palette probe uses `foreground` and `background`, `blend`
  `normal|multiply|screen|Screen`, and `coverage`
  `opaque|translucent`. It also distinguishes `Blend` with
  `Warm_Cool|Warm-Cool`, and `foo_bar` from `foo-bar` with
  `A|B`. The case-sensitive defaults and explicit selections are
  checked in the emitted result.
- Both callbacks check the parsed order and raw node identity against
  the original arguments. Runtime event traces check once-only
  evaluation in caller order, including reversed expression pairs.
- Schema negatives cover duplicate names, empty or delimited names,
  empty, duplicate, nonliteral or damaged choices, invalid defaults
  and an invalid role. The file and palette negatives cover malformed
  pairs, shifted values, unknown/duplicate/missing names and invalid
  or dynamic selectors.

Native callback errors identify the operation and option but report
`at 0:0`. The public compiler reports the macro name and message
without a source span. No precise callback location is claimed.
No filesystem operation, host permission behavior or await generation
is implemented here. A future `lib/fs` can select itself and
`lib/named-options` in its explicit root manifest.

## Receipts

The [source inventory](source-sha256.txt) has SHA-256
`58850039e5ccd208fa5703d7d74316a825e55b11529fb29bbd7e89b72f4d14c1`.
The [receipt hashes](receipts-sha256.txt) cover the raw logs and archives.
The [cold fixture proof](receipts/cold-fixture-proof.tar.gz) retains the
actual source snapshot, producer receipt, generated outputs, native
command receipts and public outcomes from
`target/named-options-tests/dea871c2-ec9e-4e61-bca7-5bd4ded79172`.
The [producer regression proof](receipts/producer-regression-proof.tar.gz)
retains S01 workspace `208c7e00-500e-43a4-bb97-fd6347c13165`.
Both cold harnesses and the pinned ordinary build exited 0.
The full offline `make check` exited 0 with 1809 Lykn tests across
117 steps and 491 documentation tests. Source format, lint, syntax
checks and hash verification passed.

The [earlier attempts](receipts/fixture-attempts.tar.gz) retain
`b92fc3a8-ecac-4362-b780-cf0a8f3bf5d0` and
`db2821e0-95f2-44c9-a4f8-92ccb705c657`. Attempt 01 failed after
positive runs because the harness's value-form try returned undefined.
Explicit returns fixed the harness. Attempt 02 passed before the
additional malformed-schema controls. The final cold proof includes
those controls. An earlier standalone check of an unstaged consumer
reported `Operation not permitted`; the actual staged consumers
compiled and ran on both backends.

## Replay

Use the accepted Lykn 0.6.0 compiler from source
`ee3ee6e42f984605b121e0e45bed2694ef76b463` with SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Use native esbuild 0.25.5 from source
`ea453bf687c8e5cf3c5f11aae372c5ca33be0c98` with SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
The recorded host was darwin/arm64. Supply the approved absolute paths
as `COMPILER` and `ESBUILD` and their hashes as the corresponding
shell variables.

```sh
"$COMPILER" build
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  tools/named-options-test.lykn -- \
  "$COMPILER" "$COMPILER_SHA256" "$ESBUILD" "$ESBUILD_SHA256"
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  tools/companion-producer-test.lykn -- \
  "$COMPILER" "$COMPILER_SHA256" "$ESBUILD" "$ESBUILD_SHA256"
CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check
```
