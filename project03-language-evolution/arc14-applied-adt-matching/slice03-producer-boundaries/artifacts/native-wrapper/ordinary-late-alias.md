# Open finding · ordinary native match through a later alias

The [independent edge probe](independent/verify-edges.lykn) showed a
pre-existing difference for a writable outer value. The coordinator
confirmed the consequence with a [numeric consumer](controls/late-alias-return.lykn)
on the baseline and the iteration 06 candidate. A successful earlier
call establishes that the local consumer can read an `Option<number>`.
A standalone callback then changes a different child's value to a
string. The program creates an untyped alias of the wrapper **after**
that call and opens it with a fallback arm.

| Route | Before | After |
| --- | --- | --- |
| Ordinary native check | Accepts | Accepts |
| Ordinary checked execution | Throws on a string return | Throws on a string return |
| Ordinary stripped execution | Prints `changed` | Prints `changed` |
| Selected frozen Crate, stripped | Prints `changed` | Rejects at the child argument |

Ordinary stripped JS matched byte for byte. The checker's frozen
path now rejects this example in check and both emission modes at
15:37. The callback and alias are outside the match. This finding is
distinct from a failed guard restoring its incoming bindings.

From a scratch directory containing the source, use the CLI built
at the chosen revision.

```sh
"$cli" check late-alias-return.lykn
"$cli" compile late-alias-return.lykn > checked.mjs
deno run --no-config checked.mjs
"$cli" compile late-alias-return.lykn --strip-assertions > stripped.mjs
deno run --no-config stripped.mjs
"$cli" compile late-alias-return.lykn --strip-assertions \
  --adt-producer-profile frozen-outer-v2 --adt-producer-owner Crate
```

Next investigate how native `infer_match` checks the body of a match
when alias creation can no longer establish the applied subject.
Keep a valid direct call, a no-mutation alias, the dynamic fallback
and an independently checked frozen producer as controls. Distinguish
the loss of a proof from the later use of a field as a typed argument.
Re-enter this finding before S03 composition acceptance.
