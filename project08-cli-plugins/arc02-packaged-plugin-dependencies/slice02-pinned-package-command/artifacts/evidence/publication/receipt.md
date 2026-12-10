# Actual JSR publication receipt

Published package: https://jsr.io/@lykn/plugin-fixture@0.1.0.
Public metadata records creation at2026-12-10T01:21:14.758417Z
(Chicago2026-12-09). This is an actual registry artifact, not the earlier dry-run.

Root performed only the explicitly approved package creation and normal reviewed
`lykn publish --jsr` from examples/plugins/package-provider. Root attests official
JSR creation initially showed zero versions, the recorded native PTY wrapper
exited0 with successful authorization/publication, and the official browser
independently displayed publication success. Its preceding redirected invocation
exited1 before authentication: `No means to authenticate`. This was a terminal
transport failure, not a rejected payload or a successful upload.

Original ignored source receipts are target/lykn/arc02-s02/
jsr-publish-approved-01.log (SHA256
7bdc999fff386e0a9b1d475d12b3f19c716e2cc2ad4c6f25c81c4ad1ac0dadef)
and jsr-publish-approved-02.log (SHA256
20ff5b7fc064f230149c4e13796f95bc8773a3cb5fbfda473f1b88a8dff14039).
The second contains an ephemeral device authorization URL/code. Raw bytes stay
ignored; CDC hashed but did not print or copy that authentication-bearing log.
This narrative is explicitly a root-attested publication receipt, not a claimed
redacted transcript or reconstructed original command output.

Unauthenticated public GETs returned200; original [package JSON](package.json)/
[headers](package.headers) and [version JSON](version.json)/[headers](version.headers)
are copied unchanged. CDC independently read those primary public receipts.
Package JSON SHA256abc041f3228b8a4a516ef840a6269670b82e1e1eecd24cda301b52e9e87e50aa;
version JSON SHA256f6e60b4ca95c770a510db716c27d4ef325313a7cff894a46c6490ca8a20da0ea.
Both public exports remain .→./mod.js and ./cli→./cli.js. All13 manifest entries
are present. Eleven file hashes match the approved local inventory; the two
disclosed normal transformations are .build-stamp and cli.js. The normalized
CLI is1223bytes/SHA2566af7ff39f3db1c68e889e3e7453c756c227577e94ff70b68b24d1fb8c6a86d12;
moduleGraph2 names jsr:@std/path@1.1.4 in place of source alias path-util.
The actual public total is7088bytes. No source recompilation at the consumer is
claimed or required for those published compiled files.

Root returned the exclusive source/index lease clean at
bbacd5506930ca632df1afd80a4a7df9baf5b634. CDC revalidated source/ref/binary
identities against the proposal, froze/cmp-verified that binary under owned
/private/tmp/lykn-arc02-public.gXEfgq, and began an independent separate consumer.
Its first real normal `plugin prepare fixture-tool` exits0 and generates a lock
whose metadata integrity matches the exact public version JSON above. CLI graph
locks @std/path1.1.4 and @std/internal1.0.14; further actual runtime/contrary
controls and all final S02 closure remain pending in their verification record.

No additional package/version, source push, CI job, release or merge is
authorized. The prior identity-only and404 observations remain historical.
