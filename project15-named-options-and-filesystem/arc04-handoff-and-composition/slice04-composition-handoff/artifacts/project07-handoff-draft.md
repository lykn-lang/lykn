# Draft handoff: Investigate Deno JSON YAML support

To **Investigate Deno JSON YAML support**: Project15 supplies an opt-in way
to express file reads and writes while keeping JSON parsing, validation and
errors ordinary Lykn/Deno code. This draft prepares that input for Project07;
it does not close its research or operator-review rows.

Pending source is `77db2b42e51b0acbcc1eafeb650a7155a8baf489`, tree
`91cb356fdf7b6c42f23e768e37a0a96ae6a626cc`. **Final accepted source pin and
filesystem Book pin are unresolved. Do not present this candidate as final.**
Accepted read source is `52172fdf65165026982496114717f4fe12dfa73d`;
accepted compiler core is `ff3617b80df3223f7aea0bc190aa5ba9ba80cc2f`.
Book macro/named-option/await-only teaching is accepted at `755ac9f7`,
`181c5c00`, `c2892be7` respectively; filesystem BF-01–03 remain open.

## Stage from the authoritative source checkout

Use a canonical absolute source root containing the final selected ref.
Supply absolute paths to an approved Lykn 0.6.0 executable and native esbuild
0.25.5, their independently checked SHA-256 values and source identities.
The proven pilot platform is `darwin/aarch64`; use the actual tool/host
platform, not a copied value from another machine. No tool download or
Node/npm installation is part of this command. Existing cached compiler
dependencies must already be available for `--cached-only` execution.

```sh
cd "$SOURCE_ROOT"
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  lib/companion-producer/produce.lykn -- \
  "$SOURCE_ROOT" fs "$COMPILER" "$COMPILER_SHA256" "$COMPILER_SOURCE" \
  "$ESBUILD" "$ESBUILD_SHA256" "$ESBUILD_SOURCE" "$PLATFORM" fs-workspace.json
```

`COMPILER_SOURCE` identifies the supplied compiler's provenance;
`SOURCE_ROOT` identifies the package source checkout. Record both separately.
The producer checks hash/version/platform and records supplied source IDs;
it does not independently attest how a tool was built. Pilot esbuild source
is `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, darwin/arm64 binary SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
The pending CC proof uses compiler SHA-256
`336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`;
final handoff must reconcile the selected compiler receipt and final source.

The shipped `fs-workspace.json` selects `lib/named-options` and `lib/fs`
with the Apache-2.0 contract. The source root needs its real LICENSE.
The producer ignores unselected siblings, snapshots selected inputs, bundles
the helper into the companion and retains notices. It invalidates
`target/fs/current` before validation; run only one cooperating producer
per source/output location. Successful output is
`target/fs/current/fs/{mod.lykn,macros.js,...}` with admitted dist metadata.
Retain the corresponding `target/fs/runs/<id>/receipt.json` and tool receipts.
These are local artifacts, not registry publication.

## Qualified imports and options

The actual examples live two directories below the source root, so use:

```lykn
(import-macros
  "../../target/fs/current/fs/mod.lykn"
  ((alias read-file fs:read-file) (alias write-file fs:write-file)))
```

Resolve a relative import from the importing source file. A relocated app
must carry the staged fs package and adjust that path (for example
`./fs/mod.lykn` beside the app). Import-map/package deployment remains a
separate owner decision; do not substitute an unpublished `jsr:` specifier.

| Option | Read | Write |
| --- | --- | --- |
| `:path` | Required expression, once | Required expression, once |
| `:data` | Not admitted | Required expression, once |
| `:format` | Literal `:text` default or `:bytes` | Same |
| `:mode` | Literal `:async` default or `:sync` | Same |
| `:if-exists` | Not admitted | Literal `:replace` default or `:error` exclusive creation |

Unknown/duplicate/missing options and dynamic selectors reject at expansion.
Expressions retain their written evaluation order, including data before
path. Async mode emits explicit await in the caller; it does not convert a
synchronous function. Use an explicitly async callable or module top level.
Direct Deno promise APIs remain available for explicit promise composition.
Host errors and permissions remain applicable; no runtime macro/helper import
is emitted, and no extra atomicity or durability guarantee is provided.

## Run the actual JSON examples

Pending source files are
[increment-json-sync.lykn](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/examples/surface/increment-json-sync.lykn)
and [increment-json-async.lykn](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/examples/surface/increment-json-async.lykn).
These links locate the task checkout; the immutable source authority for this
draft is `git show 77db2b42:<path>` in the language repository. Replace the
ref with the final accepted pin during finalization.

Both export typed `increment-json(source-path, destination-path)`, return the
destination string, reject a non-object/array/null or non-finite numeric `n`,
reject overflow, preserve the other JSON values with `assoc`, and serialize
with `JSON:stringify updated null 2`. Their I/O shapes are:

```lykn
;; In the synchronous func:
(bind raw (fs:read-file :path source-path :mode :sync))
;; Parse, validate, increment and serialize before writing.
(fs:write-file :path destination-path :data output :mode :sync)

