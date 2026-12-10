# New override admission controls — CDC, identical6884 bytes

Root explicitly granted private-fixture execution after the held source lease;
no repository/source/index writes/builds, product/test/workflow commit or remote
action occurred. Frozen lykn-41a5bced in owned
/private/tmp/lykn-arc02-final.R4lhER has the final6884 release SHA256
0f90c818f3cec4a3a803684ca41336d0bf4f50c4363b3dc6ad4a5f486be1d202.
These are new direct link-path executions, not renamed S01/Arc01 owner tests.

Consumer state was strict version1/empty commands, SHA256
63a66e4bec917b625c3d867bf2319cf43d01570c406b2aee551e27f645268db3;
ignore bytes SHA256350dd05933157269683408eb8b9bbe5535057a3338785ed86ffafcc2f1b18e8c.
Each of the first five cases restores the copied provider-base JSON, changes
only its named metadata field and runs plugin link fixture-tool ../provider.
After EACH failure, native cmp of state and ignore against those snapshots
returned0. Original input JSON and stderr/stdout logs are retained verbatim.

| Log | Exact contrary | Actual result |
| --- | --- | --- |
| admission-01-unadmitted.log | descriptor admits . while consumer selects ./cli | named2: key not admitted |
| admission-02-missing-export.log | exports lacks ./cli, descriptor still names it | named2: not a public export key |
| admission-03-missing-descriptor.log | lykn.kind retained, plugin descriptor removed | named2: no lykn.plugin descriptor |
| admission-04-unsafe-asset.log | assets=[../greeting.txt] | named2: unsafe asset path |
| admission-05-missing-asset.log | assets=[templates/absent.txt] | named2: missing asset |
| admission-06-output-collision.log | two real source producers map to helper.js | named2: multiple live source files produce helper.js |

Collision preparation copied only owned source/config/lock into
target/collision-provider and copied the ACTUAL compiled helper.js from
provider/target/lykn/build/plugin-fixture/helper.js into that target-owned
fixture's package beside helper.lykn. Both generated-JS paths remain under
owned target directories; no JavaScript was authored or committed. Native cmp0
and both SHA256 values114bcf21813510e3183ac388e4650c139c331946ff9134d98df1291ffdfbe4fa
establish copied-byte provenance. Link selected ../target/collision-provider;
state/ignore cmp0 followed, as for all earlier cases.

For the positive, a new provider-js source copy had no target output. Its
export ./cli maps to ./cli.js while authored cli.lykn remains the live source.
Version0.2/Local asset/edited helper are the same owned source specimen. Link
with only the scoped provider-js compiled-template read replacement returned0;
target was absent both before and after link. Actual invocation then built once
and printed SOURCE Local, Ada!0 (admission-08). No public fallback can produce
that marker. Unlink0 restored exact state/ignore bytes; public invocation
returned Hello, Ada!0 (admission-10). Pin and real tool-lock hashes remain
ad1f302433811a7ed641a9b2ed66fc3ddf1da005097c823369a4d4f2fd2e5427 and
0db9fe1bbe705c1ede9d3d9d30a0d743a0065be5208c3d86e93e67a83cd5be63.

Exit/cmp/absence statuses above are original CDC tool observations, not a
fabricated raw transcript. Logs are first-invocation files, copied verbatim;
SHA256SUMS covers those files/input snapshots. No generated JS/build tree/binary
or secret is included. This completes the previously missing S03-02 families
subject to fresh evidence applicability; it does not replace actual Linux or
the final assembly verdict, and does not consume a CC product correction pass.
