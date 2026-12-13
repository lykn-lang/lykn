# S08 correction 04 independent resolver review

Separate Sol 6.2 High CDC in Autonomous Mode independently verified
`ef7e8beae6f6d1fd9a21e3847bbde4175e715283` on
`codex/qualified-adt-core`, tree `48e1a936d63cdb5d9fc591f055a0a11032a53f55`,
parent `f99740b606013ccfc4f8cad69cce55b26dfd297f`. The source was clean
at intake and handback. The two changed files are
`packages/lang/binding-projection.js` and
`test/expander/binding-projection.test.js`, with both co-author trailers.
The ordinary compiler, Source and fragment entries, origin producer,
package manifest and embedded sources match the preceding pin.

**Disposition: pass the private resolver checkpoint.** The independent
correction 03 holds clear. All seven final PI rows and BS-08 remain open
for rewrite, transport, activation and final composition verification.

## Discriminating replay

| Witness | Exact result |
| --- | --- |
| Escaped overlapping label and escaped suffix decoy | Distinct exact labels have distinct decoded selected keys. Breaks select the exact declaration across the active label chain. The escaped preferred suffix is retained. Disjoint siblings and separate callables reuse keys. Same-exact duplicate status and unresolved exact lookup remain distinct controls. The 66 label-specific checks independently compare the label and occurrence tables and reconstruct physical break targets using reported statement paths. |
| Forced rename in simple catch | The declared var and catch target have distinct IDs with one selected key. The one initialization write retains the declarations' allocated key, its original binder slot and the actual execution region. |
| Initialized var patterns inside simple catch | The array leaf is recorded once. The two-leaf witness reports one execution-site write per leaf, one to the catch and one to its var identity. Raw values `7 19` and `undefined 19` discriminate the targets. |
| Nested catches | The same-exact nested case reports one write to the inner catch. Its raw output is `7`, `11`, then `undefined`. In the different-exact case the planner targets the outer exact catch and separates the inner physical blocker. Its ordinary raw output retains the preceding physical behavior. |
| No initializer and catch grammar | Different-exact uninitialized var and simple catch keep the same safe preferred key and report no write. The distinct-exact destructured-catch no-use grammar case still splits the normalized duplicate. |
| Rest binding with nested default | The closure continues to read its parameter identity. The body var is a distinct identity in the same physical group. Raw `[41,7]` and the plain rest/destructuring cases retain their previous results and distinguish the split condition. |

Primary source evidence is in the exact pin's `binding-projection.js:140–190`
and `:241–249` for parameterized pattern provenance, `:457–464` for
rest-expression detection, `:591–669` for catch grammar and one-time
initializer-write collection, and `:1027–1085` for label allocation and
final physical occurrence keys. Preliminary c04 expected failures were
qualified against archived f99740b, and those receipts remain in the packet.

## Exact-pin evidence

| Check | Independent result |
| --- | --- |
| Opening oracle plus retained addenda | 109 opening, 17 addendum and four earlier edge assertions pass. |
| Correction-specific assertions | Four encoded-label, four nested-rest, ten supplemental label and 53 catch initializer assertions pass. |
| Independent lookup | All 238 ordinary value/write physical lookups and 66 label occurrence/physical-target assertions pass. Synthetic catch writes have their separate ID, cardinality, key and execution-region assertions. |
| Ordinary writer | All 68 byte comparisons pass, including 31 against correction 02. All observations preserve input, normal and opt-in writer output, per-form AST parity and repeat determinism. Of 67 raw executable modules, 50 succeed and 17 retain expected syntax/TDZ failures. The remaining bare fragment has private plan and writer comparison evidence. |
| Source, fragment and namespace | Two strict Source and two fragment outputs match the accepted writer. The emitted Source programs run with `[ 7 ]` and `8`. All six declared JSR namespace inventories match S11, and all four private resolver and writer-projection subpaths receive `Unknown export`. |
| Focused checks | Two-file Deno lint and cached-only check exit 0. Focused S08, S11 and product tests pass 108 cases and six steps. |
| Full suite | `make check` exits 0 with 1,643 corpus cases and 73 steps, 482 documentation cases, workspace Rust tests, Clippy, formatting and cited paths. |
| Cold M6 | The isolated targeted Rust test passes, with 84 strict Deno cases and six steps, and 18 canonical/embedded/materialized comparison receipts. |
| Cited paths and artifact size | Separate cited paths pass 64 documents and 601 historical citations. Bundle size is 51,519 bytes gzip under 81,920, with historical baseline 27,630 and the existing astring/esbuild warning. |

## Reproduction and handback

`REPLAY.md` and `REPLAY-C04.md` give commands and frozen input layout.
Archive the exact candidate commit to recreate `candidate-ef7e8be/` and
use the accepted baseline archive for the identifier decoder and ordinary
Source controls. The candidate observation NDJSON covers
`correction02/fixtures/*.lyk`, `controls/*.lyk`, `addendum/*.lyk`,
`catch-followup/*.lyk`, `edges-f99740b/*.lyk` and
`correction04-new/*.lyk`. The archived proof includes root status
logs, all author-created Lykn probes, generated probe launchers, raw outputs,
and the strict M6 child command/status/output and comparison receipts.

Full and targeted tests used current source and scratch-owned offline
Deno/XDG/TMP/npm caches. Scoped lint/check and cited paths used the
independently seeded Deno cache. No authored Python or handwritten JavaScript
research helper ran. The review made no tracked source, planning, Git, network,
publishing or release change. Source/build ownership returned at clean
candidate head with all sessions terminal.
