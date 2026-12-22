# Iteration24 real server proof and remaining host boundary

Source is clean commit 7abc072559251ad24559310695e30dd374902b58, parent
fbe2be6e09368e6c81750d2d4548fc0f8f7d84ad, tree
30e8ec1d569929122b3140ad4df7613a5a2c3eec. The sole source change is the
approved viewport server static-response annotation promise→any.
Server source/output SHA-256 are
62cdba877adaef171b23ade8968eb9bf61bd8993c03cde92df52fee742c1d20b /
37f234af7f1961ef419b8273dd0ed2c22b55eb3788308799fb696caaa70653c4.
Original distinct CRC gave source-only clearance before either launch.

## Exact staged inputs

Both receivers used cwd
/private/tmp/lykn-p09-s05-viewport-stage24.2jc5wUI1/root.
The parent root-tree.sha256 lists39 real input files, SHA
64d709b9a6f0680d2885e17fcc0a4f19daeec3af5e28b82be375a04bc0532758.
Initial physical inventory has39 files. Native verification against the prior
iteration23 manifest returned1 with exactly the two expected server pair
mismatches and37 OK entries. Those raw results are preimage-manifest.stdout/
stderr. The copied host remains source046c8009…f84302/output5a2bfa97…37c0e.
No product, package, IIFE, prelude, HTML, protocol, reader or entry changed.

Pinned Deno is
/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno,
SHA b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71.
All caches and new check lock live outside the frozen root. No Python,
replacement service/validator, synthetic observer or browser was used.

## One fresh real protocol

The protocol receiver launched with tty=true/yield1000 and returned live
session17772. Native lsof bound PID24723 to127.0.0.1:8258. Exact actual argv and
cwd are protocol/process-argv.txt and process-cwd.txt. It used the preserved
server-deno.json config, --allow-net=127.0.0.1:8258 and only three absolute read
paths: emitted server, emitted controls-reader and fixture/trigger-viewport-index.html.
Its CLI arguments were8258 and the staged root/upstream, root/candidate and
root/classic.js paths. DENO_DIR was this run's protocol/server-cache. Original
stdout/stderr are protocol/server.stdout and server.stderr.

The first actual passive /health returned HTTP200 and
{"attempts":0,"arrivals":0,"controls":0,"runs":0}. No view/receipt preceded
the driver. The single actual client command, cwd as above, was:

```sh
/usr/bin/time -p env DENO_DIR=/private/tmp/lykn-p09-s05-viewport-run24.OW1CEKyV/protocol/client-cache /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno run --config server-deno.json --allow-net=127.0.0.1:8258 --allow-read=/private/tmp/lykn-p09-s05-viewport-stage24.2jc5wUI1/root/target/lykn/build/htmx-v4-host/trigger-viewport-protocol.js,/private/tmp/lykn-p09-s05-viewport-stage24.2jc5wUI1/root/target/lykn/build/htmx-v4-host/controls-reader.js target/lykn/build/htmx-v4-host/trigger-viewport-protocol.js http://127.0.0.1:8258 > /private/tmp/lykn-p09-s05-viewport-run24.OW1CEKyV/protocol/protocol.stdout 2> /private/tmp/lykn-p09-s05-viewport-run24.OW1CEKyV/protocol/protocol-time.stderr
```

Completed exec_command exit0, wall0.098486041 seconds, no session or trailing
shell command. The fast client PID was not separately retained. Original stdout
is126B, SHA868ffd9ba64b2f1d2aa55e8e211c4859bb69176fa8121a9f7b77a7816564adc7:

```text
viewport protocol passed baseline-apps=15 accepted-including-diagnostics=18 protocol-arrivals=18 app-negatives=15 controls=24
```

Native-time stderr contains real0.06/user0.04/sys0.01. Immediate passive health
was HTTP200 with33 attempts/18 arrivals/24 controls/runs12. The next full receipt
read is archived separately and includes its own25th control. This binds the
unchanged real protocol's15 baseline positives plus3 diagnostic arrivals and15
rejected app inputs to the new server. Prior failed/old-byte runs remain intact.

Root authorized three passive diagnostic views after that original cutoff and
archive. All three actual GETs returned200; original headers/bodies are under
protocol/diagnostic-views/. They were independent reads on the completed run,
without any additional application stimulus:

