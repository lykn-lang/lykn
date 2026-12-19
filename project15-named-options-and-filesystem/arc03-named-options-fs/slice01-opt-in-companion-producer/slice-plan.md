---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
slice: slice01-opt-in-companion-producer
status: closed
version: "1.2"
depends-on: [arc01-macro-import-parity]
---

# Optional library companion producer

Independent companion preflight proved a pure Lykn helper shared by two
different macro packages through the existing compiler and native
esbuild. The [design review](../artifacts/companion-build-design-review.md)
establishes that a separate opt-in producer is the appropriate first
increment, preserving normal compiler-workspace tool requirements.

Provide a supported, reusable Lykn-authored build command under lib
with an explicit input workspace and closed package/companion inventory,
caller-specified pinned native tool and Lykn executable provenance,
fresh build and distinct dist input workspaces under target, self-
contained companion bundling, and actual ordinary lykn dist staging.
The normal application/compiler build and default workspace remain
independent. The helper package and fs package are introduced by later
slices. Use small distinct fixture packages to prove this mechanism
first, including distinct callbacks that import one ordinary Lykn helper.
Do not add a general CLI bundler feature or change existing staging
semantics. Document a repeatable producer and source-local consumer
workflow using the actual local staged-package location.

This producer-only increment can proceed from independently accepted
Arc01 on an isolated source task checkout while Arc02 compiler repair
runs on its own checkout. No await-expanded fs code is needed here.
Review accepts the exact producer checkpoint; composition with the
accepted public/native await repair is a separate mandatory integration
gate before S02. Root owns release ancestry, task branch commits and
linear rebase/fast-forward integration. Never share a mutable source or
compiler build checkout between contributors.

Activated from accepted Arc01 source
`ee3ee6e42f984605b121e0e45bed2694ef76b463` /
`a81db06b1356f214bf349f5aae9f204943a27069` after a fresh release
ref check. Dedicated worktree `lang/.worktrees/named-options-fs-producer`,
branch `codex/named-options-fs-producer`, Luna 6 High CC.
Independent Sol 6.1 High CDC review queued; the main task source
and its native candidate are exclusively leased to the CDC.

CC proposed all four rows done at producer candidate
`6dc9b1f1f004ee56877bb9ac706f113aca2b7799` /
`aa08cf2b5a7a98771c755d6da47dfdd890d24ade`.
The [CC report](artifacts/cc-results.md) includes exact canonical
gate, opt-in fixture and failure evidence. Independent review has
exclusive producer build/test lease. Actual repository-root
selected-package composition and pinned producer input manifest
semantics are being reviewed before accepting the delivery.

Two raw gate logs retain their exact blank lines at EOF.
The authored named-path whitespace check excludes those two
unchanged receipts; source candidate whitespace check passed.

Independent review accepts CP-02 bounded generalization and
holds CP-01/03/04 for explicit selected-manifest support, exact
manifest snapshot provenance, metadata/entry validation and
notice retention. See [CDC review](cdc-verification.md).
[Correction01](cc-prompt-correction01.md) is active on the isolated
producer branch after reviewer lease release.

Correction01 CC proposed the corrected producer at exact
`3bd322475ab881060020eeb11b3913c3fe7ec284` /
`d4cbd80f7f0fc469072ce08ccff82b32c8c5d4da`.
Full 20-path candidate inventory verified; eleven correction paths.
See [correction evidence](artifacts/correction01-evidence.md).
Independent Sol review now has exclusive producer build/test lease.
Retain the correction canonical log's original empty final line;
the authored whitespace check excludes that raw capture only.

Independent correction accepted CP-01–04 at `3bd32247`;
published dedicated producer branch. See
[closing report](closing-report.md).

Verify tool/version/digest, safe source and output paths, deterministic
current-input inventory, actual generated companion and staged package,
explicit failure readiness, portable consumer, shared helper change,
and unchanged normal compiler/app dependency requirements. Preserve
all observed failures and the original research packets.
