# Arc06 S01 refinement01 — exact supported manifest values

Issued 2026-12-12 to the same approved OpenAI gpt-6-luna/high CC. Exact path:
`arc06-uat/slice01-local-plugin-onboarding/cc-prompt-iteration01.md`.
Predecessor: `cc-prompt.md` at planning925f02a9. Source remains clean task
`codex/cli-plugin-onboarding` at08a20a1aa6da782d01c17244377a4d8a60f3e698.
CDC `/root/cdc_arc06` owns design/planning/independent review; root owns external
authorization/transport. No source implementation or executed repair occurred
before this refinement: initial assignment is superseded before edits, executed
corrections remain0/5. Preserve both issued files.

Execute the initial prompt in full except the narrow editor representation,
supported-input boundary and closing-record ownership amendments here. All nine
rows, local add/buildPolicy/runtime/transaction/public-process/native full-gate/
Linux obligations remain. No source/metadata version change or registry/book work
is added. Retain your initial full reading/source coverage; reload any uncertain
required contract on recovery. Current required-full documents are this prompt,
initial prompt, current slice plan and ledger; also read the arc plan's current
editor decision/UAT finding and S01 assignment history in full before edits.
All initial reading dependencies remain applicable. Existing coherent intake
may be retained with exact extents/source state rather than falsely called a new
read. Final contract readback names this refinement and the limitation below.

## Reproduced design gap and bounded disposition

Root noticed that serializing arbitrary unrelated numbers through plain
serde_json::Value can change their meaning. CDC inspected pinned serde_json
1.0.150 in the actual Cargo registry: Cargo.toml features64–78 and original
feature docs60–82; number.rs18–95/280–309; value/de.rs110–148;
de.rs106–133/491–523. Its default number representation is i64/u64/f64;
arbitrary_precision is string-backed but changes Value's private-marker-key
interpretation. The raw_value feature also alters Value marker handling.
Do not enable either feature or redesign discovery merely for this installer.
An earlier proposed Value/preserve_order-only recipe was insufficient; no code
or loss occurred. This refinement resolves the gap prospectively.

Root explicitly accepted a bounded input contract: truthful no-mutation refusal
where exact safe editing cannot be established; no broader numeric/config CLI
population or general JSON framework is required here. Root then accepted the
concrete method below and required its limitation to be visible as UAT debt.
This is an accepted explicit boundary, not full arbitrary-JSON support.

## Binding editor method

Use a small private ordered JSON node and custom recursive Serde visitor in
the actual onboarding/editor implementation, using existing IndexMap/Serde.
No new dependencies or serde_json feature changes. Do not create a separate
validator/tool/framework. Representative uncompiled shape:

```text
OrderedJson = Null | Bool(bool) | String(String)
            | Signed(i64) | Unsigned(u64)
            | Array(Vec<OrderedJson>)
            | Object(IndexMap<String, OrderedJson>)

deserialize_any(visitor):
  null/bool/string => corresponding node
  i64/u64 => exact integer node
  f64 => reject automatic editing; no config/cache/state writes
  sequence => recursively decode every child
  map => decode String key, reject duplicate before insertion,
         recursively decode every child; retain insertion order

serialize => ordinary untagged JSON, preserving ordered maps and exact integers
```

Actual Rust enum/struct visibility and private function names are local
discretion. Serde derive may serialize this untagged shape; deserialization
must be explicit for duplicate rejection and numeric refusal. Library public
errors remain typed; private parse errors carry meaningful context. The visitor
must consume the complete document and reject trailing data. Preserve the
native parser's recursion limit; do not enable unbounded_depth or unsafe code.

Accept only exact ordinary JSON integers delivered by native i64/u64 callbacks.
Reject every f64 callback: decimals, exponents, negative zero and out-of-range
integers. A native number-out-of-range parse error also fails unchanged. Do not
recover an oversized number by converting its already-rounded float back to
integer/string. Do not accept it by comparing against another parse of the same
lossy algorithm. String values containing digits/signs/decimal text are ordinary
strings and remain supported. Literal keys such as
`$serde_json::private::Number` and `$serde_json::private::RawValue` remain ordinary
keys; no feature or marker-driven coercion is allowed.

