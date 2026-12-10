# Exact JSR fixture publication proposal

Status2026-12-09: locally reviewed and ready for Operator decision. Current
authority selects identity/license for LOCAL PREPARATION ONLY. No package
creation, browser authorization, upload, push or CI has occurred. S02/Arc02
remain open; this proposal grants no external authority.

## Reviewed identities and local proof

| Item | Exact identity |
| --- | --- |
| Fixture | @lykn/plugin-fixture@0.1.0, Apache-2.0 |
| Reviewed source/tool commit | bbacd5506930ca632df1afd80a4a7df9baf5b634 |
| Branch/home | codex/cli-plugins-packages; existing .worktrees/0.6.x |
| Provider source Git tree | f7c1df90e036b3fa989ba08426b52710dee2bb81 |
| Last provider-source change | 2cddb17e5bda4cd03330727ac8aba0ddf7dc1f03; provider tree remains identical at reviewed bb |
| Tool binary | target/release/lykn, built at reviewed bb; SHA256 f343457fa750477292be087184e5ba6c98fec490898a7b6ecf34ac870dc0237c |
| Preserved release ref | release/0.6.x82f1b65b92529979afd6c624183912ca31453927 |
| Assembly input planning | 48a81a739eb78c7b64937e62b49fa12f9a6b15e2 plus this proposal |

CDC independently read the source/correction diffs and reproduced the unchanged
canonical gate on clean bb: Rust CLI library104, binary225 (including18 package
units), M614, executable4, lifecycle5, locally seeded package process1,
package-dist8, project8, permissions16, scaffold1, language library1217;
relevant native targets have0failed/ignored/filtered. JS/Lykn1578 tests/67steps,
docs482, citations64documents/601census citations pass. [Original gate](evidence/publication-preflight/cdc-make-check.log)
SHA256948bec27c3b8b829100169136512896e87f6d9981f0ec4141583e5ffe7825a69.
The existing approved fresh gpt-6.1-sol/high reviewer cleared every named local
source finding after correction04; it performed no tests/edits/network.

Tools actually observed: macOS15.7.9/24G830 arm64; rustc1.97.0
(2d8144b78), cargo1.97.0(c980f4866), Deno2.9.6 aarch64-apple-darwin,
V8 15.0.245.2-rusty, TypeScript6.0.3. No source/tool commit embedded in the
binary is claimed: correspondence is the clean build, source and artifact hash.

## Normal dry-run and exact staged inventory

CDC ran this normal wrapper from
examples/plugins/package-provider at the clean reviewed source, without dirty,
no-build, skip or force options:

```text
/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/release/lykn publish --jsr --dry-run
```

Exit0; [original dry-run](evidence/publication-preflight/provider-dry-run.log)
lists13 files/7078bytes and completes successfully. Actual warning is retained:
slow types may hurt type checking/documentation and the package will not ship
a .d.ts for Node.js users. This is the existing wrapper's allow-slow-types
behavior, not npm plugin parity or a warning-free publication claim.

Paths below are relative to the generated target/lykn/dist/plugin-fixture root.
These are LOCAL STAGED hashes, not asserted JSR-normalized public hashes.
Original [hash inventory](evidence/publication-preflight/payload-sha256.txt)
and [byte inventory](evidence/publication-preflight/payload-bytes.txt) are retained.
Generated code stays in owned ignored target paths rather than tracked evidence.

| File | Bytes | SHA256 |
| --- | ---: | --- |
| .build-stamp | 10 | 5976cab337fe4708830878a25f249a518fc944660c17c47a683113572d71cf9b |
| LICENSE | 811 | 1785d37bf4bf571b303bc1ee39288c7aac7acf4c1a09e4a759ee932efb5db160 |
| README.md | 3082 | 8a79e80d6b4f7c70052ef7f167dac1dbf3e2caad6a2ea239861a731fcca54f6a |
| cli.d.ts | 26 | c8ad9a66b480239d4b6b8a538d7784d19606da50b94404f5713387fd1d059094 |
| cli.js | 1213 | c02dad1e86c4a7ed7b01110135664307a97e2f52d3954ceff47a8730dfbb29a3 |
| deno.json | 461 | cb43da2dba66256f541cc51f718994d1adf0a0f1d31e861b69988ab09c357c92 |
| helper.d.ts | 29 | 536c18bec0e37b41fb4989815fb4381c16c2e4e35d373fafcff890c654c26025 |
| helper.js | 643 | 38b0f5e54c808b0d31c7e8c1f7a2232d3bc98ce802044e1a60fd19d8959add23 |
| lykn-plugin.json | 181 | 8e6f2929cc80238bdac7736199c1024da70d0d5e0d6163cfbeedf9659c52ac61 |
| mod.d.ts | 26 | 755e65991e775b4ff78314c7a977e792a19ee53f4d412c90c6a798825443171d |
| mod.js | 69 | 5b8bface3534dc5adeff282b4771d45a206a79ac621f97db988509f8b5139751 |
| package.json | 520 | 46d80a173a89f2a8560709f1bb89a9f55c9e1b9da90a5f7a20d5c3a6fcfa2253 |
| templates/greeting.txt | 7 | 8238cec92f325b94d3303f87998b85c1c7c3e6d4216e5db7a6ffb1e36a862bab |