;; In (async (func increment-json ...)):
(bind raw (fs:read-file :path source-path))
;; The data-first spelling demonstrates preserved operand order.
(fs:write-file :data output :path destination-path)
```

The complete source links include the validation, `try`/`catch`, contextual
message naming both paths, preserved `cause`, and actual command-line entry.
Use **distinct physical input/output files**. The example does not enforce
same-file protection or provide transactional replacement. Read/parse/validate/
serialize failures occur before the write; a failure during writing has the
host's guarantees. JSON number precision/formatting follow the host APIs.

```sh
"$COMPILER" run --no-prompt --cached-only \
  --allow-read="$INPUT_JSON" --allow-write="$SYNC_OUTPUT_JSON" \
  examples/surface/increment-json-sync.lykn -- "$INPUT_JSON" "$SYNC_OUTPUT_JSON"
"$COMPILER" run --no-prompt --cached-only \
  --allow-read="$INPUT_JSON" --allow-write="$ASYNC_OUTPUT_JSON" \
  examples/surface/increment-json-async.lykn -- "$INPUT_JSON" "$ASYNC_OUTPUT_JSON"
```

Run these from `SOURCE_ROOT` after staging. Use separate outputs when comparing
the modes and retain the input byte hash. For the Project07 positive fixture,
the parsed output must equal the entire input tree except `n` incremented
once, including exact own keys such as `__proto__`, `constructor`, `a:b` and
the empty string. Existing destinations are replaced by the default; use
`:if-exists :error` deliberately when exclusive creation is the wanted API.
Missing/malformed input must leave a pre-existing output sentinel unchanged.
Run negative permission controls without broad runtime read/write grants.

## Evidence and remaining Project07 work

[AT-01 final assessment](../../../../project07-core-library-research/arc02-lykn-authoring-evidence/slice02-json-files-and-modules/artifacts/at01/final/assessment.md)
retains the original exclusive-create interface limitation and replacement
specimen's 66/66 native checked/stripped/public, unformatted/formatted results.
Project15's [pending S04 CC proof](../../../arc03-named-options-fs/slice04-write-file-and-composition/artifacts/composed-write-results.md)
reports the actual three compiler paths, physical read/write branches,
ordering/once/throw/permission controls, full JSON-tree and sentinel checks,
both literal examples, cold fs-only relocation and a no-library baseline.
Those are CC claims pending the separate independent S04 review. This draft
performed no runtime replay or build and claims no additional green cells.

Before this handoff becomes final, record independent WF-01–04/FH-01–03
dispositions, final source/tool/package hashes, final filesystem Book pin
and literal/fence/render evidence, exact publication status and operator
source-shape judgment. Preserve all historical failures and limitations.

Project07 retains its queued module/async AT-04 work and AE-02–06 synthesis,
attribution, operator and owner dispositions. It also retains JSON decoder/
domain composition and original JSON re-pin, YAML reader/document/resource
and library research, licensing/bootstrap/home proofs and separate JSON/YAML
handoffs recorded in its current ledgers. This bounded file macro delivery
does not select a YAML implementation, establish arbitrary numeric fidelity,
close broader filesystem fault tests, or authorize a research/library restart.
No Project07 source or ledger was changed. Source release integration,
registry publication and Book deployment remain separate owner gates.
