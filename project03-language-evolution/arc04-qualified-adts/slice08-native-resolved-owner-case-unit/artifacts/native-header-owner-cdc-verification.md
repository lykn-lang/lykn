# Independent native header and nested owner review

**Scoped ACCEPT** at `63c98b462d20266650eed01e73549b2fb5e2f167`.
The source/build lease was returned immediately after the final checks and
clean pin verification. No process remains running. Packaging below is scratch
only. This is the independent CDC context; the implementing context is Luna.

## Pin, contract and scope

Tree `4ded26c092f5fd48d3c90dc1c0fe79c13bab73f2`; sole parent
`519b626bd2dcde60e9b00d74599292bf3dd31085`; that commit's sole parent is
the accepted released base `72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`.
This is a linear two-commit chain, not a two-parent merge. Both commits have
the two required contiguous coauthor trailers. Final and initial pins match;
source status is clean. The earlier fc6621ac message-only repair had identical
tree contents to 519b626b. Whitespace checks passed.

Reviewed issued iteration04 at planning 4c369381, iteration05 and retained HOLD
at planning 674f9b76, their design, and the complete six-path source delta:

- analysis/lexical_owners.rs: private header capture, scoped nested preparation,
  raw declaration barriers and direct unit proof tests.
- analysis/mod.rs: internal typed-unit header query for the production consumer.
- classifier/mod.rs and emitter/forms.rs: one shared nested statement classifier,
  extracted with the prior emitter head gate preserved.
- emitter/dts.rs: one private captured-name callback used through simple,
  default/rest/destructured leaves and return rendering; standalone public
  helper signatures/fallbacks remain intact.
- resolver.rs: existing grouped binding slot projection becomes crate-visible;
  native binding semantics remain owned by the existing projection.

The production consumer is normal named/inline-exported func DTS. OwnerRef
resolution remains checked by the unit's existing local_types domain. Captured
maps contain only successful exact-name owner facts; transient scope maps do
not become a second persistent registry. Legacy flat runtime emission remains.

The accepted nested preparation is bounded: function/genfunc/fn/genfn/lambda
headers; genuine ordered function bodies, direct scalar/grouped module and
body bind initializers (including direct inline-export binds), parameter
defaults and supported func contracts, genuine do sequences and match
subject/guard/clause bodies. Each function clause, do and match clause owns its
scope; parameter leaves are ordinary only after header capture, and recursive
named-function bindings are ordinary before capture. Builtins take precedence.

Raw kernel functions/lambdas, async wrappers, arbitrary calls/conditionals,
loop/try/class/method reconstruction and nested type admission are not newly
covered. Generator post is deliberately unconsumed. No qualified case/pattern
or runtime guard activation is accepted. NO-03/04/05 remain open past this
bounded header/occurrence-fact checkpoint.

## Interim and HOLD closure

The original interim module-bind omission is closed by ModuleBindInitializer
paths and the actual module grouped-RHS test. The generator post mismatch is
closed by passing no post to the common genfunc clause walk and a direct test
showing a reclassifiable typed function in that payload has no stored fact.

The HOLD at 519b626b is closed narrowly: both raw projection callers now share
has_ordinary_binding, while the declaration-site helper first honors real
as_form_head tags. Owner entries alone cannot suppress a raw declaration. The
14-test lexical focus includes positive nested/top-level raw barriers and the
negative bound-head call control. The test asserts the resolved bound head has
no dispatch form head and proves the following header retains its owner.

The strict top-level source borrowed from root is replayed independently here
with both actual binaries. All 30 calls for strict, nested raw and bound-control
sources across five before/after routes exit 0. Eighteen JS/kernel/DTS artifacts
compare exactly to the released base. Corrected strict DTS preserves
`later(value: Alias): Alias`; the separately labeled borrowed held519 receipt
has `later(value: Packet): Packet`. Held and corrected strict JS are byte-equal.
Our independent bound-control source emits the actual `bind(Alias, 1)` call,
not a declaration. No conceptual owner-alias source is executed.

## Native occurrence and isolation proofs

The actual committed tests inspect real owned forms and reclassify recovered
raw syntax through the same classifier used by emission. They demonstrate
body aliases, do isolation and restoration, import shadow, match-bound ordinary
names versus the other clause, grouped RHS order, headers before argument
bindings, and recursive own-name shadow.

