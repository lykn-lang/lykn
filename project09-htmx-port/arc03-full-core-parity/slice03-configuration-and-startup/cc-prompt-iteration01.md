# Iteration01: return actual parsed metadata

Project09 Arc03 Slice03, 2026-12-14. Execute this correction to the initial
cc-prompt.md on the same verified source lease; original allowlist, pins,
models, authority, six criteria and real gates remain binding. Current frozen
engineering proposal is1c6fd5e8a9b86c9b2eb4c81cea4a3aa63b5c7bdb. It is
provisional, not CS02 accepted. Read this fully with plan/ledger; append concise
intake and corrected/failing source identities to reproduction.

Independent reviewer built/staged the exact proposal in isolated scratch
/private/tmp/lykn-p09-a03-review-s03-jJHjuV and inspected actual runtime.js.
getMetaConfig evaluates JSON.parse inside a tail try/if but returns undefined;
its generated branch has JSON.parse(...), catch logging, then bare return.
Thus all present metadata is skipped by mergeMetaConfig, including truthy valid
objects. The existing cold-import/default test and green preliminary Make gate
cannot observe DOM metadata and do not discharge CS02.

Binding repair: implement explicit parse-result flow compatible with the pinned
compiler's known try semantics. Recommended: result cell initialized null; when
element exists, try reset! result to JSON.parse(element.content), catch logs and
retains null; return express result AFTER the try and conditional. Alternatively
use actual explicit branch returns whose compiled output is inspected. Missing
metadata and malformed JSON return null; truthy parsed value reaches shallow
replacement; falsy parsed values remain falsy and preserve old identity. Do not
silently normalize false/0/empty to an object. This is a port-local source repair,
not permission to change compiler #12 semantics or widen maintenance scope.

Inspect generated getMetaConfig and mergeMetaConfig in actual build/dist. Freeze
new source SHA promptly for independent delta review. Native truthy metadata
must prove NEW object/old unmutated and a real policy-controlled request/swap;
missing/falsy/malformed controls separately prove retention. Preserve exact1c6
failed implementation, preliminary green gates and this finding, rather than
convert a syntax/build check into metadata proof. No old browser run is CS02
acceptance. Root owns CUA and final clean no-dist suite/Make gates; all actual
package/graph/manifest/IIFE requirements persist. Retain unaffected36-default
proof only with independent reviewer applicability judgment.

Two earlier intake clarifications are preserved here: initial prompt item3
paths guides/... resolve to actual source docs/guides/...; source388 had11
config keys, while the immutable upstream schema/catalog has36. Correct that
baseline typo without rewriting reading history or repeating reliable intake.
The optional mutable declaration of htmx itself is not needed for canonical
property replacement; prefer ordinary bind for its one initialized object if
pinned compilation/check/run confirms. Only named config requires live rebind.
Keep the failed top-level kernel:= proposal as a narrow recorded candidate
with actual input/emission identity, not a diagnosed compiler claim.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
must use Lykn; shell/CLI only direct invocation/simple filesystem lifecycle.
No Python execution is permitted; no temporary parity exception exists. No
mocks/fake substrate, handwritten JS/Node helpers, second behavior engine,
generated edits or exploit proof. Immutable upstream handler strings remain
contract data only. Preserve others' changes. Explicit-path local commits use
git commit --only and a plain-text --file message with both real contiguous
Codex/Billo trailers; never edit identity. No merge/rebase/cherry-pick/push/
publication/release or unrelated scope. Return actual commands/exits/warnings,
remaining claims and exact evidence to CDC and the separate reviewer.
