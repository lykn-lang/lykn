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
baseline outputs remain in scratch `lykn-s08-bind-consumer.p0Yaz0PN`.
The tracked implementation and independent review are still pending.
