# Iteration17 exact-copy and served-entry check

Source candidate c314f912df9847591bae2274f95727bbe48dbd3a changed only
trigger-timed-host.lykn and trigger-timed-prelude.lykn. CDC directly observed
the clean branch, exact two-file commit and contiguous required trailers.
Normal host SHA256 is 44115462a88a692b4701403ce40762aa1ca90431e0bcb137eae5f2d87104263a.
Normal prelude SHA256 is 86431cbb075718c9c804919c0f5128c37c958387a08623a7770b145b315f4d51.

Root copy: /private/tmp/lykn-p09-s05-timed-root02.mW9TiR3x.
Evidence: /private/tmp/lykn-p09-s05-timed-run02.LWtR5ccZ/served-entry-check.
The original root01 tree was copied, all32 prior inputs verified, then only
the two new normal observer outputs were installed. New32-file manifest is
../root-tree.sha256, SHA256
f943a02ecc0dcb56dd8ffa1111530a63c3692dd5715ae1dc83e52f6212d27953.
The manifest verified before and after the isolated check. Existing c7 package,
genuine IIFE, pinned upstream, reader, HTML, server/protocol and entries match
the retained exact inputs. No product/package rebuild or backend replay occurred.

CDC verified no8186 listener, then launched a foreground actual Deno receiver
from the frozen-root cwd. DENO_DIR was the evidence directory's server-cache.
The exact17-file read grant includes the consulted HTML, server, reader,
prelude, host, three entries, two upstream distributions, six candidate modules
and actual root/classic.js. Net grant was only127.0.0.1:8186. The positional
last argument was actual root/classic.js. Actual PID96308/session97343 and cwd/
argv are retained in process-argv.txt and process-cwd.txt. Raw server stderr
records Listening on http://127.0.0.1:8186/.

Actual check from the same frozen-root cwd:

```text
DENO_DIR=/private/tmp/lykn-p09-s05-timed-run02.LWtR5ccZ/served-entry-check/check-cache /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check --allow-import=127.0.0.1:8186 --lock=/private/tmp/lykn-p09-s05-timed-run02.LWtR5ccZ/served-entry-check/entry.lock http://127.0.0.1:8186/assets/trigger-timed-upstream-esm-entry.js http://127.0.0.1:8186/assets/trigger-timed-candidate-esm-entry.js http://127.0.0.1:8186/assets/trigger-timed-classic-entry.js
```

Exit0, with empty stdout. Raw check.stderr contains actual downloads of all
three entries, upstream ESM, host, reader and the six candidate modules.
Its SHA256 is 50cdc80ca8e4e80b98446c1cbf4e22c830801d2c87d6bb3f1420deaba1b4011c.
This proves real served module linkage for those exact inputs. It does not
execute the prelude or core as browser scripts, run any timed program, prove
oracle correctness or establish native classic startup.

CDC captured actual process ownership and sent Ctrl-C only to session97343.
Tool exit1. Approved post-stop lsof returned empty/exit1. Post-stop manifest
verification returned0, with original output retained. No HTTP health/page/
view/receipt baseline was taken in this isolated served-graph process.

The four planned native processes8182–8185 were NEVER LAUNCHED. Root did no
timed asset/page/zero guard or IAB action. The operator packet is a draft,
unreleased, and remains separate from actual evidence. Readiness is blocked
by the independent source/oracle findings on c314f912.
