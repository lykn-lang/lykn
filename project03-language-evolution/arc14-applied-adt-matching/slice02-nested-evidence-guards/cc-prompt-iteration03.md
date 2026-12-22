# Preserve protected native scalar reads after a failed guard

Issued to the native Luna 6/high contributor after the extended
workspace and staged replays. No Python execution is permitted.
Authored verification logic uses Lykn and the real compiler.

Of 310 observations in each replay, six native checks rejected the
frozen-outer-v2 `Option` cases that should return `7`. Ordinary
counterparts correctly rejected stale numeric evidence. Preserve the
selected frozen owner's known stable scalar application while marking
ordinary and nested-reference projections stale. Reuse current frozen
stability logic for the authenticated match subject. A frozen `Box`
with an ordinary mutable `Option` inside still rejects the later
numeric use.

Verify the named opaque guard, direct guard write, frozen positive,
ordinary rejection, captured scalar, mutable nested referent, and pure
guard. Keep the change in the existing native checker. Public, Book
and the browser cap are outside this correction.
