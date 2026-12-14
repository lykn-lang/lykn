# Release integration of the native typed declaration and case checkpoint

On 2026-12-13 the operator authorized integrating the independently
accepted checkpoint and pushing it to GitHub. A fresh fetch found
GitHub `release/0.6.x` and local release at
`ead939c33ea62130b8904e9223c8b297a69b937b`. The
[verified task tip](typed-native-cdc-verification.md)
`345cdfcd30edd6e26a16e7713780d64ab6df9433`, tree
`f01fa4529faa36518a67c2f7090d8964a6860176`, was exactly two commits ahead
with zero merge commits in that range. The existing independent full
test evidence applies to this exact tree.

Local `release/0.6.x` fast-forwarded to `345cdfcd`.
`make check-cited-paths` passed on committed release HEAD for
64 documents and 601 historical citations. The checkout was clean.
The normal GitHub push fast-forwarded `ead939c3..345cdfcd` and a fresh
remote query confirmed the exact published tip
`345cdfcd30edd6e26a16e7713780d64ab6df9433`.

The release checkout also rebuilt its local CLI successfully and used it
to check a repeated `Packet` declaration. The CLI rejected the second
declaration at its exact name span with empty stdout. The rebuilt binary
SHA-256 was
`9d89a96bd63ba852a55e1a79f0f9095e6173f07964820797523f40cf876d0ab9`.

Use the freshly fetched remote release tip for future integrations.
Rebase and revalidate divergent task work, then verify the remote tip
after each authorized push. The next native lexical owner increment
starts at the published source above.
