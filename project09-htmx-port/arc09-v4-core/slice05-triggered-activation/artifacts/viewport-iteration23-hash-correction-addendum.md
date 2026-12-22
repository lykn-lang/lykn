# Iteration23 hash correction addendum

This addendum corrects only the **Unchanged receiver inputs** paragraph in
`author-return.md`. The original return is preserved byte-for-byte; its SHA-256
remains `cfab23201032c259eabb400589e0470d9b26355ec5a4c963f686dc1439fddeca`.
No source, generated output, protocol, or browser action was changed or rerun.

## Fresh direct hash read

From the assigned source worktree
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`,
the exact command was:

```sh
shasum -a 256 examples/htmx-v4-host/fixture/trigger-viewport-server.lykn examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-viewport-server.js examples/htmx-v4-host/fixture/trigger-viewport-protocol.lykn examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-viewport-protocol.js examples/htmx-v4-host/fixture/trigger-viewport-index.html examples/htmx-v4-host/fixture/trigger-viewport-prelude.lykn examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-viewport-prelude.js examples/htmx-v4-host/target/lykn/build/htmx-v4-host/controls-reader.js
```

The native command completed with exit 0 and printed:

```text
996389ef4672a9277ccbb80f5c7f9616b31fa5ce17b81bfae7decb7661efc822  examples/htmx-v4-host/fixture/trigger-viewport-server.lykn
7d903a106351233d43428a8fe87a47179b2b64a62bcdcd38c6fd5bea9ff43b24  examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-viewport-server.js
9a9ad7a4accfd377b2700b6da161dc7a927c52d9ce6a7e543ecfd79e8cbaa128  examples/htmx-v4-host/fixture/trigger-viewport-protocol.lykn
6e30d9132979f3a98ba0b41c5be6354cc8916dcd9792da25aa0f1ed4a632a0d7  examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-viewport-protocol.js
9658952eb06be0db5422088efac2e29b426486995c9c1e4b5bac59679574b6b4  examples/htmx-v4-host/fixture/trigger-viewport-index.html
b6c357afac87893a17735e52364ba94d374f60089530738d9b45a55deaca5c54  examples/htmx-v4-host/fixture/trigger-viewport-prelude.lykn
817a90c247cfd21f10cd2c9abcbfe8bb51dc69e14d3bd260ba8b730009127f35  examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-viewport-prelude.js
ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554  examples/htmx-v4-host/target/lykn/build/htmx-v4-host/controls-reader.js
```

## Reconciliation to the retained protocol

These six protocol inputs exactly match the retained instrumented-run manifest
`/private/tmp/lykn-p09-s05-viewport-exit22.hoalShzy/inputs.sha256` (manifest
SHA-256 `403a0b3dbe3e1bc075a7cc5c170322c92dc83cc7846783fa0c842f224520ddb4`):
viewport server source/output, viewport protocol source/output, viewport HTML,
and controls reader. That retained run's raw receipt records actual command
exit 0 and the protocol vectors. The prelude source/output also match the
canonical22 values directly rehashed above; they are not part of that six-file
protocol manifest.

The earlier return's incorrect hashes came from the command having named the
parallel `trigger-timed-*` files instead of the accepted `trigger-viewport-*`
protocol inputs. Those timed files are distinct fixture paths; their hashes
remain as historical raw output in the original return. This correction is a
path/input attribution correction only. It does not alter the preserved
protocol03/04 exit limitations, the instrumented run, or any browser claim.
