# Teaching verification

The paired Book branch `codex/p03-a14-s03-producer-boundaries-book`
advanced from `c4db3d1` to `9c769baf9405f0ae01360d013f4afa51acae874e`.
The compiler was `5b895dcd23c02cd6c585ded44525483c4b51ed63` in
`lang/.worktrees/0.6.x` on `release/0.6.x`. Its `bin/lykn` SHA-256
was `9d53769778359a035f2554e0e8c9899ed32a06430e4ef86fd5e3b523a22af1e4`.
The actual digest is recorded below in the replay instructions.

## Review

Section 10.7 already distinguishes local family evidence from open
subjects, and describes the effect of writes and aliases. Section 10.8
now shows a match supplying the two normal arms of an explicitly
applied result. The conflicting error payload is rejected. Chapter 14
shows the captured numeric value surviving a later host mutation and
explains that the guard permits infinity. The explicit type and
reflexive equality checks remain in stripped output. Guides 00 and 05
describe the corresponding surface forms, local type applications,
producer profiles and assertion behavior. No guide or compiler edits
were needed.

## Verification

The [original tool and fence logs](raw-logs.tar.gz) preserve the
terminal whitespace. The readable copies below have been run through
`git stripspace` for the planning diff check.

- [Fence retry](fences-retry.log) passed 38 enabled blocks with four
  explicit skips across §§10.7, 10.8 and 14.4. The [first run](fences.log)
  had 37 passes and one failure. Its example used
  `(bind choice (if recorded Choice:Good Choice:Bad))`. The JS
  documentation compiler rejected the conditional initializer before
  reaching the typed match. Independent isolation reproduced this
  restriction with an unrelated generic family on the earlier
  compiler too. See `D-2612-MCON` in the planning discovery register.
  The retained example directly binds the local
  `Choice:Good` value and asks the reader to change it to `Choice:Bad`.
- The [Lykn replay](replay.lykn) extracts the new Book fences and runs
  six cases across ordinary and frozen producers, checked and stripped.
  [Final observations](observations.json) and [log](replay.log) show
  24/24 passing. Four are expected rejections of the conflicting error
  payload. Both match arms and zero, string and NaN inputs run in the
  other 20 rows. The initial helper had an extra closing parenthesis
  and did not compile. The [initial execution log](replay-initial.log)
  records the consequent missing module. The next run had four false
  failures because its oracle expected the JS diagnostic wording.
  [That log](replay-wrong-oracle.log) and [observations](observations-initial.json)
  are retained. The native diagnostic says
  `constructor payload type :number does not match expected :string`.
- [Book tooling](book-tools.log) passed formatting, Clippy and 15 tests.
  [HTML and EPUB rendering](render.log) passed. The HTML and EPUB
  contain the two §10.8 links to Chapter 14 and matching destination
  IDs `validate-captured-reading` and `rebuild-applied-reading`.
  `unzip -tq book/epub/Lykn.epub` passed. Navigation was checked in
  rendered files without a GUI.

## Replay

From the paired Book root, set `cli` to the integrated compiler's
absolute `bin/lykn` path, `evidence` to this directory and `book` to
the absolute Book root. The CLI digest was
`9d53769778359a035f2554e0e8c9899ed32a06430e4ef86fd5e3b523a22af1e4`.

```sh
"$cli" test --docs src/part2/chapter10/7-exhaustiveness.md \
  --docs src/part2/chapter10/8-option-result.md \
  --docs src/part3/chapter14/4-interop-spectrum.md --fence lisp \
  --out-dir target/teaching-close
"$cli" compile "$evidence/replay.lykn" -o "$book/target/teaching-replay.mjs"
deno run --no-config --allow-read --allow-write --allow-run \
  "$book/target/teaching-replay.mjs" "$book" "$cli" "$book/target/teaching-replay"
make test-build
make build-mdbook
unzip -tq book/epub/Lykn.epub
```

No source promotion, push or slice closure is implied by these checks.
