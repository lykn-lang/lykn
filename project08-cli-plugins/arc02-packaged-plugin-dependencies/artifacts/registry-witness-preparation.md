# Actual public registry witness preparation

Status: held, no external write authorized. This is the preparation/evidence
route, not the final payload approval packet. Current authority and selected
identity are in [arc-plan](../arc-plan.md). Local private protocol tests do not
close the actual public-registry row.

Selected fixture: @lykn/plugin-fixture@0.1.0, Apache-2.0. The user selected this
identity for local preparation only. Namespace membership, account rights,
package creation and immutable publication remain unproven/unapproved. Recheck
public identity/version availability before the final external packet; no
assumption that a public version can be replaced or undone.

Before approval, finish the local source candidate and independent review,
including its diagnostic/exit/echo/watch modes, and capture the real normal
Lykn publish --jsr --dry-run. The final packet must name the exact clean source
commit, tool versions, normal wrapper command/cwd, staged file inventory and
hashes, descriptor/exports/assets/imports, license and actual warning output.
Disclose that the wrapper rebuilds dist (including its completion timestamp)
and JSR normalizes imports; local staged hashes are not preclaimed public bytes.
The current wrapper invokes Deno publish with the staged workspace config and
--allow-slow-types, without a token argument. Deno2.9.6 help documents interactive
authentication when no token is supplied. Do not expose credentials or bypass
the normal wrapper's clean-tree/build/type-check behavior.

The approval question must state exact account/namespace/package/version and
payload, package creation if needed, immutable public upload and dependency
downloads. Prepare all reviewable local work first. Root routes the actual
approval; auth/device confirmation may require Operator action. No publication,
package creation or additional remote operation follows merely from this plan.

Root independently rechecked the primary [JSR publishing guide](https://jsr.io/docs/publishing-packages)
and [Deno publish reference](https://docs.deno.com/runtime/reference/cli/publish/):
first publication requires creating the package in the registry, via
jsr.io/new, before the normal local publish command. Local authentication opens
browser approval for the specific package. For the currently absent selected
fixture, the final effects packet must explicitly include that package creation
and browser authorization; no such interaction has been performed here.

After recorded authority and successful publication, retain actual publisher
output/public URL, raw public version metadata and headers. Compare actual
manifest/exports/descriptor/assets through the delivered native validator;
record actual normalized public bytes rather than reconstruct a transcript.

Actual separate-consumer sequence, to bind to the final candidate:

- In an independently owned consumer root, use its committed root exact pin
  and explicit command registration through normal plugin prepare/invocation.
  No provider source compilation or consumer build may supply success.
- Show the pure default export has a different graph: an owned fresh native
  Deno cache/lock prepared only for the public `.` entry must not be counted as
  preparation of the CLI. Attempting that CLI graph cached-only from that
  default-only population is a real contrary control, not a synthetic result.
  Then prepare the registered CLI through Lykn and retain its actual dependency
  graph/cache receipts. These native graph controls are contributor validation,
  not a replacement public user workflow.
- From the actual prepared command, witness asset greeting, all five context
  fields/native argv/cwd/current executable, exact exit17, explicit permission
  denial and successful narrow grants, stdin/streaming and foreground lifecycle.
  Capture original relevant receipts once; preserve every failed observation.
- Frozen/offline/repeated preparation and invocation retain committed pin/tool
  lock bytes; use a different empty ambient cache to demonstrate host cache
  ownership. Missing/corrupt prepared state fails closed without remote fallback.
  Never describe cached-only flags alone as a firewall/network-isolation test.
- Follow the tracked consumer recipe, commit its tool-lock only from real
  registry metadata, and verify no provider/consumer unrelated config or lock
  mutation. A broken consumer source still must not be built for this command.

S02-05 and final S02 acceptance stay open until these actual registry receipts
apply to the reviewed product. Later Arc02 Linux/composition requires its own
concrete approved operation and fresh final verdict; Arc01 authority does not
transfer. No Arc03 work is started here.
