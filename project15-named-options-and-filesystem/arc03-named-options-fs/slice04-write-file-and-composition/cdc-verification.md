# Independent write/JSON CDC verification

**WF-01–04 ACCEPT** at exact clean task source
`77db2b42e51b0acbcc1eafeb650a7155a8baf489`, tree
`91cb356fdf7b6c42f23e768e37a0a96ae6a626cc`, branch
`codex/named-options-fs`, worktree `lang/.worktrees/named-options-fs`.
Independent assigned Sol 6.1 High review, 2026-12-19. No blocking finding.
All ten final source hashes and composed CC receipt hashes match. HEAD/tree
and clean tracked status were checked before and after independent execution.
No source/Git mutation, dependency acquisition or publication.

## Source and semantic review

The generic helper remains unchanged. `write-schema` declares required path
and data expressions, literal text/bytes (default text), sync/async (default
async) and replace/error creation policy (default replace). Forward required
operand order emits the direct selected Deno call. Reversal is determined by
the positions of **both required names**, so selector-first/between forms
cannot change the decision. Data-first emits the preflight's raw arrow with
original expressions as call arguments outside its binder; only its own
formal references appear inside the host call. Async adds outer await,
preserving caller-side operand awaits. The original retained gensym-capture
failure remains historical evidence; that capturing shape is not used here.

The four host operations are direct lexical
`Deno.writeTextFile[Sync]` / `Deno.writeFile[Sync]`. Replace uses the host
default; error emits `{createNew: true}`. Host completion values and thrown or
rejected causes survive, with no runtime parser or error wrapper. No implicit
async conversion, protected global Deno, atomicity or durability is claimed.

Both JSON source examples retain the final Project07 AT-01 algorithm:
read/parse/validate finite numeric n before writing, `assoc` only n, stringify,
write separate destination, return destination path. Sync uses direct sync
macros; async uses caller-site await, including a reversed write. Contextual
errors identify both paths and retain `cause`. The contract supplies distinct
files; no identity/symlink safety claim is added.

## Exact compiler and canonical gates

Native `/private/tmp/p15-write-77db-bin/lykn`, SHA-256
`336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`.
The independent canonical rebuild's `bin/lykn` has the same hash. Actual public
compiler is this candidate's canonical-built `target/lykn/build/lang`, not an
old public snapshot. Native esbuild 0.25.5 is the approved
`native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild`, SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`,
source `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, host Darwin/aarch64.
All four actual harnesses receive explicit compiler path/hash/**77db2b42 full
source ID**/esbuild path/hash. The new Lykn invocation driver preserves the
exact argv, command exit and streams in per-harness JSON receipts.

Independent committed `CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check`
exits **0**: native suites, build/lint, **1818 tests / 121 steps**, **491 docs**,
zero failures. Separate cited-path gate exits 0, 66 documents and 601 historical
census citations. Focused formatter/lint and whitespace checks pass. Actual
staged examples compile and run on every route below. Initial extra unprivileged
source check was denied macro subprocess access; its receipt is retained beside
the authorized source-check replay.

## Independent execution populations

| Check | Actual result |
| --- | --- |
| Producer regression | Exit 0; four freshness productions plus manifest race production, six native/public consumer pairs, 23 failure controls. |
| Generic schema | Exit 0; two real companions, five invocations/four native-public runtime paths; 25 negatives/backend. |
| Read regression | Exit 0; nine physical/mock/error runtime paths, eight static negatives/backend, browser refusal, default/explicit async-in-sync checked/stripped native/public failures. |
| Write harness | Exit 0; two fixtures × checked/stripped native/public = six runtime paths; actual text/bytes/defaults, reversed/forward selectors, collision, caller awaits, ordered effects/throws, exclusive creation/refusal, replacement and permission denial. Ten invalid option/authority cases reject on checked/stripped native and public paths; failed native outputs absent. |
| Harness JSON proof | Six successful mode/route cells plus missing/malformed sentinels; full nested parsed tree and unchanged source bytes pass. |
| Independent original AT-01 matrix | **66/66**: all eleven prospective Project07 cases × sync/async × native checked/stripped/public. Includes original nine cases and two absent-destination positives. |
| Independent operand/host discriminator | Three routes pass all four distinct host completion values, actual caller bindings named path/data, selector-first/between choices, awaited operand order/count, exact exclusive options, four original host error identities including Promise rejection. |

