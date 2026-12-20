# Retained native matches and migration risk

The investigation covers the [frozen release and Book population](../baseline/README.md).
The release CLI decides whether the input currently succeeds. A second,
test-only observation exposes what the real native walker sees after
expansion. The [matrix](occurrences.tsv) identifies each occurrence by
unit, root ordinal and structural path. Empty paths are roots. Repeated
or synthetic source spans can occur and do not identify matches.

| Inputs | Reach analysis | Contain matches | Root | Nested | Unguarded fallback | No unguarded fallback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 430 language units | 412 | 35 | 9 | 76 | 74 | 11 |
| 975 extracted examples | 968 | 51 | 26 | 33 | 37 | 22 |
| Total | 1,380 | 86 | 35 | 109 | 111 | 33 |

All 144 occurrence keys survive the comparison without duplicates or
reordering. An unguarded fallback is a top-level binding or wildcard.
A complete finite family may need neither. No fallback is not a defect
count. The release CLI accepts the units containing 142 sites. Two Book
examples already reject, the guarded-only Filled example in §10.4 and
unknown Success in §18.6. Neither is an S02 migration.

The observer's `unproved-binding` bucket includes member atoms. Direct
readback of its 42 source and 39 documentation records separates 36 and
37 plain identifiers respectively. The other eight are label:value in
file-probe/macros, result:code in ported-surface-examples, Option:None
twice (including expanded type_test), both ZeroForms members in
adt-pattern-correctness, url:pathname in §28.4 and parsed-url:pathname in
§38.6. Alongside these 73 plain identifiers there are seven constructor
bindings and one unresolved member-call binding discussed below. The
remaining 55 sites are direct calls or literals. Do not treat these
syntactic categories as proof that the value belongs to a family.

## What a stricter check might affect

The four qualified fielded value bindings below are **occurrences** in two
accepted inputs. None shows an obvious missing case. They still need
actual changed-diagnostic comparisons, including warnings, before S02.
All other entries remain in the inventory even when unproved.

| Pinned input | Readback | Recheck |
| --- | --- | --- |
| `test/fixtures/semantic-roles/adt-pattern-correctness.lykn` lines 91, 94 and 107 | Two matches on outer-getter and one on wrong-inner-getter. Each starts with Option:Some, uses defineProperty on the payload and has a wildcard. | Preserve observable field reads and their order. Do not infer the inner type. Count as risk even if conservative effect handling drops the proof. |
| `docs/guides/00-lykn-surface-forms.md#46`, line 7 | a is constructed by Option:Some and both Some and None appear. | Whole-family coverage must succeed. The adjacent match on b is a singleton, separately owned by S03. |

Three Book §10.4 matches start from bare Soup, Filled and Apple. Their
legacy tags are mutable. The receiver in Book §14.3 block 5 is the result
of JSON:parse with a wildcard. It is foreign data. The same API appears
as a direct subject in match-structural-pattern-macros. The expanded
`test/surface/type_test.lykn` has synthetic locations. Its Option:Some
call is a direct producer at source line 78, with a separate singleton at
83 and parameter at 109. The strict proof can know more about a direct
call than a span-based observation helper. The one retained match in
`lib/htmx/runtime.lykn` line 629 uses the string parameter style. No ADT
proof follows from the repeated use of match syntax.

## What the two observers measure

The historical S25 observation request classifies surface inputs strictly
then collects and analyzes with relaxed rules. The [test-only patch](observer.patch)
uses the same input kind throughout, preserving lax .lyk handling. Under
strict observation 15 source sites previously reported as nonlocal split
into seven proved and eight observable-pattern sites. The four existing
document proofs remain. Analysis of Book §16.6 block 2 and §30.4 block 2
now agrees with the accepting CLI. Neither contains a retained match.

The [unit exceptions](unit-exceptions.tsv) include baseline rejects and
the two changed observer decisions. One source fails classification and
17 fail expansion. One document input fails reading, five classification
and one expansion. They contribute no retained-match claim. Among completed
units, analysis and actual CLI acceptance differ on 25 source and 18
documentation inputs. None contains a retained site. The observer does
not execute every CLI validation and emission phase. Keep the real CLI
as the authority. The final column is a bounded excerpt, with scratch
roots normalized. Consult the reproduced raw reports for complete errors.

## Observer limits and review history

Only the test build tracks possible value origins. It looks for a unique
captured local call at a nonzero span. This is an inventory heuristic.
It cannot serve as the production resolution strategy. A first version
lost value facts after shadowing completed declarations. Five positive
controls failed. After that repair an [expanded counterexample](../review/census-macro-span-shadow.lykn)
showed that a captured constructor and a shadowed call could share a
synthetic span. The final observer declines zero and ambiguous spans.
Its treatment of qualified namespace shadowing, unsupported expressions,
legacy names and effects remains conservative or approximate. Require a
real lexical occurrence in S02. The two [statement-let controls](../statement-let.md)
are unresolved by the observer even though the CLI accepts both.

The final test-only diff has SHA-256
`276cde91ddda38714d45526f981e993d86053ca56918c241ab5d24bdfe19e998`.
The tracked patch uses Git's suppressBlankEmpty option and hashes to
`f6d2f2b68fad8b8d9fb7ca132ebaa60d8db32f75be66c00520c4ae68ac76d39d`.
Applying it to an independent release index reproduced the original
diff byte-for-byte. All 26 filtered match-subject unit tests passed.
Both real request runs produced fresh reports. The patch stayed unchanged
across those runs. No observer change belongs on the release branch.

## Replay

Use the baseline instructions first. Retain those exact source, document
and CLI inputs. Use the same clone paths for both requests. Use a second
clean isolated clone C of the same language revision for the test-only
observer. Set R to this directory. No product file is changed in the
baseline checkout. The patch must apply cleanly to the isolated clone.
The tests require the request environment variable. A passing test alone
without the two actual reports is insufficient.

```sh
cd "$A"
mkdir -p target/strict
cp target/source-cli.json target/population-doc-report.json target/strict/
"$L" compile "$P/make-native-population-requests.lykn" -o target/request.js
deno run --no-config --allow-read="$S,$A" --allow-write="$A" target/request.js "$A/target"
deno run --no-config --allow-read="$S,$A" --allow-write="$A" target/request.js "$A/target/strict"
cd "$S"
LYKN_S25_NATIVE_REQUEST="$A/target/population-source-native-request.json" cargo test --locked -p lykn-lang --lib s25_native_observation_request_report
LYKN_S25_NATIVE_REQUEST="$A/target/population-doc-native-request.json" cargo test --locked -p lykn-lang --lib s25_native_observation_request_report
cd "$C"
git apply --check "$R/observer.patch"
git apply "$R/observer.patch"
LYKN_S25_NATIVE_REQUEST="$A/target/strict/population-source-native-request.json" cargo test --locked -p lykn-lang --lib s25_native_observation_request_report
LYKN_S25_NATIVE_REQUEST="$A/target/strict/population-doc-native-request.json" cargo test --locked -p lykn-lang --lib s25_native_observation_request_report
cd "$A"
"$L" compile "$R/census.lykn" -o target/census.js
deno run --no-config --allow-read=target --allow-write=target target/census.js target target/strict "$B" target
cmp target/occurrences.tsv "$R/occurrences.tsv"
cmp target/unit-exceptions.tsv "$R/unit-exceptions.tsv"
```

This inventory cannot certify runtime behavior, unobserved inputs, or
future diagnostic counts. The independent control suite must first
distinguish aliases from shadowed names. Repeat the population after the
[statement-let repair](../statement-let.md) and before activation.