| Saved view | Run/case | Actual accepted target vector | Actual stages |
| --- | --- | --- | --- |
| threshold-three | viewport-run-0-0001 / threshold-crossing | [vp-owner] | full-1, quarter, full-2 (all threshold-prefixed) |
| repeat-two | viewport-run-6-0001 / intersect-repeat | [vp-owner] | repeat-first, repeat-second |
| threshold-two | viewport-threshold-skip-0001 / threshold-crossing | [vp-owner] | threshold-full-1, threshold-full-2 |

All use actual mode candidate-esm and nonce viewport-protocol-nonce-001.
The last view has3 attempted/2 accepted inputs because the existing duplicate
full-2 negative was rejected; the other scoped accepted counts are3 and2.
All three have failed=false/retired=false/failureRetirements0. Their global
app totals remain33/18. Following passive health is33/18/control28/runs12.
The final separate receipt read includes its own29th control and retains the
three actual diagnostic rows. It does not replace the original25-control archive.

Owned session17772 received Ctrl-C once. Actual write_stdin result exit1/^C
is retained as observed, with no inferred130. Subsequent lsof8258 was empty
exit1. The39-entry post-stop manifest check returned0.

## Separate all15 static routes and actual HTTP graphs

Fresh receiver8259 launched as session36171, actual PID26437. Exact actual
argv/cwd are served/process-argv.txt and process-cwd.txt. It uses only the closed
17 absolute read files: server/reader/HTML/prelude/host/three entries, upstream
pair, actual IIFE, six candidate modules. Metadata stays outside the root.
Original server streams are preserved. Before-state is HTTP200 all-zero health.

Each of the15 routes in the author's exact route-to-hash table was requested
once explicitly through native curl with --fail-with-body --silent --show-error
--max-time10, --dump-header and --output into served/assets/. Each completed
tool exit0. Every actual header says HTTP/1.1 200 OK and content-type
text/javascript; charset=utf-8. Every body SHA equals its exact staged file:
six fixture/entry scripts, upstream classic/ESM, actual candidate classic IIFE,
and candidate mod/runtime/v4-runtime/v4-hcon/v4-request-queue/v4-triggers.
Original15 header/body pairs are the primary evidence; no status was inferred
from source or MIME from a filename.

The single actual served graph command was:

```sh
env DENO_DIR=/private/tmp/lykn-p09-s05-viewport-run24.OW1CEKyV/served/check-cache /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check --all --allow-import=127.0.0.1:8259 --config /private/tmp/lykn-p09-s05-viewport-stage24.2jc5wUI1/root/server-deno.json --lock /private/tmp/lykn-p09-s05-viewport-run24.OW1CEKyV/served/entry.lock http://127.0.0.1:8259/assets/trigger-viewport-upstream-esm-entry.js http://127.0.0.1:8259/assets/trigger-viewport-candidate-esm-entry.js http://127.0.0.1:8259/assets/trigger-viewport-classic-entry.js > /private/tmp/lykn-p09-s05-viewport-run24.OW1CEKyV/served/check.stdout 2> /private/tmp/lykn-p09-s05-viewport-run24.OW1CEKyV/served/check.stderr
```

Completed tool exit0, wall0.05070225 seconds, no session. Original stderr records
the actual three entries and their upstream/host/reader/six-module HTTP graph.
Unlike failed iteration23, entry.lock really materialized (1554B). This proves
the actual resolved served graph. It does not execute browser-only code.

After all static and graph traffic, actual passive health remains
{"attempts":0,"arrivals":0,"controls":0,"runs":0}; native before/after
body cmp returned0. The final archival receipt contains empty attempts/arrivals
and exactly its own one control. No page registration or native program ran.

Owned session36171 received Ctrl-C once, actual exit1/^C. Final combined lsof
8258/8259 is empty exit1. Both protocol and served post-stop39-file checks
returned0. Final physical inventory matches the initial39 entries via cmp0.

## Acceptance boundary

The approved one-line server repair now has actual positive protocol, all15
HTTP/MIME/hash and three real import-graph evidence. Root independently checked
all15 archived pairs and actual cutoff/views. Original distinct CRC reconciles
these originals separately. No native viewport pass or S05 close is claimed.

The three real views confirm the independently diagnosed host finalizer bug:
its acceptedTargets[expected-1] lookup is undefined for valid same-owner repeated
requests. The exact frozen host-only proposal remains unissued pending explicit
Operator approval. Preserve actual Set semantics and select validated actual[0]
only for threshold/repeat, keeping every other ordinal/stage/DOM/phase check.
No host edit, native release, cap reset, S06 activation, integration or push.
