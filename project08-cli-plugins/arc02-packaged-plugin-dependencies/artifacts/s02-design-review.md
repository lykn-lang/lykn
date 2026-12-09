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
