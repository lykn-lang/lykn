# Composed filesystem-read independent CDC verification

**RF-01, RF-02 and RF-03 ACCEPT** at exact clean source
`52172fdf65165026982496114717f4fe12dfa73d`, tree
`e99c644b0a186e6317ea9a23a0e813108a7af1a4`, local
`codex/named-options-fs-compose` in
`lang/.worktrees/named-options-fs-producer`. Independent assigned Sol 6.1 High,
2026-12-19. No blocking issue found. This final composed disposition supersedes
the OPEN integration status in the preserved pre-composition review; it does
not erase the old evidence or authorize filesystem write, release or publishing.

## Composition and exact tools

Independent Lykn-authored Git witness verifies accepted compiler
`ff3617b80df3223f7aea0bc190aa5ba9ba80cc2f` is an ancestor. All **68** paths changed
by that compiler series are byte-identical here; all **53** producer/read/tool
paths are byte-identical to prepared
`32d032ae8a8c60ea90885622d7bd9adbcc4dbd9b`. The seven producer/library/tool
commits form linear history on the accepted compiler tip. Exact HEAD/tree and
clean tracked status were checked before and after review; whitespace gate
passes. All composed CC receipt/archive hashes independently verify.

Native executable `/private/tmp/p15-compose-52172-bin/lykn` SHA-256
`336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`.
The independently rebuilt canonical `bin/lykn` has that **same hash**.
Public compiler is the exact candidate's canonical-built
`target/lykn/build/lang` modules, not the pre-composition public snapshot.
Native esbuild 0.25.5:
`/Users/oubiwann/lab/lykn/lang/.worktrees/native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild`,
SHA-256 `b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`,
admitted source `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`.
Host Deno 2.9.6, Darwin/aarch64. The three actual harness invocations use five
explicit arguments: compiler path, compiler hash, actual composed source ID,
esbuild path, esbuild hash. Producer receipts preserve that provenance.

## Independent execution and RF disposition

| Criterion | Actual independent evidence |
| --- | --- |
| RF-01 shared-schema optional package | Real selected producer and schema/read harnesses pass. Four direct host variants, text/async defaults, reordered selections, explicit alias and relocated macro loading pass. Eight invalid options reject on each compiler; no native failed output exists. Generic helper regression passes 25 negatives/backend and four positive compilation/runtime paths with two consumers. |
| RF-02 actual results/errors/authority | Physical text/bytes, once-only path effects, sync and async callers, missing/denied host errors pass on native checked, native stripped and public routes. Frozen default and explicit-async reads in sync callables reject with the actual lexical diagnostic and no emitted program. Independent true-public-exception and host identity probes pass below. |
| RF-03 usable workflow | All three harnesses, exact committed full canonical, separate cites, literal bounded-permission source example, cold fs-only native/public consumer and no-library baseline pass. Source/guide output selector and explicit tool provenance are coherent. |

`CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` exits **0** at this
committed HEAD: native Rust suites/build/lint pass; **1818 Lykn/Deno tests /
121 steps**, **491 documentation tests**, zero failures. Separate committed
`make check-cited-paths` exits 0: 66 documents, 601 unchanged historical census
citations. Focused fs source formatter and lint also pass (four linted files).

All three actual exact-pinned harnesses independently exit 0:

- Producer: workspace `target/companion producer tests/3e9baf4d-2455-4a11-9e08-609371226f1f`.
  Four freshness productions plus manifest-snapshot race production, six
  native/public consumer pairs and 23 failure controls pass; correct source
  identity is supplied through the actual producer boundary.
- Generic schema: workspace `target/named-options-tests/b0efd870-b4e4-4a11-91d6-c7a2f89b92d3`.
  Two distinct real authored companions, five macro invocations, four successful
  native/public compilation/runtime paths; all 25 negatives/backend pass.
