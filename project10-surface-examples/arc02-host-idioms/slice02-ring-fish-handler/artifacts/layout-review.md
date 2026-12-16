# Layout review for the final three examples

Review candidate `d80b3d07fe3ffb8e9a79b4e948b4d3d770e7d576` on
`codex/project10-surface-examples` in the managed
`lykn-project10-surface-examples/lang` worktree. The fourteen prior #10
goldens retain their approved bytes. The three files below await Operator
approval for adoption.

| Source under `examples/surface/` | Layout choice | Runtime witness |
| --- | --- | --- |
| `message-ring.lykn` | Keep the step in `forward-hop` separate from port registration. Group the three directed links and the single injection together, then show their shutdown in one `finally`. | Native deliveries trace A → B → C twice and end with zero hops remaining. |
| `fish-messages.lykn` | Group the receiver's children state with its registration. Read the three request-and-await bindings in order, followed by one result and the two closes. | The receiver reports zero children, acknowledges carp-2, then reports one child and the fish's identity. |
| `handler-replacement.lykn` | Pair the `:dispatch` and `:replace` callbacks in one object. Keep the initial dispatch, replacement and second dispatch together. | The same dispatcher returns hello and then HELLO for identical input. |

The dispatcher is the smallest example of the proposed callback layout:

```lykn
(func make-dispatcher
  :args ()
  :returns :object
  :body
  (bind current-handler (cell (fn (:string message) message)))
  (obj
    :dispatch
      (fn (:string message)
        (bind handler (express current-handler))
        (handler message))
    :replace
      (fn (:function next-handler)
        (reset! current-handler next-handler))))
```

The current formatter separates the function head and the short
`:args` and `:returns` pairs in all three. Its previews also omit the
opening provenance, licence and invocation comments. Read-only
`lykn fmt` previews differ for all three and `lykn fmt --check` exits 1.
The source hashes match before and after.

| Source | SHA-256 |
| --- | --- |
| `message-ring.lykn` | `bdb3b02ffd3da03cc07d8b4789c6a6c24fea33a999ce70d243deb70ff4c0565f` |
| `fish-messages.lykn` | `06a6652ab8db15c2c9f93cd2cb560cdd00dfc987e6aaac4a6148feea0e648591` |
| `handler-replacement.lykn` | `74eeff2f1174b390809116dbd56547b92f8fc75c0649f7faf150106a528487e7` |
