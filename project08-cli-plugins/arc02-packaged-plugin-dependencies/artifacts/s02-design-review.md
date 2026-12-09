# S02 design readiness and bounded independent review

2026-12-09. Planning only; S01 correction02 is executing. This does not assign
S02 or establish registry/Linux/arc acceptance. Shared behavior remains in
[package-contract.md](package-contract.md); complete S02 source recipe/open set
is written against accepted S01 before handoff.

## Independent reviewer and dispositions

Reused approved `/root/cdc_arc01/fresh_arc01_review`, requested
gpt-6.1-sol/high, for the named risk of package materialization/integrity and
offline helper trust. No product writes, gates, acquisition controls or remote
mutations. The reviewer read full current arc plan/shared contract and its
refinements through1ce6d646; stable dacb compiler, macro-free expander fast
path, runtime flags and launch; native Deno help and official JSR/Deno docs.
Active CC-owned S01 product WIP was not inspected as accepted input.

- **Generation/lock commit point:** replace ambiguous ordering with immutable
  verified generation publication before the sole lock-rename commit point;
  retain previous generations. CDC resolved in1ce6d646; reviewer reread.
- **Computed imports:** preflight covers the discoverable static graph, not
  arbitrary expression-valued dynamic imports. The latter fail as actual child
  status if missing at runtime; cached-only/frozen still prevent acquisition.
  Stable codegen emit.rs:1750–1755 and Deno docs support the distinction.
  CDC resolved in1ce6d646; reviewer reread.
- **DENO_DIR:** host-owned package cache is a documented package-specific
  environment exception; local adapters retain inherited behavior. Stable
  plugins.rs:709–714 otherwise sets only LYKN/context. Reviewer found no conflict.
- **package.json:** reviewer requested explicit automatic-resolution isolation
  and a native poison control. DENO_NO_PACKAGE_JSON is separately documented
  in pinned native help; recommendation was not an executed bypass proof.
  CDC's actual controls below support the now explicit package-only env1
  recipe, while showing --no-config already blocked the tested alias.

Reviewer found no further source-grounded blocker in exact pins/descriptor/
normalized public exports, native SHA256/raw manifest binding, local assets
with explicit consumer grants, nested Deno lock ownership, frozen=false
isolation or trusted in-memory fetch. JSR publication normalizes dependency
aliases to qualified specifiers, so the actual published graph does not need
publisher import-map activation. The concrete helper/stdin/error recipe must
still be completed in the S02 assignment; this review is not a source verdict.

