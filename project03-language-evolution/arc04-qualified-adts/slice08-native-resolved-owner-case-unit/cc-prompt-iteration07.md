# S08 delivery 07 — borrow the owner map across expression visits

Correct [delivery 06](cc-prompt-iteration06.md) from the clean held
commit `54de31b4bd6442c6fbba70f7d0f21a395893e0d9` in
`.worktrees/contract-predicate-lowering`, branch `codex/adt-native-nested-forms`.
Its published parent is `ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7`.
Luna 6 High has the source/build lease and Sol 6.1 High reviews the new
clean pin independently. Root owns planning and GitHub actions.

The held candidate passed the canonical suite, but every ordinary
operand clones its incoming owner map before the expression walker can
return on an atom. The interleaved
[scaling witness](artifacts/native-nested-scope-scaling-hold.tar.gz)
observed medians around 70 ms at the published parent and 632 ms at the
held candidate for the same successful 6,401-form `lykn check`.
This violates the [nested-region design](artifacts/native-nested-region-design.md).

1. Borrow the incoming owner map for read-only expression visits.
   Keep mutable, isolated state where an executable sequence actually
   changes visible bindings. Preserve the accepted role/occurrence
   semantics, including grouped RHS order, branch isolation, the shared
   raw switch block, loop initializer aliases, and handler/method scopes.
   Where raw scope classification needs to know if a form head is shadowed,
   let it query the existing map directly rather than rebuilding a name
   list per raw expression. Reuse the resolver's current grammar.
2. Replay the same input via actual pinned binaries with warm-up and
   interleaved measurements. Show that the repeated-map-copy regression
   is gone and retain the exact samples and successful exit statuses.
   Treat the fixture as a local scaling witness. Run delivery 06's
   focused, baseline and canonical gates on the corrected pin.
3. Respect the native writer's admission of raw class members. Sol's
   negative `(class-expr () ((fn (:Alias marker) marker) ()))` emits an
   empty class, yet the held walk records the ignored member's head as
   an executable typed function. Add a discriminating owner test for
   that member and preserve admitted class regions and emitted syntax.
4. Prove typed children of nested `kernel:for` and `kernel:for-of`
   see the actual loop scope. Keep the explicit kernel root direction.
   Use an initializer alias absent from the outer scope to distinguish
   numeric header flow. For for-of, prove an active owner in the iterable
   and that the loop binder makes the same spelling ordinary in its body.
5. Keep the change private. Commit only affected source paths and retain
   the held commit and evidence. Return the clean exact lease before
   packaging. Use Lykn for authored evidence tooling, and keep the
   repository's language and commit-trailer requirements.