The included LICENSE says Apache License2.0 and copyright2025 Duncan McGreggor;
package.json declares Apache-2.0. Public exports are .→./mod.js (pure greeting
library) and ./cli→./cli.js. Descriptor v1 admits only ./cli and declares the
greeting asset. The CLI imports the relative helper and path-util mapped to
jsr:@std/path@1.1.4. Its modes are asset greeting, inspect, exit17, stdin echo
and foreground watch/cleanup. It declares no provider permissions/tasks/hooks.
The included legacy npm metadata exports only .; npm plugin parity is not claimed.

Normal publication WILL rebuild dist, so the .build-stamp timestamp (currently
1796846078) changes. JSR also normalizes import specifiers. Approval must cover
those normal disclosed transformations of this reviewed source, not assert
the staged hashes equal future public bytes. Revalidate clean source/provider
tree/tool binary and static payload before executing; changed code/assets or
identity/version/license requires a new concrete disposition. After upload,
retain actual raw version metadata/checksums and verify the real public bytes.

## Proposed external operation and exact effects

1. In the existing @lykn namespace, create ONLY plugin-fixture through the
   official jsr.io/new flow, if still absent and the authenticated account has
   rights. Do not create another scope or infer membership from public GETs.
2. From the same provider cwd, execute the reviewed actual tool's normal
   `lykn publish --jsr` wrapper, with no dirty/no-build/force or npm flag. This
   authenticates through browser approval for this package, downloads/checks
   declared dependencies as needed, and uploads the reviewed fixture as public
   immutable version0.1.0. No new version/other package/source push/CI/release
   is covered. Credentials must remain with Operator/official auth flow.
3. Read actual package/version metadata and carry out the already-planned
   separate-consumer prepare/offline/context/grant/lifecycle witnesses, then
   commit the genuine consumer lock and finish S02 acceptance. Those reads/local
   tests do not grant any additional publication or remote CI action.

The primary [JSR publishing guide](https://jsr.io/docs/publishing-packages)
and [Deno publish reference](https://docs.deno.com/runtime/reference/cli/publish/)
describe required package creation before first publication and package-specific
browser authorization. Root independently checked those routes. Package creation
and immutable public upload are external writes requiring explicit Operator
approval now; identity selection alone does not authorize them.

Read-only checks returned HTTP404 for package metadata at2026-12-09
19:52:43UTC and version metadata at19:52:45UTC. Original
[package headers](evidence/publication-preflight/package-meta.headers)/[body](evidence/publication-preflight/package-meta.body)
and [version headers](evidence/publication-preflight/version-meta.headers)/[body](evidence/publication-preflight/version-meta.body)
are retained. This proves observed public absence only, not namespace rights,
future availability or ability to undo a published version. Recheck before action;
if unavailable or rights fail, stop that write and report the actual condition.

## Remaining acceptance and authority

No actual public registry witness exists yet; all nine S02 rows stay open until
that sequence/closing verification. Private seeded payload tests are explicitly
not the public package population. The local gate excludes15 documentation
blocks and separately reports nine files with no Lykn blocks. Existing DD53's
single Mycelium file was present and its guarded compile case passed on this
Mac; no full Mycelium, Windows or Deno2.3 claim. Arc02 Linux/final composition
and S03 source are later gates, not covered by this request. Ordinary main/
release CI prerequisite debt D-2612-M6CI remains owned/open. No Arc03 work.

Suggested exact question: Approve creating @lykn/plugin-fixture and publishing
version0.1.0 under Apache-2.0 using reviewed bbacd550 and the normal Lykn wrapper?
This uploads the13-file fixture publicly/immutably, with disclosed timestamp/
JSR import normalization, and requires package-specific browser authorization
and dependency downloads. It authorizes no source push or CI job.

## Recorded publication authority

2026-12-09, after reviewing this concrete packet, Operator explicitly instructed:

> create @lykn/plugin-fixture and publish 0.1.0 under Apache-2.0 using the reviewed payload, then carry on through Arc02

Root delivered that exact authority to CDC and revalidated clean source
bbacd5506930ca632df1afd80a4a7df9baf5b634, provider tree
f7c1df90e036b3fa989ba08426b52710dee2bb81 and binary SHA256
f343457fa750477292be087184e5ba6c98fec490898a7b6ecf34ac870dc0237c.
This supersedes the proposal's earlier identity-local-only authority for only
the named package creation and immutable0.1.0 public upload, with the disclosed
normal timestamp/import normalization, package-specific browser authorization
and dependency downloads. No other package/version, npm publication, source
push, CI, release, merge or VM action is authorized.

Root owns browser/package creation and the actual reviewed normal Lykn publish
wrapper, with an exclusive temporary source/index lease. CDC owns planning;
CDC/CC must not edit source/index or build until root returns the actual receipt
and lease. This record is authority, not a claim that publication succeeded.
The separate-consumer registry witness and all nine S02 rows remain pending.
