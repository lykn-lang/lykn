# Native consumer preparation re-entry

2026-12-14. The operator continued the open S08 work and asked for fresh
GitHub release synchronization before source commits. GitHub
`release/0.6.x` was at `fede5999b6b40bc4e35637e7edf95ae759445345`. The shared
local checkout was at `7dcd8a74`, 14 local-only plugin commits and 12
remote-only commits from that tip. The plugin session owns its release
integration. S08 uses the fetched GitHub tip in the dedicated checkout.

The published `codex/adt-native-nested-forms` stays at `cc4adeee`.
Rebasing the two accepted S08 patches on the new
`codex/adt-native-owner-consumers` branch gave `b970de08` and
`2fe1a7f996806aa3c779dba681c02d47bbd39784`, tree
`3a2d628755d729f0955d3b026054f4421b31e6d7`. Range-diff showed two equal
patches. The fresh native CLI matched the accepted binary SHA-256
`305988483447aa8c4d6f68158485feeddb73af591cde9c3ea610e60973f78e0e`.
Refresh the release base again before the source commit.

Independent canonical `make check` passed 1,991 Rust tests, 1,662
JS/Lykn tests with 76 steps, 482 documentation tests, and 64 committed
citation documents. The fresh CLI matched the prior accepted executable
across 50 native CLI calls, 91 artifact and receipt comparisons, 12 actual
ordinary runtime executions, and 12 offline declaration checks.
The [replay archive](native-consumer-reentry-replay.tar.gz) preserves logs,
fixtures, executable hashes and the TypeScript red witness. SHA-256
`575817142adcb0590c4eae889d3b61d1eca7d4db373b4bbc11dedf19cbc3ab20`.

At the precommit refresh, the plugin session had published the local
release at `a6db990f0c0aff52c24b901abec7a4b07e46c0db`. Local and GitHub
release agreed. The two S08 patches rebased again with equal range-diff
patches, to `08a326e9` and `d6984c1acb2ab8333bb574e289007e1b93cf0d43`,
tree `f8325d070e5965801860c8974a64279ea9fdecea`. The six-file uncommitted
diff reapplied byte-for-byte, with SHA-256
`06b59d7b507362536dc5b9f87d8029c32b990cd5e42b7f50de5e696cf7b6b5b4`.
The promoted range has no changes under the native analysis, emitter, or
classifier paths. Its CLI and package changes still require a fresh
composed source gate. The plugin session retains the shared release.

An independent scratch copy of the exact `d6984c1a` tree built with
`cargo build --release --locked --offline -p lykn-cli`. The native CLI
SHA-256 is `5907a94c19dc8dbdfd9f6c66513c95ac26a4ff755862b4d8225c12ebc34dc4ce`.
It reproduced byte-identical binding JS and DTS and both TS2304 errors
against the same explicit sidecar. The replay retains both baselines.

The final source precommit fetch found local and GitHub release at
`fc7b5277f0467d64f69f670f91fac3276b95eece` after the separate plugin fixture
repair. The incoming change touches `crates/lykn-cli/tests/plugins_add.rs`.
The same two prior S08 patches rebased with equal range-diff patches to
`74a29251` and `4c3d5e448be2dcf31fe42b47da0c2d0bb6ab913b`, tree
`71c5148886b2b87484d606fedae65fcd36329fbb`. The final consumer diff reapplied
byte-for-byte, including its strengthened test. SHA-256
`3aacaeedf54e7ab7760b2791c0c4ef409cb8e8a30636c10d42221550f67d88fc`.

## Scalar and grouped binding declarations

The baseline CLI successfully checked and compiled the source in
[delivery 08](../cc-prompt-iteration08.md). The emitted declarations were

```typescript
type Packet = { tag: "Packed"; size: number };
export const direct: owner;
export const next: grouped;
```

The direct TypeScript import must explicitly select its declared types.

```typescript
// @deno-types="./aliases.d.ts"
import { direct, next } from "./aliases.js";
console.log(direct.size + next.size);
```

`deno check --no-config --no-remote --no-npm --cached-only consumer.ts`
exited 1 with TS2304 for both alias names. An earlier probe without the
`@deno-types` directive exited 0 and did not establish declaration
behavior. The explicit sidecar probe supplies the red witness. The raw
baseline outputs are in the replay archive.
