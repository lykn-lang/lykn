# Trusted ADT initialization purity ledger

| ID | Criterion | Required evidence | Status |
| --- | --- | --- | --- |
| TI-01 | Authenticated provenance starts at an exact compiler-owned declaration and covers its complete initialization payload. | Negative controls across Source, macro output, raw kernel, formatted/reparsed syntax, plain JSON, and clone/transplant through genuine API entry points. Independently trace native and Public reconstruction and actual writer boundaries. | Open |
| TI-02 | Hints affect only the proven initialization and necessary host-support graph. | Validate actual emitted hint placement and real esbuild consumer output and runtime. Exercise unshadowed captures, shadowed data-module support, shared live support and a genuine side-effect import. Prove unused owned output and exclusive support are absent while retained owners and support continue to work. Document actual host assumptions. | Open |
| TI-03 | Runtime effects and nominal contracts remain correct. | Native checked/stripped, Public, actual browser IIFE compile-to-ESM, cold embedded, and maintained JSON writer execution. Evaluate call/argument/guard effects, TDZ, getter and throwing cases, descriptors, fresh tokens, exact case and ABI identity. Preserve behavior of plain public IR even when the optimized route emits a hint. | Open |
| TI-04 | Real release and package routes compose. | Canonical mirror equality, actual build/dist and JS/strict TS direct and installed root/subpath consumers, `make check`, pinned official browser size check under 90 KiB, independent verification and explicit Arc04/Arc06 handoff. | Open |
| TI-05 | The paired Book teaches the supported behavior. | Chapter 33 §4 worked example linked from Chapter 16 §6. Execute exact fences and producer/consumer with retained effects, verify rendered HTML/EPUB, and verify the text identifies the real production route and its limits. | Open |

LC-06 is the proof obligation for trusted initialization and its feature-local
support. LC-07 remains the wider end-to-end composition obligation. The
[release preflight](artifacts/release-preflight.md) provides baseline
observations. Neither those observations nor an isolated hint can close
any row.

2026-12-18 checkpoint. The [host-support proof](artifacts/host-support-proof.md)
reproduced eager host effects for both capture paths. TI-02 remains open
pending the host-boundary decision. The independent current-release
Book checkpoint is recorded there too. TI-05 retains the final
implementation and publication-route verification.

2026-12-18 checkpoint. The
[native application output isolation](artifacts/native-output-isolation.md)
passed on private compiler commit `df467339`. The opted command
finalizes complete conservative application generations and leaves the
ordinary build and staging paths available under their existing policy.
TI-04 retains the later emitter and package composition proof. TI-01,
TI-02, TI-03 and TI-05 remain open.

2026-12-18 checkpoint. The independently verified
[native initializer writer](artifacts/native-initializer-provenance.md)
emits two authenticated hints per eligible owner in the isolated native
runtime build. The placement, forgery and runtime controls passed and
`make check` passed on the identical accepted source tree. TI-01 through
TI-05 remain open. Actual bundle removal and host-support composition
remain ahead of the final Book lesson.

2026-12-18 checkpoint. The independently replayed
[pinned esbuild gate](artifacts/native-bundle-removal-gate.md) failed the
whole-graph criterion. Native private initializer calls can disappear.
Public ABI projections retain unused public owners, and exclusive alias
or inlined data-module captures can still execute. TI-02 and LC-06 remain
open. Live constructor, identity, getter and guard controls passed.
The pinned bundler changed top-level TDZ error class in both build modes,
with no argument evaluation before failure. TI-03 retains that outstanding
compatibility gate. Promotion and the paired optimized-route Book lesson
remain held.

2026-12-18 scope proposal. The [two retention repairs](artifacts/removal-repair-proposal.md)
await operator approval. TI-02 and LC-06 retain the actual whole-graph gate.
The [separate TDZ entry](../../../backlog/discoveries.md#d-2612-estz--esbuild-changes-the-top-level-forward-alias-tdz-error)
records the TI-03 compatibility decision and its surviving proof obligation.

2026-12-18 checkpoint. The independent
[native public case projection gate](artifacts/native-public-case-projections.md)
passed on private `320c27c0` with pinned esbuild 0.27.4. Unused public
projection, case, namespace and owner token initialization disappear
with the existing producer effects intact. Live ABI controls and
`make check` passed. Residual exclusive host reads keep TI-02 and
LC-06 open. The separate TDZ control reproduced its prior outcome.
Promotion and the paired Book work remain held.

2026-12-19 checkpoint. The independent
[native host capture gate](artifacts/native-host-capture-removal.md)
passed on private `c5528704`. Pinned esbuild removed unused public and
private initialization and exclusive host reads in the native fixture
matrix. The dead shadow helper contributes zero executable bytes.
Shared live captures, observable effects, default observers, and
`make check` pass. This provides the native TI-02 and LC-06 evidence.
Broader composition and the separately tracked TDZ decision remain open.
The paired Book and promotion gates remain held.

2026-12-19. The [release composition](artifacts/release-composition.md)
and [independent verification](artifacts/composition-review.md) accept
the bounded native replay at `e9dc14d7` and the default Book at `28589f2`.
TI-01–02 have additional portable-input negatives and complete native
dead/live graphs. Public optimization remains uncommissioned. TI-03
retains the esbuild TDZ boundary. TI-04 has fresh build/dist, installed
and direct consumers, mirror parity, cold embedded, make and pinned size
evidence. TI-05 has the two rendered editions and executed default lesson.
The optimized lesson, final route decisions and promotion remain held.
