# D06 independent semantic review — PASS

Reviewer: Sol 6.1 High, independent context `/root/d06_cdc`; diagnosis only.
No product changes, Python, mocks, identity edits, commits, integration or remote writes.

## Pinned first semantic pass

Native preview copied from root to `native-preview`, SHA-256
`6ba2c9a7c7c5487846149cb08ab0990dcd8bb942c5d64bf5b0fbcce6614530b7`.
Public first semantic pass uses root's `public-preview.json`, importing actual
scratch `d06-public/packages/lang` and browser modules. Those Public files were
still being completed, so this is preview evidence, pending final reconciliation.

The accepted D05 binary compiles the reviewer-authored Lykn orchestration.
`replay.lykn` invokes the actual native CLI, then real Deno, comparing exact
checked and stripped oracle files for all ten supplied witness sources.
All 20 runs pass. `replay-public.lykn` invokes the actual Public/browser
compile route (existing retained Lykn driver), then real Deno. All 20 exact
checked runs pass. Runtime stderr files and compiler warnings are retained.

The native macro process initially failed with I/O error os1 under default
cache locations. Repeating with the real Deno on PATH, existing real DENO_DIR,
and unique scratch XDG_CACHE_HOME passed without escalation. This was an
environmental first attempt, not product evidence.

## Discriminating review checks

- Supplied shared macro annotation token resolves independently in two let
  scopes. Both native modes and actual Public/browser accept own values and
  reject cross-owner values.
- Supplied explicit kernel bind remains structural with active owner. Extra
  `kernel-callable.lykn` also preserves D05 `kernel-callable plain` / `source
  genuine` output when a callable annotation is inside kernel:if.
- Supplied order checks preserve one initializer, one typed immediate-field
  read, no `:any` field read, original throwing getter identity, brand-before-tag
  order, and suppression of tag getters on wrong owner.
- Selected typed formal parent remains the original selection after sibling
  default mutates its provider. Completion-aware return checks occur after
  finally. Native checked/stripped exact oracles and Public/browser checked
  oracles pass.
- Callable witnesses cover distinct-arity dispatch, rest, named generator
  yields, anonymous generator arguments/yields, local/grouped binds and
  lower-case aliases with shadowing. Shallow nested named checks accept a
  mutated grandchild payload and reject a direct foreign child.
- Extra `multi-completion.lykn` and `multi-selected-parent.lykn` pass native
  and actual Public: foreign return through try/finally and selected nominal
  parent under array/object destructuring both reject with TypeError.

## Source review findings

Read native annotation identity transport through SExpr/TypeAnnotation,
post-expansion marking, lexical owner capture, deterministic declaration-order
token allocation, boundary consumers and guard emitter. Native raw/kernel
header capture now checks the existing role gate; extra callable escape passes.

Read Public guard builder, deferred per-scope owner request and final settlement,
checked-guard call sites, raw gate plumbing and constructor guard reuse.
Found two missing `annotationGuardsEnabled` context fields: selected multi-clause
iterator preparation and completion-aware multi-clause return. Public author
confirmed and repaired both before independent runtime reproduction. Both
extra real-route checks above pass after repair. Pending retention in tests.

A repeated same-process Public output comparison changes global gensym numeric
suffixes on accepted D05 and D06 alike. This is a pre-existing behavior, not a
D06 finding; both original output pairs are retained. Do not relabel it as a new
regression or a successful deterministic-output check.

## Final source reconciliation and replay

Signed by independent reviewer Sol 6.1 High, 2026-12-17. No blocking finding
remains for this bounded D06 semantic checkpoint. This is independent
semantic acceptance; root owns the separately recorded composed canonical
gate, full Book render/protocol gate, commits and promotion decisions.

Native final binary SHA-256:
`28ec34c2acd2a5bd9ed18b30fd6a3f1f70a06c11e6fceb2136656572ff4835db`,
retained as `native-final`. Independently reran all 13 sources in four modes:
native checked, native stripped, actual checked native kernel JSON through
the maintained JavaScript writer, and actual stripped kernel JSON through
that writer. **52 exact runtime oracle passes**, including the later typed
discard/deferred-exit, multi-clause completion/iterator and kernel-callable
controls. No runtime stderr. Two independent native compiler processes also
produce byte-identical named-boundaries JavaScript in checked and stripped
modes.

The final four canonical Public source modules compare byte-for-byte with
the scratch modules actually replayed. Canonical and embedded mirrors compare
byte-for-byte for all four. Final test file also compares byte-for-byte with
the scratch test inspected and executed. The actual maintained compiler.js
writer compares byte-for-byte to the configured built writer used in replay.
Final Public/browser replay passes all 13×2 checked runtime oracles (**26
passes**). Independently ran and read the new real Public/browser runtime
regression suite: **8 tests passed, zero failed**. It retains both reviewer
multi-clause discriminators and root's deferred typed-discard regression.

