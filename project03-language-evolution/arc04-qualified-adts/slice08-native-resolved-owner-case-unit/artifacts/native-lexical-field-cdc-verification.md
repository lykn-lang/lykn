# Independent CDC: native declared-field owner capture

**ACCEPT the bounded declared-field checkpoint** at clean source
`792bd5c597c7be3984b67cc8beaf201f3e1bc08f`, tree
`43a7653efea72616af6a49c67a5293faf55fae48`, sole parent
`345cdfcd30edd6e26a16e7713780d64ab6df9433`, branch codex/adt-native-owner-unit,
worktree /Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering.
Issued assignment: planning de4c21f2, S08 cc-prompt-iteration03.md.
NO-03/04/05 remain open beyond this checkpoint.

The source/build lease was returned immediately after the final gates. No
tracked edits, planning/Git/remote mutation, source timestamp workaround,
test weakening or release integration was performed by the reviewer.

## Source judgment

Read all six committed paths, the full new code/tests, surrounding resolver,
binding grammar, classified forms, owned-unit and DTS interfaces. No blocking
defect found in the issued field-only contract.

- analysis/mod.rs builds the complete exact raw-owner catalog in the existing
  first collection pass and observes source order in the existing second pass.
  Successful units retain only captured field facts; no extra macro replay,
  complete AST copy or persistent alias graph is added.
- lexical_owners.rs lookup distinguishes present Ordinary from Absent, so
  shadows cannot fall through to forward owners. A scalar/group pair reads
  its initializer before installing its result. Only plain exact atom
  initializers can alias; colon/dot/brackets, computed/conditional values and
  destructuring leaves become ordinary. Direct inline export aliases work;
  Async and other declaration wrappers cannot create aliases.
- Fields capture at their actual incoming frontier before the declaration
  introduces its owner. Later ordinary bindings cannot reinterpret stored
  fields. Flat compatibility case names and prelude metadata are not owners.
- Raw imports/kernel/wrappers reuse resolver's enclosing declaration grammar.
  Its new predicate adapter preserves the original caller's dispatch rules;
  classified calls do not become declarations based on their spelling.
- Captured refs resolve through LocalTypes' Arc-domain check into the same
  owned AST. Structural field locators are positions, not semantic identity.
  Genuine analyzed-unit tests assert actual OwnerRef identity for direct,
  grouped/forward and macro-expanded aliases as well as meaningful misses.
- One private builtin enum reproduces all11 old DTS spellings. Builtins bypass
  owner lookup. Shared private callbacks feed both union fields and exported
  constructor parameters; public low-level helpers keep their signatures and
  raw fallback. JS lowering, kernel serialization and runtime guards are intact.

## Fresh build and exact gates

Initial candidate binary SHA256 and final rebuilt SHA256 are both
`bde7a46341c515d19a5726ad3d0f09633578267889ddf8e3875c95f57cd95f0e`.
The reviewer explicitly ran cargo clean -p lykn-cli --release (20 files,
12.3MiB removed), then canonical make check. The log records actual
lykn-cli release compilation and5.59s release completion. No stale copied
binary or timestamp manipulation substitutes for that rebuild.

| Gate | Actual result |
| --- | --- |
| Canonical make check |Exit0;1,966 Rust tests across51 successful target reports,0failed/ignored;1,660 JS/Lykn tests with73steps;482 documentation blocks passed,15 skipped. |
| Focused analysis |124passed, including5 lexical owner tests on real successful units and actual macro expansion. |
| Focused DTS |32passed, including the unchanged builtin/public helper controls. |
| Focused resolver |40passed after the predicate adapter refactor. |
| Relevant CLI integration |13passed: semantic preparation5, compile validation3, match validation5. |
| Explicit committed citations |Exit0,64documents/601historical citations; also passed inside Make. |
| Source checks |Clean exact pin/tree, correct mandatory contiguous trailers, six-path scope, diff-check0. |

The full gate used authorized narrow network escalation for its real cold
JSR tests, with owned scratch caches/TMPDIR. It passed its first run; no full
gate failure was omitted. Rust denominator output is produced by the actual
compiled summarize-rust.lykn over the retained canonical log.

## Independent native consumer matrix

The frozen before executable was copied from accepted345cdfcd and hashed
before/after copy and after calibration:
`c835adeb55be01947fc2b5f866be99862944f22f0f3022ad2313d3de431ddcfa`.
Every after command invokes the freshly rebuilt candidate binary.

