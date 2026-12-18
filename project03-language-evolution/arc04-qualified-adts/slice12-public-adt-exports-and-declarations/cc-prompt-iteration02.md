# S12 correction 02 — keep nominal factory types hygienic

2026-12-17. Fix the native declaration and lint findings at composed
source `ddaaee54dc1e55d9947b6b799fb530398dc23cca`.
Retain the approved [initial assignment](cc-prompt.md) and the
[emitted-name correction](cc-prompt-iteration01.md). Luna 6 High
authors the native fix. Sol 6.1 High independently replays it.
Use strictly no Python, separate scratch, and no public action.

A real module with
`(type Capture (Made :number __lykn_adt_v1_brand))`
and `(exports (type Capture))` emits a legal runtime constructor.
In its declaration, an inline factory result's computed symbol
property can resolve to the same-spelled numeric field parameter.
Strict Deno reported TS2741 for assigning `Capture.Made(3)` to
`Capture`. The constructor must accept this legitimate field and
return the same nominal case type used by the owner union.

Use hygienic declaration scope for precise case types. Keep one
private module brand key, the actual versioned tokens and ABI, and
the literal runtime field/tag/property keys, including escaped
strings. Test a field that could capture the brand and a field
that could capture the owner token. If per-case type aliases are
used, allocate them against existing emitted declarations too.
Preserve exact constructor payload, readonly brand/tag, mutable
field, singleton, and distinct-owner consumer checks.

Fix the two needless brand borrows reported by the canonical
Clippy gate and run focused Clippy before handoff. Reproduce the
original shadowing input with the real compiler and strict Deno.
Then verify the exact new composed source, including the full
canonical gate, native/JSON/Public/browser consumers, actual staged
package checks, and paired Book fences. The official browser cap
and the promotion hold remain unchanged.
