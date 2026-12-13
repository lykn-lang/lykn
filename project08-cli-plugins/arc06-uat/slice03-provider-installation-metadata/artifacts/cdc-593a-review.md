# S03 initial candidate independent HOLD — 2026-12-13

Source candidate593a0a1d9cf2348ba095ae755403e3ccf6089926,
tree1ffb8921ab4fad08028d4f729468c52e0b13bdd6, clean at returned lease.
CDC independently inspected raw contiguous trailers and the complete15-file
delta. Review covered full config558-line addition/presence/admission tests,
dist/main/store deltas; full onboarding690-line and package690-line diffs;
generator/template/docs/examples; add/create/dist tests. A tool result truncated
an attempted grouped read; all affected ranges were recovered in bounded reads
before this finding set. Current frontend test520–725 was read fully: native
build versus public mod.js API emissions are separately attributed; adapter
copies metadata/assets; complete cli.js/mod.js snapshots precede add and remain
checked after add/all invocations with buildPolicy existing. This source review
does not substitute for own corrected-candidate execution.

Four findings hold local acceptance; no source fixes were made by CDC:

1. Bundled generator's OWN packages/plugin-create/deno.json remains version1,
   contrary to issued step7. Generated child template is2; these are distinct.
   Keep immutable public fixture0.1.0 at1. Root identified the omission; CC's
   original execution record explicitly retaining1 is preserved as history.
2. normalized_capability_path checks drive shape before removing optional './'.
   Actual owned public add dry-run with declared read './C:/foo' and exact grant
   returned0 and printed normalized C:/foo. This violates the metadata grammar,
   without implying a Windows runtime result. Healthy './config/file' and '.'
   requests/grants each returned0. Reject drive shape after normalization too.
3. Metadata validate_capability_host accepts example.org:+80 because u16 parse
   accepts leading '+'. Actual metadata containing a valid selected declaration
   plus this malformed UNSELECTED declaration returned0. Selecting malformed
   declaration with its matching grant returned2 from existing runtime lexical
   validation. This contradicts validation of all declarations and the promised
   shared lexical authority. V2 length/port-range/reserved-name bounds must stay
   separate from unchanged legacy/manual/runtime input acceptance.
4. format_registry_grants uses Rust debug double quotes around resources rather
   than safe shell argument quoting. Actual missing-consent preview2 rendered
   `--grant=read="config/$(probe)"` and
   `--grant=write="output/$HOME/quote'λ"`. Metadata text was never executed.
   Whole-argument single quoting with apostrophe escaping preserves useful
   literal flags without forbidding valid resource data.

Owned native control root /private/tmp/arc06-cdc-s03.P1KdWg; pinned593 binary SHA
6add2a816342220e985150fd6aac1229d84b1d623289014c5bc5c3e848d1ab20.
Commands ran in its separate consumer against generated ../grammar-probe;
every probe was plugin add --dry-run, source fixtures owned by CDC and restored
afterward. Raw archive [cdc-593a-controls.tar.gz](cdc-593a-controls.tar.gz) SHA256
a720614046bf823304534ccbe9d13570e5659d7e141bccbe546cfe94b452b855 contains
drive-bypass0, unselected-plus-port0, selected-plus-port2, untrusted-display2,
healthy-relative0/healthy-dot0 outputs and original metadata. Tool exit status
is recorded here from actual native tool results; raw files contain stdout and
stderr. No hosted/platform or public-v2 proof is claimed.

## Evidence/process qualification

CC reports unchanged escalated make check0 at593 after ordinary gate cleanup
permission denial2, package-list0 and named frontend1/1. It retained no raw
files/count extraction for those commands, only tool-transcript attestation.
Documentation482 and visible CLIbin254/create10/add13/dist9 are attested; no
unseen aggregate Rust/Lykn/package count is inferred. Initial593 was NOT rerun
merely to repair recordkeeping. Already-needed corrected-candidate gate must
capture stdout/stderr to named owned raw files, tool status, populations and
package inventory, then retain durable evidence. Earlier assertions remain
qualified; no retroactive compliance or independent593 full-gate claim.

CC again placed cc-execution.md at slice root despite explicit artifacts/ path.
CDC moved its65 lines UNCHANGED into artifacts/; before/after SHA256
3e2f24686ba4ab4631c73e69e9b43a7597dbabe4015b90f47df41b989b54087c.
Closing-report link corrected, authored content/history otherwise retained.
This is a repeated process finding, not correct placement at time of execution.

Correction01 is the first executed S03 correction only after accepted readback,
0/5 until then; S01used3/S02used2 retained. All nine S03/37 child/nine arc rows
remain canonically OPEN. S04 waits local S03 pass; final latest Linux/affected
review/fresh composition and Duncan's UAT endpoint remain separate.
