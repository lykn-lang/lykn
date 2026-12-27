# Constructor declarations and the next composition trial

[Arc22 checks](../../ledger.md) · [LC-02](../../../arc21-lexical-composition/ledger.md) · [GC-02](../../../../project21-functional-composition/arc02-generalised-composition/ledger.md)

The next trial can use one stable distinction. A type declaration owns
a nonempty list of constructors. A type export refers to an existing
owner. Here is a declaration and its separate export.

```lykn
(type Answer
  :constructors ((Reply :string text) Pending))

(exports (type Answer))
```

The parentheses after `:constructors` group the alternatives. They do
not introduce a value. Keep the type before the field name. Macro
authors can return ordinary lists, including fresh lists built from
existing elements. A literal or quote prefix retains its own origin
when a macro passes the whole form through.

For a generic provider use the supported module build, as shown by
`examples/surface/imported-receipts/README.md` on compiler commit
97cf6271. Standalone checking of a generic Option declaration followed
by a type export was refused, including with the experimental single-owner
profile. Do not treat that route as equivalent to compiling a provider
inside its resolved module graph.

## Next work

Retain [typed controls](typed-examples.md) for a nested generic
success and a local ordinary payload refusal. In the
[discovery register](../../../../backlog/discoveries.md), distinguish
LBDG from the imported-owner IBDG. Bind a singleton before reading
its tag until the chained qualified access issue QTAG is resolved.

1. Project03 Arc21 LC-02 owns the proposed owner-level `:implements`
   clause and proof of its binding. Use the declaration decoder to keep
   the capability separate from constructor fields. Do not infer an
   implementation from a constructor or function name.
2. Project21 GC-02 compares Option, Result and a third family using the
   chosen lexical imports. Hold the error or other non-payload slots
   fixed. Compare passing a value to `>>=` with constructing a reusable
   function via `>=>`. Include absence, conflicts, aliases and shadowing.
3. Preserve ordinary JavaScript operator meaning outside the selected
   scope. Check the generated module consumers and erased runtime cost
   before making any general composition claim.

This handoff implements no capability clause, operator selection or
Option/Result library. Project11 retains propagation and library design.
Local Arc22 acceptance does not update a release checkout or the live Book.