Primary references used by reviewer:
[JSR publication](https://jsr.io/docs/publishing-packages),
[JSR registry API](https://jsr.io/docs/api),
[Deno modules](https://docs.deno.com/runtime/fundamentals/modules/).

## CDC native package.json control

Pinned Deno2.9.6, owned ignored source target/lykn/arc02-planning/
package-json-poison-control. A Lykn program imports a deliberately unresolved
bare alias; it was compiled using actual source target/debug/lykn, not hand JS.
Owned package.json declares that alias as an unavailable npm dependency.
All executions are cached-only, no network acquisition.

| Configuration | Actual exit / diagnostic |
| --- | --- |
| Neither isolation | 1: found alias in package.json; node_modules not up to date |
| --no-config only | 1: alias not a dependency |
| DENO_NO_PACKAGE_JSON=1 only | 1: alias not a dependency |
| Both | 1: alias not a dependency |

The unisolated control establishes resolution authority; the alternatives
remove it. This is not an observed --no-config bypass on this toolchain.
Initial import.meta-only/CommonJS-type and unused-dependency graph controls
both succeeded in both modes and were nondiscriminating; do not cite them as
proof of suppression or a defect. S02 tests still exercise the actual provider
and ancestor poison at the invocation boundary, rather than only this probe.

## CDC native fetch/stdin API control

Owned ignored fetch-probe.lykn, compiled natively with no imports/macros.
The final source shape is a tested readiness recipe, not committed product:

```lykn
(async (func stream-response
  :args (:any response)
  :returns :void
  :body
  (if (not response:ok)
    (throw (new Error (template "registry HTTP " response:status))))
  (if (not response:body)
    (throw (new Error "registry response has no body")))
  (await (response:body:pipeTo Deno:stdout:writable))))

(await
  (stream-response
    (await
      (fetch
        (new URL
          (template "https://jsr.io/"
            (-> Deno:args
              (:map (fn (:string segment) (encodeURIComponent segment)))
              (:join "/"))))
        (obj :redirect "error")))))
```

Final native compile0, no warnings. Deno run0 uses --quiet --no-config --no-lock
--no-prompt --allow-net=jsr.io, stdin script `-`, arguments `@std assert
1.0.19_meta.json`, scoped DENO_NO_PACKAGE_JSON=1. Raw output is18,049bytes,
SHA256 `eaada96ee120cb980bc47e040f82814d786fe8162ecc53c91d8df60b8755991e`,
matching the independently checked pinned manifest integrity. Native cmp0
matches the earlier successful helper shape's output. A denied-net control
fails1 with Requires net access to jsr.io:443. No FS/env/run grants were added.

Earlier equivalent binding-heavy source shapes compiled0 but emitted unused
response/body/url/registry-url binding warnings; those observations remain,
and no compiler fix/suppression was introduced. The final shape compiled
quietly and was actually fetched after the refactor. Generated JS/raw metadata
stay in ignored target; no handwritten JS program or publication.

Guide application: upfront full09, philosophy and source skill route; current
Deno12 runtime ID01/02/09/12, NoNode14 encoders/WebStreams and named typed
async-function idioms support this source. URL encoding uses the native
standard API per path segment; redirect:error keeps fetch within the explicit
registry boundary. The product must still embed source in its binary, compile
from trusted memory and pipe bytes directly, with Rust owning HTTP result
framing, size/hash/file checks, process cleanup and transaction. This API probe
does not prove that eventual implementation or offline invocation.

## Native empty/multiple graph controls and lock-shape refinement

One transactional tool-lock file contains a Deno-owned graph per dependency
alias, avoiding accidental cross-alias graph pruning/refresh. The same alias's
prepared-key union is passed to native entrypoint installation together. This
is concrete lock representation inside the endorsed one-consumer-owner design,
not a second root version/publisher lock or new resolver. Shared contract owns
the exact fields and null behavior; implementation proof is still pending.

Actual Deno2.9.6 cached-only controls under the same owned DENO_DIR:

- Pure local module install0 with frozen explicit nonexistent lock; run0 with
  the same frozen path; native absence check0 confirms Deno emitted no file.
- Dependency-bearing @std/path1.1.4 with a fresh missing frozen lock fails1
  as out of date and lists the required graph; native absence check0 confirms
  no lock write. Thus null does not authorize acquiring/unlocking a new graph.
- Multiple entrypoints @std/path1.1.4/basename and /dirname together install0,
  producing a v5 lock with path1.1.4/internal1.0.14 integrities and no local
  absolute paths. This exercises one alias's multi-key native API.
- The initial multi-entrypoint attempt used @std/internal1.0.14 default `.`;
  it failed1 because mod.ts was not cached. The subsequent cat failed1 because
  no output lock existed. A cached dependency identity does not prove every
  entrypoint file is present; the corrected public path entries were actually
  available. No cache warming or network retry was used for these controls.

These are API readiness receipts, not package preparation/public registry or
full-gate results. The per-alias representation and absence handling require
fresh review with the eventual S02 recipe before handoff.

## Fresh followup at da485a7b and production guide route

The same approved fresh reviewer read the full updated preparation section and
this artifact at da485a7bdf1019e80b8d5e2c595202e9925f5b14, retaining stable
source reads. No edits/tests/acquisition/remote action. It found per-alias
object/null graph state, same-pin key union, fresh runtime inputs and stdin
helper trust coherent. It independently checked WebStreams/stdout API docs.
This is design readiness, not implementation/registry/platform acceptance.

One production requirement remained: source guide07 ID24 is MUST, every
production fetch accepts a signal. The demonstrated readiness probe above had
redirect:error but no cancellation signal or top-level rejection catch. Do not
copy it unchanged as the production helper. S02 must supply a host-selected
finite AbortSignal:timeout, plus Rust deadlines, bounded stdout and child
cleanup. Source guide03 ID13 additionally requires a terminal rejection handler:
the production entrypoint catches/logs the error and exits1; Rust propagates a
named preparation failure with command/pin/file context, never swallows it.

Actual read chronology: guide09 was fully loaded before Arc02 Lykn edits, as
recorded. CDC did not load the new fetch-specific full07/03 sections before
the ignored API probe; it now loaded source skill task routes and complete
07 ID01–03/10–12/23–29, and03 ID01–03/13–14/24/27–28 before production
assignment or further dependent source authoring. Other displayed adjacent
passages are not a full07/03-corpus claim. Inline skill's cancellation SHOULD
does not discharge full07's MUST. Preserve this timing as an author-readiness
lesson, without retroactively calling the probe production compliant. No S02
product has been assigned or edited yet; the original successful/denied probe
receipts remain limited transport/API evidence, no replay required.

## Final local-entry and native-process readiness

At accepted source bcffe4ce, an ignored Lykn entry importing the qualified
@std/path1.1.4/basename export compiled0. Native Deno2.9.6 install --entrypoint
with the owned cache/lock, no-config, cached-only and explicit frozen=false
completed0. Moving that generated JS to a different owned path, then running
with the same frozen cached lock, completed0 and printed Ada. The actual v5
lock contains path1.1.4/internal1.0.14 identities/integrities, no local absolute
entry paths. This resolves staging-to-immutable-generation relocation for the
worked recipe; it is not plugin or public-registry acceptance.

CDC additionally loaded complete selected Rust CA01–03/07/12, CLI43/45/46/
37/38, source07 ID31 and sha2 0.10.9 native API docs before S02 production
assignment. The application table in the slice plan records joined I/O, native
paths, owned temporary state, bounded tool cleanup and retained foreground
limits. No new global signal handler, arbitrary descendant supervision or
external-termination recovery is promised. No unresolved author-readiness API
choice remains; the issued packet retains the prior probe timing qualification.

The same approved fresh gpt-6.1-sol/high reviewer then read all three S02
open-set files at c9b6192fb038e5645759cffff28f42d6945df2f5 and exact shared
contract/design-review deltas from retained da485a7b. Verdict: ready for
implementation; no concrete contradiction or numbered author correction.
It specifically reconciled mode separation, per-alias/null locks, preserved
transitive choices, generation-before-lock commit, bounded joined subprocess
workers and held registry evidence. No edits/tests/network/acquisition or
active-WIP inspection. Native controls remain CDC executions, not fresh-review
executions; all nine rows remain open for actual implementation acceptance.

## Contributor intake correction before implementation

CDC read the saved S02 intake before source edits. It incorrectly labelled
guide09 as858lines, the length of the source SKILL; native wc shows09 is1117.
CC confirmed its first read had stopped858, then loaded859–1117 and corrected
the record before any source/Lykn edit. Other routed guides had already been
read, so literal full09-always-first timing was not met; full09 was complete
before dependent authoring. Philosophy's initially truncated tail was also
recovered to all465lines before edits. Exact Rust routes were corrected to
CLI37/38/43/45/46 and CA01–03/07/12. This is an intake/provenance correction,
not a product correction pass, and does not retroactively validate earlier
complete-read shorthand. Subsequent source edits begin only after recovery.

## Pre-candidate implementation checks

These are open verification inputs, not an accepted candidate or numbered
post-candidate correction. All nine S02 ledger rows remain open.

- CDC inspected accepted bcffe4ce dist.rs: clean_export_key strips ./ then
  clean_relative_path strips it again, admitting ././cli. The issued S02 plan
  already requires exact-one-prefix keys. CC added package-boundary negatives
  and is repairing the shared predicate owner with S01 positive controls. Doer
  focused count reached9/9 before the final shared-owner revision; independent
  reproduction is pending.
- CC source inspection found an unchanged-lock early return that discarded a
  verified staged generation. This matters for frozen online acquisition of
  missing locked bytes: cache publication must not depend on lock-byte changes.
  CC separated has_staged_generation from lock_changed and is adding the exact
  unchanged-lock/missing-generation regression. No failed execution transcript
  is claimed for this source-inspection finding.

The helper's earlier compile0/empty fetch and process-oracle failures remain
doer execution evidence, not a replacement for independent actual transport,
transaction, process or eventual public-registry reproduction.
