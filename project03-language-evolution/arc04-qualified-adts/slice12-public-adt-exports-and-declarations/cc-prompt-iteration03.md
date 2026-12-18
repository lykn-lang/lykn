# S12 correction 03 — resolve public declaration type spellings

2026-12-17. Extend [correction 02](cc-prompt-iteration02.md) within
the approved exact-owner declaration work. Luna 6 High implements.
Sol 6.1 High reviews. Strictly no Python, no product action beyond
the private compiler branch, and promotion remains held.

A real producer declares `item-type` and a public `Envelope` case
with a field annotated `:item-type`. Native emits the public type as
`itemType`, but the resolved field reference in the declaration uses
`item-type`. Strict Deno fails to parse the actual declaration.

Project the emitted type name of the exact selected public owner at
the existing captured owner boundaries for fields, callables and
typed values. Preserve established legacy declaration naming outside
that explicit selection. Avoid guessing ownership from name text.
Cover a real kebab-named public type through a nested field and an
exported typed callable, and keep the existing shared brand,
constructor scope, field-key and ordinary export controls.
