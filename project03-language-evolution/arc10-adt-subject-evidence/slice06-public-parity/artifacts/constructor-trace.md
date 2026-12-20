# Finding the missing constructor occurrence

On 2026-12-20 the second built draft found 31 missing siblings and one owner mismatch out of 305 expected rejections. It also rejected eleven valid programs. In an isolated local compiler clone, the [minimal call](trace-calls.lykn) exposed this sequence on a real Public compilation.

1. The binding event held the source list `(Choice:Alpha 17)`.
2. Qualified-call capture registered a valid request, but its occurrence was absent from the map keyed by the initializer.
3. Expansion linked the original initializer, which had no request. The subsequent match correctly found a lexical entry for `value`, with the original binding event.
4. `prepareSourceDiscardBindings` returned a new list object. Testing object identity immediately before and after that call gave false. Sending the original list as the regular qualified-call occurrence in the isolated clone made the lookup succeed. Public then diagnosed the missing `Choice:Beta` sibling.

This isolates one failure mode. It does not prove the other dispatch paths, macro identity, or later invalidation. Constructor spelling or source-span equality would conflate distinct occurrences. Check both direct and general calls against the full [manifest](decisions.json). The temporary tracing edits are outside the delivery branches.