The root-discovered Public typed-discard/deferred-exit issue is repaired by
carrying `const adtAnnotationValue = paramNode` as a real AST child before the
placeholder. The fallback and settled nominal guard both use that capture,
so deferred cloning and parameter remapping transport the actual operand.
Read that exact repair and reran the entire focused matrix after it.

Canonical project.json initially selected the old built Public compiler in
one final replay attempt; its macro check correctly exposed the stale route.
That attempt is not counted as candidate verification. Final Public replay
uses the explicit actual-source import map and independently confirmed
canonical/scratch byte equality. No build path was fabricated or modified.

Read the complete final native implementation and compatibility updates,
Public implementation and runtime tests, and paired Book page diff. New
annotation facts are gated in raw/lax/explicit-kernel regions while existing
DTS header/field/bind owner facts remain captured. Builtins retain precedence;
annotation alone does not activate the private bridge. Token allocation uses
declaration order and initialization stays at the declaration. Native selected
value stages and stripped checks remain distinct. Public settlement operates
after real per-expansion owner resolution and before private atom finalization.

The paired Book fence passes all four native/writer modes and both real
Public/browser modes with its checked/stripped oracles. Prose accurately
teaches activated local qualified cases, namespace alias identity, immediate
field validation, shallow nested membership and retained stripped dispatch.
Root's broader Book render/protocol and full canonical gate remain separate
evidence; this receipt does not claim to have independently run those gates.

Reviewed source parent is compiler `275dfcb6979be94dbfb1befc3ea2ad9bdf5d37b1`.
Full reviewed source delta is retained as `reviewed-source.diff`, SHA-256
`e30cbd5e54b1b3b27d7b6c7a7ab6462a0f995e195f1da38fbc504d09eef92e49`.
New regression test SHA-256:
`f98268109f3fbe9648c9f1c539fe4a09961754bfa49dd888af211b6220ecb64a`.
Reviewed Book parent is `d58e744c500fedba39474b697c4ee0dffa8eda21`;
`reviewed-book.diff` SHA-256 is
`45a271a65da2ef88d2c6881b608cb509bffb6a9178d6d74d6b240fa7b2c2cab5`.
Commit pins may be appended after root commits these exact reviewed deltas.

Whole-slice migration, exported-owner ABI/S12, full S11 ledger closure and
promotion are outside this checkpoint. This receipt does not close them.

## Independent follow-up — inspection compatibility and mechanical changes

2026-12-17, Sol 6.1 High. **PASS; semantic verdict retained.** Reviewed the
actual delta from `reviewed-source.diff` to `followup-source.diff`, including
root's mirrored inspection patch SHA-256
`0641e28c1bc9fffd2055b4dca4bfe10f6d2955997643bb07236b5853e6f3b64a`.

`inspectRequests()` now excludes internal `annotation-check` requests from
its frozen returned inspection projection. Actual owner request storage,
resolution, sealing and nominal-guard settlement are unchanged. Inspected
the request creation invariant: every queued handle has private requestFacts
metadata, with no deletion path. The filter preserves prior inspection
records, ordering and shapes, while restoring existing callable/slot counts.
Read the retained inspection consumers and their assertions.

The other actual changes are mechanical: native guard diagnostic parameters
are grouped into `NamedTypeCheckMetadata` with the same source/type/function/
label/span values at every call; `SExpr::keyword` creates an ordinary keyword
with annotation occurrence None, and two formatter test fixtures use that
constructor. No changed guard order, member read, helper intrinsic, token,
stripping rule or dispatch was found. Earlier native runtime evidence remains
tied to binary 28ec34c2; it is retained on this explicit unchanged-behavior
assessment, not relabeled as a fresh native run. Root reruns the full native
canonical gate on the composed source.

Confirmed current canonical surface-type-context and surface-helpers bytes
equal the actually tested scratch sources; canonical context equals its
embedded mirror, and retained inspection test bytes also match. Independently
ran the actual retained type-context suite plus named guard Public/browser
suite: **38 passed, zero failed** (30 retained inspection tests and 8 guard
tests). This checks the restored API counts and real guard runtime behavior,
including shared macro scopes, explicit kernel exclusion, selected values,
deferred typed discard and multi-clause completion. `git diff --check` passes.

Follow-up full source delta SHA-256:
`6c6d2bac5ab35be573826a4dd2d09c862ff35d3a25733b00909e7801c249de60`.
Root's full composed gate and final commit pins remain separate obligations.

## Composed verification and commit pins

The coordinator verified compiler `ce45825269290288f3f117d3f568bdff4b4f7753`
(tree `aa29d8d9d66927302965038762ae38857ca1c4e5`) and Book
`ff5d438984111d050e67e5e2c6b513618538a6d6`
(tree `65a9a9bba05ea4a8ee4575c2071e477d07eec8b3`).
The final native adjustment restores the existing assertion call-site spans.
The exact composed gate, Book and optimized native/writer replays passed.
In the macro-scope replay, the checked modes reject both cross-owner calls.
The stripped modes accept them and return the fixture values, as specified
by `named-macro-scope.stripped.txt`.
