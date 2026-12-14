# Supplementary root-context focused checks

Attribution: root coordinator context, distinct from Luna CC and independent
reviewer, 2026-12-14. These checks corroborate the frozen witness replay; they
do not establish all compiler positions, public package or browser coverage.

Source cwd: `/private/tmp/lykn-adt-audit.l4HMfp/source`, a clean archive of
`release/0.6.x` commit `904b13a5a8564793f2c248461407a534db5e0a64`.
Rust 1.97.0, Deno 2.9.6. Both passing commands exited 0.

```sh
/Users/oubiwann/.cargo/bin/cargo +1.97.0 test --offline --locked -p lykn-lang --lib analysis::match_check
PATH="/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH" XDG_CACHE_HOME=/private/tmp/lykn-adt-audit.l4HMfp/target/root-slice02-xdg DENO_DIR=/private/tmp/lykn-adt-audit.l4HMfp/target/deno-cache /Users/oubiwann/.cargo/bin/cargo +1.97.0 test --offline --locked -p lykn-cli --test native_semantic_preparation
```

The match-check unit selector passed 14/14, with 1,264 unrelated tests filtered
out. The native semantic-preparation integration target passed 5/5, including
check/compile rejection parity and a real macro-produced exported declaration.
The original passing transcripts are the adjacent `.log` files. CDC inspected
the complete transcripts; execution is attributed to root rather than CDC.

The first integration invocation used Deno PATH but no `XDG_CACHE_HOME` or
`DENO_DIR` overrides (and also a nonexistent extra Deno PATH element). It
exited 101 with 4/5 tests passing. The macro-export test failed at
`native_semantic_preparation.rs:293:5` with `macro-export.lykn: error: I/O error:
Operation not permitted (os error 1)` in macro `check`. Root's tool terminal
session 75817 is the only original failed transcript; it was not captured as a
file. The identical source passed after supplying scratch cache paths. This is
a disclosed environment/cache-access failure, not a compiler exhaustiveness
finding. No source or identity configuration changed.

## Verbatim transcript whitespace

The final staged planning check `git diff --cached --check --
project11-adt-research` exits 2, reporting exactly the terminal blank line at EOF
in `match-check.log:21` and `native-semantic-preparation.log:12`. Both raw logs
are deliberately retained byte-for-byte: respective SHA-256 values
`809bb8c1695c2184f4075c06a2189f5d41371ecf812090eea8bbca1e2f023f62` and
`60ce48f43a199ae01be74e577286a7389fb9f0e51c8db86451a68bf889b6875b`
match the original passing transcripts. The independent reviewer confirmed the
same two findings and no other staged whitespace issue. This is a disclosed
nonzero incidental planning check, not a passing gate or a normalized log.
