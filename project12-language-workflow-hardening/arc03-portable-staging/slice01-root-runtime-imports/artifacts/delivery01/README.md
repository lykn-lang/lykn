# Exact Slice01 delivery receipt

Source d91e3ba6443bb05c9a5d5d31a18b7a6510bc5b57, Book
a3da36ad895aeb5d51cbb3e336c77e483fc47b3f, both clean FF-normal-pushed and
remote-read back. main7f7da5ab unchanged. Raw source-run.json shows all6 jobs
success at exact source; book-run.json shows exact Book build/deploy and
rolling-latest update success. No tagged release, registry publish or retry.

Integrated SOURCE /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x:
fresh01/own-dist01 logs prove own fresh bin/five packages; identity02 captures
bin557cfbdd...96feb and current embedded/extracted compiler76f96315...954f4b.
Attempt-owned empty XDG and warm copied registry DENO_DIR are distinct. Actual
materialize01 check12forms and stage01/run01 whole copied Book producer/consumer
under /private/tmp/lykn-p12-a03-s01-integrated01-* pass0/42. Literal safe PATH
contains ownbin,pinnedDeno,Cargo,systemdirs only; which npm node1/empty.
Identity01's earlier missing extraction was retained ignored, not overwritten;
make fresh-artifacts by itself need not materialize a macro compiler.

Public downloads retained in BOOK/target/p12-a03/s01/cdc02/public01. Four
curl --fail --silent --show-error --location requests for actual public
part6/chapter30/4-lykn-cli.html,5-project-structure.html,
part6/chapter31/5-deployment.html andpart8/chapter38/6-deploy.html all0. Four
native cmp against current independently rendered local HTML all0.

latest-release.json is direct gh release --json output. It identifies immutable
asset897412792,143731177bytes, published digest
sha256:a6da984d184afab33eef3e5bda8524c9b9e5018e29d1cf475867f054af814dac,
created19:20:28Z/updated19:20:33Z in exact successful workflow. Retrieved by:

```
curl --fail --silent --show-error --location --max-time 180 https://api.github.com/repos/cnbbooks/lykn/releases/assets/897412792 -H 'Accept: application/octet-stream' --output target/p12-a03/s01/cdc02/public01/latest-api01.epub
```

Exit0; native SHA matches published digest. Full ZIP CRC0 (epub-crc01.log).
Four actual changed chapter payloads extracted once to public01/epub-unpacked01,
four native cmp against independently reviewed local EPUB chapters0; five native
test-f destination checks0, actual nav lists all four. EPUB whole-file local
hash differs because builds are not byte-identical archives; chapter content
matching and immutable public digest are separately proved, not conflated.

Retained retrieval/setup history: first gh release request asked unsupported
updatedAt field, failed1 and left latest01.json empty; corrected direct supported
fields wrote latest02.json. Initial gh run download epub then github-pages was
cancelled130 after metadata showed287431878/151944479-byte duplicate artifacts;
no extracted output existed at cancellation. Immutable release asset plus public
page bytes supplies required proof without those redundant archives. No product
test or publication step was skipped. Raw untransformed exact-run artifact
metadata is raw-artifact-metadata.json.

CDC's diagnostic command used prohibited authored JSON selection:
`gh api repos/cnbbooks/lykn/actions/runs/50136688283/artifacts --jq '.artifacts[] | {id,name,size_in_bytes,expired}'`.
This read-only expression returned two inventory records and changed no product,
ref or executable. No Node/Python/npm process was launched. It is retained as
noncompliant provenance, **not acceptance proof**. Subsequent direct gh api
without --jq produced the committed raw record; actual asset/page/CRC/content
and exact-SHA receipts were obtained without that selection. No waiver or
claim of uninterrupted historical compliance is made.
