# Read handoff portability

The clean producer candidate is `5b91fce203670215b62160616c941a14ac82ca24`,
tree `516c4dd0779529b5910af4283acd67858a53a952`. The three changed paths
are listed in [handoff-source-sha256.txt](handoff-source-sha256.txt).
The inventory SHA-256 is `1bccafcc4fffb1d72f6ecebb400c1ca2064ff4d90c59bbd7719f77b385e105d4`.

The guide and example now use `target/fs/current/fs`. The guide accepts the
actual compiler source identity and host platform, records the approved
esbuild source identity, and describes explicit lexical await authority.
The harness takes compiler path, SHA-256, source ID, esbuild path and SHA-256,
and forwards them to the real producer using `fs-workspace.json`.
The filesystem macro source is unchanged.

[Validation receipt](cdc-handoff-portability-validation.log) records the
clean source pin, compiler hash, harness source check, both Lykn format
checks and Git whitespace check. All exited 0. The prior pre-composition
compiler source was `ee3ee6e42f984605b121e0e45bed2694ef76b463`, with binary
SHA-256 `761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Prior behavioral receipts remain in [cc-results.md](cc-results.md) and the
separate pre-composition evidence. They do not establish lexical rejection.

## Pending composed oracle

On the accepted composed compiler, run the harness with its actual binary
hash and source ID. It stages the selected real packages, then tests three
runtime fixtures across native checked, native stripped and public paths
(nine runs), eight invalid option cases on each compiler, and browser refusal.
For each of the two frozen sync-function fixtures (default mode and explicit
async), the harness requires native checked and stripped failure with
`await is not allowed in synchronous callable` and no output, plus the
same public diagnostic and no emitted output. These final checks were
**not run against Arc01** and are pending composed execution. The source
check and formatting receipt do not demonstrate these behavioral results.
