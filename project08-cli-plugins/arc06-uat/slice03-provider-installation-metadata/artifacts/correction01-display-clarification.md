# S03 correction01 display coverage clarification — 2026-12-13

After accepted readback/lease, CDC checked schema-contract133–135 against all
display sinks. The same untrusted v2 capability resource that appears in
requested/provided/missing consent flags also appears in local/registry success
preview `runtime grants: runtime_args.join(" ")`. Fixing only consent tokens
would leave the successful permission-vector representation shell-looking and
unquoted. This is coverage of finding4, not another defect category or iteration.

Root explicitly agrees: use the same tiny whole-argument single-quote renderer
for successful preview runtime argument vectors and missing/requested/provided
consent flags, including registry equivalents. Ordinary path interpretation
labels may remain clearly data. No general output-sanitization project, new
blacklist/resource restriction or legacy input change. Existing new renderer
and exact native output tests suffice.

CDC delivered clarification to active CC with no extra pre-edit hold; CC records
actual implementation/verification in its existing artifacts/cc-execution.md.
Original issued correction119 lines/readback retained unchanged, executed1/5.
Canonical37child/ninearc/platform/human gates unchanged.

CC acknowledged local success1201, missing-consent automatic/additional1249/1253
and all requested/provided/missing tokens; CDC explicitly also pointed to registry
success package.rs::print_registry_plan runtime-grants vector. No new hold.