Use the ordered node for the full proposed manifest, including root/lykn/plugin
containers. Convert only the already-validated schema fragments necessary for
the existing catalogue/provider validator; never rebuild unrelated values through
Value/f64. No `preserve_order` feature is needed with ordered nodes. Verify the
workspace dependency feature graph (`cargo tree -e features -i serde_json`) before
relying on default callbacks; unexpected enabled arbitrary/raw numeric features
hold this narrow method for CDC disposition rather than silently weakening it.
The pinned workspace manifests themselves declare only serde_json="1".

The existing snapshot→plan→preview/noop/commit transaction is unchanged. Any
unsupported numeric value anywhere in a manifest makes add/dry-run fail before
mutation with a clear unsupported-safe-editing diagnostic and the unchanged-file
guarantee. This deliberately includes unrelated numeric settings. Do not suggest
changing the setting's numeric value to make installation pass. Advanced manual
registration remains available; no new numeric-repair command is introduced.

## Discriminating native tests and visible limitation

Add focused tests through the real editor/add path (and inline visitor tests
where appropriate), not a parallel test-only parser:

- Exact i64::MIN, i64::MAX and u64::MAX unrelated values, nested arrays/objects,
  booleans/null/escaped strings survive successful add with exact integer values,
  original key order and unrelated registrations preserved.
- `18446744073709551617` (>u64), `-9223372036854775809` (<i64), long decimal
  `0.12345678901234567890123456789`, exponent `1.234567890123456789e-100`, `1e1000`
  and `-0` each fail without changing original bytes or creating plugin/cache/
  temporary output. Record native parse-overflow versus deliberate numeric
  refusal accurately. Dry-run must also refuse unchanged, not emit rounded
  proposed data.
- Literal unrelated marker-like object keys above, with ordinary string payloads
  and sibling fields, are preserved as actual objects in successful add. This
  rejects the tempting arbitrary_precision/raw Value coercion route.
- Digits/decimal/exponent text inside quoted/escaped strings remains supported;
  recursive duplicates and malformed JSON still reject unchanged as originally
  required. Repeat/no-op/conflict byte guarantees remain.

State this numeric support boundary in `plugin add --help`, source guide and
return. Do not advertise general lossless arbitrary-JSON editing. The current
S01-04 ledger explicitly includes this accepted boundary, root decision and
negative-control receipts; it cannot close on an unqualified preservation claim.
Arc finding A06-UAT-01 retains the UX debt: consumers with unrelated decimal/
large numeric settings currently need advanced registration; CDC owns revisiting
local raw/span preservation when concrete feedback or a broader input requirement
re-enters. This finding does not authorize an extra slice or its implementation.

Run all affected native editor/process tests and unchanged full `make check`
after source settles; supported-platform evidence remains current and separate.
No baseline/old job or parser-only check discharges actual public consumer proof.

## Closing-record ownership clarification and unchanged tooling/return

CDC retains all canonical plans, ledgers, prompts and independent review records.
This refinement additionally delegates only S01 `closing-report.md` to CC when
returning a real implementation candidate: write the actual doer-attributed
per-row proposed walk, command results, artifact inventory and bubble-up there.
Keep independent acceptance pending, including Linux if blocked. Together with
the initial delegated `artifacts/cc-execution.md`, these are your only planning
write paths. CDC commits those records serially after your lease return. This
corrects initial prompt's overbroad prohibition of CC close-record authorship;
it changes no acceptance authority.

All authored helper/script/orchestration/validator/evidence-processing/JSON/
command-construction logic for Lykn is Lykn, never Python/Node/handwritten JS/
Ruby/Fennel/shell-as-logic. No Python execution or parity exception. Product Rust
and native tests are appropriate. Native commands/simple filesystem lifecycle
and standard escalated patch transport are allowed. Keep generated outputs in
ignored target homes. No remote/integration/publication action is authorized.

Honor the original exact source file scope and named-file `git commit --only`
with contiguous Codex and Billo AI trailers. Use normal escalation for authorized
codehome writes/builds when required; do not copy/shadow the checkout. Return the
exact current refinement path/commit, all nine proposed dispositions with actual
evidence limits, corrected intake/readback, failed/blocked receipts, explicit
numeric support limitation/UAT finding, source status and source/index/build lease.

Author readiness: current clean08 and all original contract/source/guidance
remain valid; the narrowed representation follows actual native parser callbacks,
avoids unsupported precision/marker assumptions and has discriminating success/
refusal oracles. No dependent edits preceded the resolved method. Root accepted
the refusal boundary explicitly; no executed correction or acceptance is claimed.
