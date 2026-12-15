# D19 correction 01, finish the lexical initializer

Continue the same single mechanism as selected Luna 6 High CC. The marked
candidate proves the leaf binding and call-time body-var seed for its inputs.
Preserve that source and its passed outputs before changing it.

Finish the method already specified in D19. Inline each initializer as an
untyped lexical arrow at the computed key, so the inner binding arrow inherits
the original generator's `this` and `arguments`, rather than a named helper's.
Keep the native inner parameter/default bindings and actual body `var leaf`.
Its body creates the private read/write closures. Keep those distinct from
escaped Source defaults. Remove the unused outer `leaf = frame.seed` and
the frame seed field. Name the third raw slot as a supplied reader, not leaf.

Keep setup in the comma key followed by literal `length`, and keep guards
only at first body entry. Do not add controls or another mechanism. Reuse the
same observations and actual typed guard helpers, with their label limit.
Use actual a114 `lykn(source)` for the public replay. The established Lykn
driver is available under root's `s10-root-review/target/compile-public-source`.

Freeze the corrected source and replay both actual a114 writers. Return exact
paths, hashes, exits and the concise limited verdict. Do not make Source,
Book, policy or publication changes. All new research logic remains Lykn.
No Python execution, handwritten JS/Node, Rust harness, mocks or dependencies.
