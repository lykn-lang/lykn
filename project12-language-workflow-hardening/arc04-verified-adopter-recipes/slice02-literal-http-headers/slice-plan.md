# S02 — Literal HTTP names at the Headers boundary

Closed10/10; exact paired delivery and actual planning checkpoint58cb9450 read back.
2026-12-17 v1.4. Owns D-2612-HDRS/DX06 and Arc04R02. S01 closed10/10 and
normal-published/read back planning03e480144d89d46d5db9b7edbd5754a15669b5c6;
source6564824fe0a4b95b9efd1928c74c54e3e1f42cc0 and
Bookc34ff525eae2c8587eefb2ec2a1fa5678fe0154a are actual delivered inputs.
Whole-arc authority/models/endpoints are the active project plan, not a new ask.

## Source-grounded contract

Keep intentional keyword lisp-case→camelCase semantics. Rust codegen/emit.rs
195–199 routes keywords through to_js_identifier; source guide01 ID-27 correctly
requires keywords for language object keys. Protocol spellings belong in native
Headers string pairs. Deno's documented Headers API matches names without case;
the Fetch constructor fills actual name/value pairs. The decisive negative is
missing hyphens, not different case. Primary references:
[Deno Headers](https://docs.deno.com/api/web/fetch/#interface-headers),
[Fetch Headers](https://fetch.spec.whatwg.org/#headers-class).

Chapter37 currently declares a misleading keyword cors object which its response
helper does not use. Existing literal Content-Type/Origin setters are correct.
Replace that unused example with one complete typed json-response helper using
four literal pairs: Content-Type=application/json; Access-Control-Allow-Origin=*;
Access-Control-Allow-Methods=GET, POST, OPTIONS; Access-Control-Allow-Headers=
Content-Type. Preserve data/status/JSON behavior and other route handlers.
Chapter12 teaches the language/protocol distinction with a real keyword control
and a correct literal Headers example. Chapter38's API client already uses
correct pairs; inspect it as a protected consistency control, no no-op edit.
Guide01 ID-27 gains the same boundary lesson without relaxing keyword guidance.

Allowed product paths: SOURCE docs/guides/01-core-idioms.md ID-27; BOOK
src/part8/chapter37/5-routes.md and src/part3/chapter12/3-keywords-as-keys.md.
No Rust/JS/runtime/program semantics/config/grants/dependency change, new server,
CORS credentials/policy product, app/renderer/Chapter39 or warning repair.

## Author readiness and discriminating proof

CDC retained full relevant source/Book/governing guidance from S01, refreshed
actual current changed contexts and Header emission/guide01 rules, read complete
three named Book pages and the two primary API sections above. Actual complete
Lykn witness and genuine empty project config are in artifacts/readiness01.
Strict PATH npm/node absence1/empty, new EMPTY XDG and warm Deno registry only.
First run1 was missing owning project.json; headers01.log preserves it. With
genuine empty config, same program0/15controls in headers02.log: four literal
response values, status and two JSON fields, four camel-header values and four
missing protocol names. No network/read/write grant or compiler repair needed.
This is author readiness, not candidate/independent acceptance.

The used payload binding warns28:1 because its receiver reads occur inside
top-level if forms. Preserve exact source/logs and real assertions unsuppressed;
this is an additional direct structural witness routed to existing P07 A3-04/
UNUS-IF-01, not a diagnosis of identical cause or a new warning audit. Arc04's
prior source delta is prose-only, so no Arc04 runtime repair caused that warning.
No warning-free claim or product note is needed for this auxiliary verifier.

## Ownership and gates

SOURCE /private/tmp/lykn-p12-a03-source,codex/p12-a03-source; BOOK sibling
lykn-p12-a03-book,codex/p12-a03-book. PLAN /private/tmp/lykn-p12-a03-planning-sync01.
CDC owns all Git/ref/planning/review/integration. Fresh selected6LunaHigh CC
first reads full manifest and writes only cc-evidence; CDC reviews and commits
actual pre-edit checkpoint before exclusive paired product ownership transfers.
Max5 issued follow-ups, preserve initial and every numbered prompt/attempt.

Candidate exact committed pair, full source make check including its changed
source fence, publishing/five packages/citations/two npm bodies UNRUN. Execute
the actual taught Book response helper, extracted without alteration by Lykn
logic into a complete scoped-native driver, against all15controls. Normal Book
fence compilation is a distinct population, nonzero per changed file; preserve
existing two fragment exclusions and any actual additional skips explicitly.
No runtime grant injection or hidden config. Book tools/normal HTML+EPUB and
actual context/hrefs/nav, with new literal paths and FOUR OTHERactor checks.
CDC independently reviews/reproduces, then fresh refs/necessary safe composition,
FF-normal release0.6/Bookmain pushes, exact CI/public Pages/latest asset digest/
payloads and integrated fresh host/fivepackages/actual header route. Complete
close/retro/planning normal push/readback precedes S03. Projectwide human/edition
and original Mycelium workflow remain separate; no implicit whole-project close.

## Assignment history

Initial e0e6c60e read fully; actual source-cited intake and additional routed CF
posture reads complete before edits. CDC independent clean pinned HEAD/status/
index checks and reviewed committed release recorded in cc-evidence.md. H01done,
no semantic change/follow-up. Exclusive paired product work transfers on actual
checkpoint SHA communication; CDC no competing execution.

Initial cc-prompt.md issued intake-only; selected fresh CC reads before a
CDC-reviewed committed release. No dependent edits. Follow-ups0/5.