- Filesystem read: workspace `target/fs-read-tests/3f1d64ff-a1bf-4b53-a8ac-6513e84b9b2f`.
  Three physical/mocked fixtures across checked/stripped native and public:
  **nine runtime paths**, eight static-option negatives/backend, browser import
  refusal. Physical results are `hello` and `[0,127,255]`; five read occurrences
  produce exactly five path events. Actual NotFound/NotCapable errors survive
  both read modes with bounded permission. Two frozen lexical negatives each
  reject checked/stripped native plus public compilation, before output.

The actual fs macro source still emits only the selected direct lexical
`Deno.readTextFile[Sync]` or `Deno.readFile[Sync]` call, using the original parsed
path node once. Async inserts explicit caller-site await. No runtime helper,
hidden import, error wrapper or caller-signature inference is introduced.

Independent observer adds a synchronous `fn` case and checks the two frozen
sync-function cases again: **three inputs, six native checked/stripped failures
with absent output, three explicit public thrown outcomes** carrying
`await is not allowed in synchronous callable`. The public observer records a
structured success/error result, avoiding reliance on the harness's redundant
absent-public-filename assertion. An independent lexical Deno probe selects all
four host methods, preserves four host sentinel identities (including actual
async Promise rejections) and the throwing path operand identity; eight host
calls and no call for the throwing operand. All three routes pass. This mocks
the deliberate lexical receiver contract only; actual physical reads and
permissions are established by the separate real-host fixtures above.

## Literal source and cold payload

The guide's `fs` output selector, `target/fs/current/fs` mapping, standalone
source example and harness agree. Compiler source/platform are explicit inputs;
the former hard-coded Arc01 identity is removed from all three harnesses.
The literal `examples/surface/fs-read-file.lykn` runs with
`--no-prompt --cached-only --allow-read=examples/surface/fs-read-file.txt`, exits
0 and prints `Hello from Lykn.`.

Independent cold workspace `/private/tmp/p15-read-composed-cdc` receives only
the produced **fs** package, with no named-options helper package. Its minimal
local `project.json` is supplied explicitly. Native and actual public compiler
both emit a **52-byte** program:

```javascript
console.log(await Deno.readTextFile("sample.txt"));
```

Both bounded-permission runtimes exit 0 and print
`Hello from independent cold package.`. A no-library control emits **17 bytes**
and prints `42` without runtime read grants. The staged fs package occupies
**56 KiB on disk** according to `du -sk`; this is filesystem allocation, not
application payload. The read program contains no helper/companion import or
parser payload. Size difference is the actual host call/await syntax; the
compile-time library is not bundled into the application.

## Receipts, limitations and retrospective

`artifacts/cdc-composed-*` retains exact independent raw canonical/cites,
ancestry, harness, explicit thrown-outcome, example, cold runtime and size logs,
tool hashes and compact proof archives. `cdc-composed-proof.tar.gz` includes
all three fresh harness workspaces, staged producer output/receipts, inputs,
outputs and Lykn observers. `cdc-composed-cold-proof.tar.gz` retains the
independent external cold consumer/package/config. The receipt inventory is
`cdc-composed-receipts-sha256.txt`. Prior pre-composition, handoff and CC failed
attempts remain intact.

The initial independent cold-public run already compiled and executed correctly
but its reviewer-only byte display threaded a property as a method. Original
exit-1 receipt is retained; correcting only that Lykn display yields exit 0 and
52 bytes. No generated JavaScript or product source was edited. Existing
unused-binding warnings and callback location limitations (native 0:0/public
no precise macro span) remain disclosed. Browser file-backed macro import is
intentionally refused; no browser host-filesystem claim is made.

Closing retrospective: provenance and negative-policy checks now use the same
actual composed compiler as package construction and runtime proof. Independent
structured public outcomes establish that rejected async reads fail before
emission, while cold relocation separates compile-time package size from
application payload. The earlier scheduling split has completed its deferred
gate without converting old-compiler positives into authority evidence.
Producer/source/build/runtime lease released after review. No source/Git changes,
network acquisition, Python, handwritten JavaScript helper or new dependencies.