The same-span proof clones the first raw child into a later body slot after an
ordinary shadow, asserts equal spans, then queries distinct configured body
paths: the earlier occurrence captures the owner and the later clone does not.
Both actual owned raw forms reclassify. A real failed duplicate preparation is
followed by a fresh valid captured header. Existing local_types unit-domain,
move/clone, foreign-rejection and failed/fresh tests also pass in the canonical
population; this is retained existing domain proof, not a new public header API
or a claim that private nested facts already drive runtime guards.

## Fresh exact-tree gates

An explicit standard-workspace `cargo clean -p lykn-cli --release` removed
20 files / 12.4 MiB. Canonical make compiled the actual release CLI in 5.79 s.
No CARGO_TARGET_DIR override, source timestamp manipulation, gate change or
tracked edits were used. Fresh bin/lykn SHA256:
`f599c99603e2f00da389151ec948be7ce06fdb57868f205bb5306dda5990e2e2`.

Owned copied Deno cache and fresh owned corrected/{tmp,xdg,npm} paths were used.
The exact canonical invocation had narrowly authorized network for known real
JSR plugin tests. Canonical make check exits 0: build, Clippy, formatting and
source lint pass; **1,979 Rust tests** across 52 result summaries pass with zero
failed/ignored; **1,660 JS/Lykn tests plus 73 steps** pass; **482 docs** pass,
with 15 skipped blocks explicitly retained. Committed citations pass
**64 documents / 601 historical citations**. Raw log hash:
`1db37c3c3d5c76a6d3c9cf71a3bc183ccb18f6903ca6b9f8105cd12b906664aa`.

Separate fresh focused commands pass: **14 lexical-owner**, **32 DTS**,
**40 resolver**, and **12 CLI** tests (native_semantic_preparation 5,
compile_validation_parity 3, discard_declarations 4). These are actual selected
counts, not zero-selection successes. Full logs and statuses are retained.

## Independent actual CLI and TypeScript replay

The immutable before copy was verified against root's released72c7 binary:
SHA256 fac5a48d27bdfd7bcf12efb2fe030b19da49dccdfc4efba5df8fa17abdc31384.
The frozen before archive and its hash remain unchanged.

All **45 exact prepared native routes** exit 0 on the corrected CLI. Fresh
comparisons establish **36 exact JS/kernel artifacts**, **45 warning-line
multisets**, **7 expected DTS outputs** and **7 checked/stripped DTS equalities**.
Warning text and multiplicity are preserved while allowing established map
iteration ordering; raw original stderr is kept. Declaration expectations
preserve the actual routeAlias parameter name, overload order, generated
destructure argument labels, rest/default shapes and missing-return warning.
Builtin string, own-name, late alias, import/ordinary shadow and exact raw
spelling fallbacks remain discriminating controls.

Offline `deno check --no-config --no-remote --no-npm --cached-only` passes the
three own corrected declaration files, including the exact linked specimen.
Their before state is separately preserved: the independent positive header
fails with 18 missing-type errors, the linked header fails with 6, and builtin
declarations already pass. Ordinary own and linked nested ESM controls both
print 42 under checked and stripped output: four real executions, all exit 0.

Preserved field replay adds 50 native compiles: 48 positive exit 0, the distinct
fielded-macro and lowercase-qualified-pattern boundaries exit 1. **70 field
JS/kernel/DTS artifacts** match the prior accepted72c7 outputs byte-for-byte;
both boundary stderr files compare exactly. The borrowed comparison helper's
directory name prior-792 reflects its origin: its loaded receipts here are
the independently accepted72c7 composition outputs, whose equality to792 was
already demonstrated. Those earlier receipts keep their original provenance.

## Attempts, preservation and handback

The original HOLD archive and source are preserved. The earlier targeted clean
accidentally attempted in scratch exited 101 with no Cargo.toml; its actual log
and status and correct worktree retry remain in the HOLD receipts. No canonical
gate was falsely claimed at 519. The corrected gate has no failed attempt.

A new authored comparison oracle initially used a broad `(routeAlias` token,
which also renamed the expected parameter binder and falsely failed. Exact
oracle source/generated JS/stdout/stderr/status are preserved as
corrected/compare-attempt01.*. Narrowing to the actual tuple type token yields
88 passing comparison rows. This was an evidence-helper correction; product
source or expectations were not loosened, and the actual parameter binder is
explicitly preserved by the final exact comparison.

No source, planning, Git or release mutation was performed by this reviewer.
Ignored build outputs and owned scratch are the only writes. The source/build
lease was returned immediately after all gates, replay and clean pin checks,
before this report/archive packaging. The compact bundle excludes caches and
native binaries. Full source release/integration authority remains with root.
