# Slice 06 upstream self-target and explicit secondary task

Root observed one real in-app browser run. Source was
`4c92f2ddfd382e799ec30705b0f8d8003f540970`, tree
`31462a3795237aae818d5d83bcceb5a5b64c509f`. The selected document was
`http://127.0.0.1:8273/?mode=upstream-esm&runId=response-upstream-esm&nonce=s06selfupstream00001`
in fresh visible tab 249. The receiver was PID 76112, session 57554.

## Guard

Root matched the seven-file manifest, launch packet, nonce addendum, actual
process argv, cwd and loopback listener. The browser graph comprised the
prelude, module entry, upstream ESM and response host. The guard received
HTTP 200 and matching MIME and bodies on those four explicit asset GETs.
The selected HTML returned HTTP 200 with SHA-256
`73e06e30f9ce0f15e43b29f389249a418cb1f453385e24c87e2cf490a56beb1e`,
the exact fresh nonce and disabled authored business control. The prelude
preceded the module entry. Original before and after passive health and receipt
bodies were byte-identical and showed zero across all counters.

The first manifest command looked for the manifest one directory above its
actual root-local path and exited before any socket or HTTP check. Root
resolved the path and verified the seven files before traffic.

## Direct browser observations

Root clicked the registry and helper controls once each. Initial body-process
and startup witnesses were present. The two setup completions and one body
process enabled the business control. The pre-click DOM retained the original
before span, issuance button and after span, plus the original secondary text.
The browser recorded visible Chromium 158, upstream ESM and exact document
identity. The read-only setup observation initially attempted a performance
API unavailable to the browser observation facade after the two setup clicks.
Root recovered via a read-only DOM check with no repeated action. Actual
browser script resources were confirmed via the page-assets inventory.

Root clicked `#self-outerhtml` once. The live DOM showed the original button and
inert template absent, connected `#self-result` with text
`self-outerhtml-body` between the original-text siblings, unchanged outside
text, and connected `#self-secondary-result` with text `secondary-task-body`
as the sole child of the secondary target. The indicator showed only its
normal class. The rendered 46-row trace showed:

- Eight request/swap phases with stable context, request, native unaborted
  signal, click event, and original target. Config saw an empty native
  FormData and subsequent phases saw null request body.
- Two ordinary tasks and before/after settle hook witnesses for each. Each
  hook saw exactly the original retained inserted node, expected target and
  zero settle tasks. These settle witnesses are extension hook observations.
- Cleanup removed the powered marker while the original button remained
  connected and still held the disable/indicator resources. Both insertions
  completed before after:swap. The main result became the context source for
  after:swap and finally:swap, with the original button retained as target.
- The finally:request extension saw the original detached issuance button,
  while the actual DOM finally reached document with the same context and
  rebound source. The original button and indicator restored afterward.
- The browser saw response status 200 (raw and mutable), swapped status and
  zero response/htmx errors. Browser dev logs reported zero warnings/errors.
  Three ACK rows reported HTTP 200 with exact case, nonce and sequences 0–2.

The actual browser inventory observed the same four JavaScript resource
paths, the default favicon lookup and the case GET and three ACK resources.
Root did not issue any browser reload or a second business action.

## Actual receiver cutoff

The two terminal GETs were passive HTTP 200 reads. Native `health.json`
is 124 B, SHA-256
`c16d9125386ccebc50c4f04499c9996cb2db04aa9a822a9e4f3f79dfc9de7e53`.
Native `receipts.json` is 3951 B, SHA-256
`032cec003e3fae808a01001e37a1ef53734aff7998bf2efef3fb455344e67e38`.
There was one application attempt and arrival, three control attempts,
three accepted ACKs and zero server errors. The sole actual application
GET had empty wire body, null Content-Type, Accept text/html,
HX-Request true, HX-Request-Type partial, HX-Source and HX-Target both
button#self-outerhtml, and the exact new page as HX-Current-URL.
ACK POSTs each matched the expected stage, run, case, nonce, header, body
and progress (after-request, finally, restored at 0, 1, 2).

Root handed the receiver back to its owner after the cutoff. This exercise
calibrates the editable upstream fixture on one mode and one action. Candidate
behavior, timed/nonempty settlement, additional task styles and the broader
fixture matrix remain open.
