# CDC-operated immutable C05 finite-only observation

Date: 2026-12-16. Candidate manifest SHA-256
37c82cc9f4f2ee3cc9b33a25a59c86db400727c080fd5344f16fefd1e1deeef4.
Whole C05 remained blocked. Independent finite-only release review SHA-256
35c68b11e152de186de2252927f30a2a04cf8b7b8f01e6d0003ab9b1d9b11ebb
explicitly permitted ONLY one finite POST on each fresh mode page, never
Connect persistent or Drain. No full-C/HF/HB acceptance or source correction.

## Actual owned server and HTTP graph

Port 8115 was free (native lsof exit 1) before start. Cwd:
/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/source-workspace.

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/streams05-finite-only/server-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config ./project.json --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/source-workspace/target/lykn/build/htmx-fixture,/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist target/lykn/build/htmx-fixture/server-streams.js
```

Unified session 48707, actual Deno PID 47780; output Listening on
http://127.0.0.1:8115/. No separate exact startup wall-clock was captured.
All 56 manifest entries matched before startup and after shutdown, exit 0.

From that same cwd, real served-graph check:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/streams05-finite-only/http-check-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config ./project.json --allow-import=127.0.0.1:8115 --no-npm http://127.0.0.1:8115/browser/streams-esm-entry.js
```

Exit 0; stdout empty, stderr three actual loopback downloads: ESM entry,
upstream ESM and streams observer. This resolves real served imports, not
browser execution or useful type checking. The check auto-created an
UNMANIFESTED deno.lock in the frozen workspace; see qualification below.

## Root-owned native observations and exact cutoffs

Root used fresh visible IAB tabs, reported Chrome 158, clicked Run finite POST
once per mode, no persistent/Drain, no reload/retry and no returned error/warn.

| Mode | Actual run ID | Root exact cutoff | Subsequent native archival read |
| --- | --- | --- | --- |
| Classic tab 115 | f9cee9ad-efd3-423c-aebd-ea3c906cc801 | 42 | 43, JSON SHA-256 3b9a9ff77ddbaa4d8854479508b056c5303a1524b648094af61ac5cab5d4315f |
| ESM tab 117 | 2904ee9f-74b3-432a-9ea2-7b4bc10b8ae9 | 79 | 80, JSON SHA-256 5704167401be88eedc5d204414362c3cdef0760a176b5084966a14c0f380665d |

The root IAB receipts are SHA-256
1f58a145286f66ae74a24980c9c8ae84d8f6b55e223674219a26d8cfda3621c6
(classic) and
a27f593a1d27889fd1dbfd8d660efba1f87e90a273a7e91e0834739b273f70ba
(ESM). Raw subsequent HTTP 200 captures used native curl --max-time 5,
--dump-header and --output; each exit 0. They are not relabeled root cutoffs.

Both modes observed finite-one with actual separate held control and indicator,
real server hx:release frame, one source finally, released/settled ACK, then
finite-two on the same response before EOF and terminal ended/aborted=true,
terminalCount=1/sourceFinallyCount=1/state=second-swapped. Classic server
sequence 25 held ACK ->26 release ->29 finally ->33 released ACK ->34 second
frame ->38 ACK ->39 EOF ->41 terminal receipt. ESM sequence 62 held ACK ->63
release ->66 finally ->70 released ACK ->71 second ->75 ACK ->76 EOF ->78
terminal receipt. Actual finite Accept was text/html, text/event-stream.

No actual native DOM hx:release dispatch was observed; that remains an explicit
oracle gap for final correction. Café belongs to the untouched persistent route
and was not exercised. No persistent/cursor/Drain/full-client-drain or overall
streams-complete result is claimed. Independent reconciliation SHA-256
5924728bcb5591006bf3da2d7c09e87723ad4bdc4dd85e20ae2377ebb4fa412c
confirms only this finite sub-witness with those limits.

After root release CDC stopped its owned session with Ctrl-C, exit 130;
subsequent lsof found no listener (exit 1). No identified source/output/upstream
byte changed; the post-freeze generated metadata addition is separate.

## Post-freeze metadata qualification

The real HTTP graph check created source-workspace/deno.lock, SHA-256
ba1e6aa9ac847902bc148e2f29811f6e3c3d851fc0498e697aa2dfa441ec0447.
It contains only the three served HTTP module digests. The server had already
loaded before the check; these served modules and original 56 entries match.
This added file was not in the declared manifest. Do NOT claim the entire
workspace inventory stayed frozen. It is preserved as an actual post-run
output, not silently removed or retroactively added to the original manifest.

The analogous A HTTP check created fixture/deno.lock, SHA-256
ff846e102d1e9367b3f92274981d5535aa770aaca11a9b2bd48fb181db5f8eb8;
B's later 26-entry manifest explicitly includes that inherited file. No runtime
behavior or object identity is inferred from lock metadata. This was a CDC
execution mistake. Future checks use explicit owned --lock paths (actual Deno
help supports them), plus complete before/after inventories and manifest checks;
no no-lock bypass or source mutation. CRC independently reconciled the scope.
