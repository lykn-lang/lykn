# LC-02 · CDC retrospective

Sol 6.1 High CDC, 2026-12-26. Reviewed approved local owner mapping and lexical
lowering through correction03 at source `9bfb6d09`. This learning record
complements implementation acceptance. Lead owns gates, records, Git and
promotion. Evidence uses packet roots `p21-cc/automatic-native`,
`p21-cc/automatic-public` and `p21-cdc/automatic`.

The useful design input was the exact relation between owner arguments,
callback input and result, including a non-leading payload and invariant
fixed slots. Duncan selected one `>>=` mapping and automatic `>=>` derivation
after inspecting real named implementations. Two fresh Luna 6 High CC lanes
then implemented independent Rust and Public checkers, with disjoint source
ownership and one shared contract. Owner and binder identities establish the
association. Structural proof and typed intrinsic identity support the
bounded local implementation.

Independent review still found several concrete gaps. The initial source and
focused tests missed sequential import scope, immutable aliases inside a
generic helper, implementation-name shadowing and multi-expression stages.
The first CDC matrix had 100/108 expected route outcomes even though all 27
native checks matched. Those failures were retained and turned into permanent
controls. Correction01 also replaced an oversized optional occurrence ID with
the established compact checked-identity pattern after Clippy caught the
global enum growth. Full suites then caught the historical constructor-suffix
diagnostic regression. Correction02 restored it while preserving the tests.

The most significant design lesson concerns effects. An early Public repair
used purity to preserve evidence. The safe distinction is narrower. A checked
operation's effects must still invalidate mutable and abstract facts, while an
independently frozen local scalar-only snapshot can survive. Combining an
effectful saved step with a delayed match exposed a remaining parity gap after
the simpler order and effect controls were green. Correction03 addressed that
case and the analogous selected bind, retaining normal invalidation.

CDC shares responsibility for the iteration cost. The initial common contract
left some alias forms and the representation cost of a new identity field
unresolved before implementation. Later clarifications were explicit and
recorded. The lane split
helped maintain backend independence, but embedded mirrors caused focused
build retries while the Public tree was moving. Coordinated refresh authority,
frozen candidates and copied review artifacts made those races inspectable.

For LC-03, the recommendation is to prepare one complete identity path and its
collision/scope tests before extending evidence transport. Follow the source
binding through checked declaration, selected call and emitted callee. Run existing decoder
negative controls as soon as a shared clause decoder changes. For any new
syntax metadata, check layout/Clippy with the existing private-ID patterns
before adding it throughout the AST. The next slice author can adapt these
local preparation proposals through the existing decision route.

Follow-through in this slice is observable. A typed lexical role replaced a
sentinel scope entry. Stable occurrence IDs replaced source-location keys.
Simple green examples were supplemented with adversarial scope/effect controls.
Every full-gate failure retained its original receipt. Imported
owner evidence, packaging and the explicit LC-04 documentation handoff remain
separate. At the next close, check whether those follow-ups retain this local
proof boundary and direct lexical lowering.