Before and after each record50 actual fixture compilation invocations:
12 specimens x checked file/stripped file/checked kernel JSON/stripped kernel
JSON =48positive exit0; two distinct known-boundary file compiles exit1.
No conceptual namespace-alias program is executed. Only the ordinary
object/member control is used for runtime acceptance.

All48 corresponding JS/kernel JSON files compare byte-for-byte equal.
All11 DTS specimens exactly match the contract's targeted expected changes
or unchanged raw fallbacks; all11 stripped DTS equal checked DTS. Both fields
and exported constructor parameters are checked. All48 stderr warning-line
multisets match, preserving warning text/counts while allowing inherited
HashMap ordering; every original raw stderr remains included.

| Distinct witness | Observed after |
| --- | --- |
| Lowercase grouped aliases to later WirePacket |Both chained/lower-owner field and ctor types become WirePacket. |
| Earlier alias targeting later ordinary alias |Early never remains never; only initialized LaterAlias becomes WirePacket. |
| Field snapshot before/after ordinary shadow |BeforeShadow becomes WirePacket; AfterShadow remains local-alias. |
| Named/default imported local |imported-alias remains raw in both consumers; no producer module is fetched or executed by the fixture. |
| Raw mutable kernel barrier |kernel-alias remains raw. |
| Member, bracket index, conditional initializer |member/index/dynamic remain raw. |
| Builtin priority |string remains string despite same-named alias; numeric becomes WirePacket. |
| Exact source-name mismatch |raw-owner stays raw, despite matching rawOwner after JS normalization. |
| Direct inline export alias |Both field/ctor parameters become WirePacket; existing exported alias value declaration remains unknown. |
| Actual macro-produced direct bind |Both macro-alias types become WirePacket; the replay guard does not fire. Fielded Type syntax is not transported in this macro. |
| Ordinary real value/member program |Checked and stripped real Deno runs both exit0 and print[41,42], identical to baseline. |
| Fielded macro boundary |Unchanged exit1,0:0 expected type keyword at position0. |
| Qualified lowercase pattern boundary |Unchanged exit1,3:17 unrecognized pattern. |

Three own candidate declaration files (forward group, builtin/alias and
macro alias) also pass an actual offline deno check batch using Deno2.9.6 /
TypeScript6.0.3. The corresponding baseline batch exits1 with the retained
syntax error from a hyphenated alias type in its first file. This is an
independent static declaration consumer; it does not load prospective runtime
namespaces or claim all unchanged fallback declarations are type-checkable.

## Evidence construction and retained attempts

All authored orchestration/comparison/counting code is Lykn:
capture-before.lykn, capture-modes.lykn, capture-after.lykn,
compare-field-parity.lykn, compare-warning-lines.lykn and summarize-rust.lykn.
They invoke the real native CLI or inspect its actual artifacts. Their JS
files are generated compiler output. No Python or handwritten JavaScript
evidence helper, mock compiler or copied implementation was used.

The first scratch comparison helper incorrectly used a method call on a
parenthesized expression. The accepted compiler rejected it with the
existing diagnostic. Original source and failed compile receipt are preserved
as candidate/compare-attempt01.source.lykn and compare-compile-attempt01.*.
The helper was corrected to ordinary threading and then passed. This was
review-tool syntax, not a product failure or a source/gate change.

CLI/focused/full cwd is the task worktree for Cargo/Make and this scratch root
for direct captures. DENO_DIR is the copied scratch deno-cache. Candidate
XDG_CACHE_HOME/NPM_CONFIG_CACHE/TMPDIR are candidate/{xdg,npm,tmp}. Main native
commands are recorded in the Lykn capture sources; capture logs preserve one
JSON status per invocation and per-command raw stdout/stderr/status. Direct
runtime flags are --no-config --no-remote --cached-only --no-npm --deny-net
--no-prompt. Read/write/run grants on the Lykn evidence drivers name only the
actual CLI and relevant scratch folders. Full/focused/citation logs and
numeric statuses remain candidate/. The archive excludes caches and binaries.

## Limits and downstream impact

Only top-level declared constructor-field owner candidates and their native
DTS spelling consumer are accepted. This does not implement final field
TypeRef typing, function/header/nested queries, qualified expressions or
patterns, runtime namespace/token behavior, imported owner interfaces, named
graphs, general inference or public compiler parity. The known fielded macro
transport and dist declaration stub boundaries remain separately open.
NO-03/04/05 and original LC/QA/module/library/book/human gates retain owners.

The source/DTS audit should receive the exact345cdfcd..792bd5c5 range and
its changed native annotation spellings, while JS/kernel output and warnings
remain preserved. No release merge, push or publication follows this review.