The independent AT-01 observer uses actual original protocol JSON files and
recursive own-key comparison, without assuming serialization order. It checks
all keys including empty string, hyphen/camel spellings, colon/slash/tilde,
`__proto__`, `constructor`, `toString`; nested values, flags/null and n+1.
The six malformed strings and missing input fail before write, preserving
destination sentinel exactly. Read versus parse failure is distinguished by
NotFound versus SyntaxError in contextual error/cause streams. Inputs remain
byte-identical and missing remains absent. Before/after file bytes, commands,
full results and actual file hashes are retained.

Fresh independent workspaces:

- Producer `target/companion producer tests/b3d13bd9-7ce5-4a18-ac44-153397395e84`.
- Schema `target/named-options-tests/071412d9-32e5-4fd3-8b74-b879161cb95f`.
- Read `target/fs-read-tests/ab87d021-10e0-4ccb-a3d3-a482a590981c`.
- Write `target/fs-write-tests/f3f0d961-114b-4a4e-8de7-2201dcb0c9c2`.
- Full original JSON/skill observer `target/cdc-write-extra`.

## Cold package, literal skill and documentation

Independent `/private/tmp/p15-write-cdc-cold` contains only the staged fs package
under its documented target path, minimal project config and literal copies of
both JSON source examples. No schema helper package accompanies it. Actual
native and public compilation from that relocated context and four bounded
read/write runtime paths pass. All four outputs have identical hashes and
preserve the original unusual own keys; input hash remains unchanged.

Emitted application sizes (bytes): native sync **1766**, native async **1812**;
public sync **1862**, public async **1908**. These outputs contain the actual
JSON application and its contract checks, with no runtime schema/companion
import. No-library control is **17 bytes**, prints 42 without file grants.
Staged fs disk allocation is **60 KiB**, not application payload size.

The literal corrected SKILL `fetch-user` function is extracted from its actual
fence and executed on native/public with a typed local async fetch stub: both
return the stub response and make exactly `/api/users/42`. Its supported boolean
precondition and explicit async authority are valid. Updated surface/SKILL
wording now accurately describes native/public lexical validation; concise
optional named-option/fs guidance links real staging/API guides. Guide19
documents actual write defaults, order, host errors, source examples and bounded
permissions. These address the corresponding source-level items in the
preliminary API impact audit; **Arc04 final API/migration record, Book fs/JSON
lessons, handoff and human/release/publication gates remain separate**. This
review does not close FH/BF rows or infer registry availability.

## Receipts and retrospective

Raw `artifacts/cdc-write-*` logs, per-harness command JSON, file hashes and
`cdc-write-proof.tar.gz` retain actual sources/producer outputs, all fresh
harness workspaces, independent Lykn observers and full AT-01 cases/results.
`cdc-write-cold-proof.tar.gz` retains the independent external package and
literal-source/runtime proof. `cdc-write-receipts-sha256.txt` inventories the
packet. CC's initial reversed-block failure, fixture corrections, inventory
and incomplete archive remain untouched. Existing unused-binding warnings and
native callback 0:0/public missing precise-span limitations remain disclosed.

Retrospective: required-operand positions must be compared independently of
selectors; awaited argument expressions must stay outside the generated binder.
The actual raw-arrow implementation satisfies both. The original AT-01 own-key
protocol adds materially stronger evidence than a single ordinary JSON fixture,
while real cold source compilation distinguishes compile-time package delivery
from application payload. All authorized write/JSON evidence is now independently
green. Exclusive source/build/test lease released after review.
