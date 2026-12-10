# Actual-public/local contrast — CDC, source41a5

First captured invocations, no reconstructed transcript or repeated gate for
export. Source41a5bcedb277e5f087baf6eee956af3142c30a88 was clean; actual release
binary copied/cmp-verified after CDC canonical gate, SHA256
0f90c818f3cec4a3a803684ca41336d0bf4f50c4363b3dc6ad4a5f486be1d202.
Owned root /private/tmp/lykn-arc02-final.R4lhER contains separate consumer and
provider archived directly from that commit's tracked examples, excluding all
ignored prior builds/caches. Only the private provider version was changed to
0.2.0, asset to Local, and later helper source to SOURCE Local. No tracked
provider or registry version changed. The public source remainsbb with the
previously disclosed README/build-stamp/import normalization provenance.

Consumer commands use ../lykn-41a5bced from consumer cwd. Normal frozen online
prepare consumed the actual public @lykn/plugin-fixture@0.1.0, followed by
offline frozen verification. No authentication, publication, direct registry-
root import, minimum-age bypass, source push or CI action occurred.

| Original log | Operation | Actual status/output |
| --- | --- | --- |
| 01-catalogue.log | plugin list |0, registered fixture-tool; adjacent test ! -e target0 |
| 02-public-prepare.log | plugin prepare --frozen fixture-tool |0, silent |
| 03-public-greeting.log | fixture-tool Ada |0, Hello, Ada! |
| 04-public-context.log | fixture-tool inspect empty/space/Unicode/literal --frozen=false tail |0, exact native array and five-field context |
| 05-public-offline.log | plugin prepare --frozen --offline fixture-tool |0, silent |
| 06-link-inherit.log | plugin link fixture-tool ../provider |0, silent; adjacent provider/target absence0 proves no build |
| 07-local-asset-denied.log | fixture-tool Ada, inherited committed policy |1, source built once; NotCapable for local compiled template |
| 08-link-scoped.log | relink explicit scoped read plus LYKN/context env replacement |0, silent |
| 09-local-greeting.log | fixture-tool Ada |0, one source build then Local, Ada! |
| 10-local-context.log | same inspect native tail |0, consumer cwd/context and actual executable preserved |
| 11-local-exit17.log | fixture-tool exit17 |17, one source build; numeric child status preserved |
| 12-source-edit.log | helper source changed, fixture-tool Ada |0, SOURCE Local, Ada! |
| 13-broken-source.log | helper replaced by unterminated form, fixture-tool Ada |1, named provider-build error; no Local/SOURCE/Hello greeting |
| 14-restored-source.log | restore edited helper, fixture-tool Ada |0, SOURCE Local, Ada! |
| 15-unlink.log | plugin unlink fixture-tool |0, silent; valid empty commands state remains |
| 16-restored-public.log | fixture-tool Ada |0, Hello, Ada! |
| 17-restored-offline.log | plugin prepare --frozen --offline fixture-tool |0, silent |
| 18-public-stdin.log | literal stdin through fixture-tool echo |0, exact stdin λ line |

The two scoped replacement arguments are
--runtime-arg=--allow-read=../provider/target/lykn/build/plugin-fixture/templates
and --runtime-arg=--allow-env=LYKN,LYKN_PLUGIN_CONTEXT. No grant was inferred or
merged. Context tail is exactly ["inspect","","two words","λ","--frozen=false"];
that last string is a provider argument, not a runtime weakening flag. The
executable string contains consumer/../lykn-41a5bced as returned by the actual
host on macOS; its copied bytes match the release binary above.

Before/after hashes were identical: consumer project/pin
ad1f302433811a7ed641a9b2ed66fc3ddf1da005097c823369a4d4f2fd2e5427;
tool lock0db9fe1bbe705c1ede9d3d9d30a0d743a0065be5208c3d86e93e67a83cd5be63;
provider lock6bb14ac81c5df9451d8b751e779c4bbd0efe92352788ed1733cce066191249c6.
Consumer deno.lock remains absent. Restored offline prepare verifies the remote
generation after unlink; no claim that all cache-file mtimes remain unchanged.
The copied tool lock binds actual public metadata integrityf6e60b4c...da0ea and
the cli-only graph, separately established in S02 primary publication receipts.

Original logs are copied verbatim; source/data snapshots and native SHA256 list
are alongside. No generated JavaScript/build tree/binary or auth-bearing log is
committed. This specimen is actual registry execution, not the synthetic native
fixtures. Earlier doer specimen01/02 identities and transcript-only limits stay
separate. Later test-only commits need explicit product-source/binary equality
to apply this receipt; this execution is never relabelled with their commit IDs.
