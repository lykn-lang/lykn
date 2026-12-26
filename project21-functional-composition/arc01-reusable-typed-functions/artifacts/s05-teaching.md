# Reader review and local operator checks

[Scope](../slice05-composition-lesson/slice-plan.md) · [Independent verification](../slice05-composition-lesson/cdc-verification.md) · [Replay packet](s05-teaching.tar.gz)

## What Duncan decided

Call the saved ordinary composer `>>>` and the saved Kleisli composer
`>=>`. A generic `pipe` name is ambiguous across languages and shells.
Use `>>=` for monadic bind with the wrapped value first. Duncan wants
`>=>` at language level so other libraries can participate. He requested
a substantial Book section that teaches the contrast and brings back
the example with a fixed middle argument. His review of that example
does not decide the future of partial helpers.

## Landed locally

| Home | Base | Local commit | Scope |
| --- | --- | --- | --- |
| Language `codex/p21-a01-callbacks` | ab1706ab | 692c6bdd68af301194035b292abb9db9dd527d0e | Runnable saved-composition lesson, Guide 06, Lykn skill and exact-output test |
| Book `codex/p21-a01-book` | bf31620 | ed248c792e0a5816a4a85c49a64d2334e163d388 | Chapter 13 contents, retained threading anchor and new `src/part3/chapter13/5a-composition.md` |

The source pins are in `lang/.worktrees/p21-a01-callbacks` and
`.worktrees/p21-a01-book` respectively. No compiler, prelude, package,
release or publication changes. The full operator contract remains an
[Arc02 obligation](../../artifacts/design.md#shared-language-contract).

## What the programs establish

The four routes were native checked, native stripped, Public and the
browser entry under Deno. The reader programs, two extra typed examples,
the name and trace controls, and the full saved-composition lesson gave
32 expected executions. The three rejected exploratory drafts supplied
12 further observations. The 44 rows are distinct by input and route.
The independent 32 rows overlap. Do not sum them.

- A typed ordinary composer saved both input orders, yielding 10/20
  and 8/18. The full example preserved all 19 prior output lines as
  a prefix and added four retry lines. The existing unused-binding
  warning for the extracted method is unchanged.
- A local Result-specific `>>=` and `>=>` joined parse and validation.
  No stage ran at construction. A bad string produced the same Err
  object and no validation call. Zero reached the validator. Twelve
  returned the range error. The trace control has an unused
  `read-retries` binding from its shared prelude.
- Each of `typed-option.lykn` and `typed-result.lykn` declared its own
  parametric `>>=` and mapped a wrapped zero to the text `count=0`.
  These are separate programs. They establish that the name and direct
  typed calls work for each family. They do not select an implementation
  in a mixed program, test a generic failure path, or establish shared
  dispatch. The Result probe reconstructs Err in its unexercised branch.
- `draft01` and `draft02` attempted precise callback signatures with
  concrete and applied Result owners. `draft04` tried exact signatures
  across a match and host call. All were rejected at compilation.
  Diagnostics vary by compiler. Keep these as inputs to minimization,
  with no claim that they isolate one common cause. The working lesson
  explains why its local callback annotations only check callability.
  `draft03` was an earlier working form before adding the trim step.

## Checks and preserved conditions

The fresh final `make check` passed 2,478 Rust tests in 70 suites,
1,995 language tests with 121 steps and 502 documentation tests.
The committed citation check passed 66 documents with 601 historical
citations. Pinned Deno 2.7.7 measured 116,866 gzip bytes under the
122,880 cap, unchanged from S04. Compiler and expander hashes matched
S04. The source and Book patches reproduced from their commits.

The first full test run got 1,994/1,995 with all 121 steps. The saved
lesson regression still expected exactly 19 calls. Correction 02 appended
four expected tuples after checking the original 19 unchanged. No change
to equality, compilation or evaluation. See `before-test-update/`.

The initial sandbox denied a syntax check in `func_test.lykn`. A rerun
with ordinary filesystem access passed. The initial EPUB build lacked
network access for the existing Creative Commons badge. The online build
then exposed two Markdown link targets that EPUB retained verbatim
(D-2612-BEIL). Both new links now point to existing HTML members in both
editions. The earlier HTML and EPUB excerpts are in `prior-links/`.
The new section appears in the contents and navigation between nil-safe
threading and conditional binding. The previous threading anchor survives.

All 15 Book tool tests passed. The Book passed 552/552 in the project.
The standalone control remained limited to the existing Chapter 29
`testing` import failure (551/552, D-2612-BK29). Guide 06 passed 41/41.
Skill checks gave 12/13 without the fs delivery and 13/13 after a real
fs build. The example read printed `Hello from Lykn.` The draft inner
binding shadowed `with-count`. The final `format-retry-count` is lint-clean.

Of 2,112 historical routes, five had known unused warnings in a different
order. The strict comparator returned 1. The scoped D-2612-UORD comparison
returned 0 without other changes. The original capture is in the
[S04 integration packet](release-ab1706ab.tar.gz).

## Reproduction

Extract both packets in an empty parent directory. Run the following
from `s05`. The last two comparator arguments are the paths recorded
in diagnostic text. They need not exist on the replay host.

```sh
deno run --no-config --allow-read=export/target/p21-lead,example.log score.js
old=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-ab1706ab/export
new=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/s05/export
deno run --no-config --allow-read=.. compare-warnings.js ../p21-release-ab1706ab/export export "$old" "$new" >actual
cmp actual reviewed.log
cd ../target/p21-cdc/s05/cdc
deno run --no-config --allow-read=data --allow-write=score-book.json score.js
deno run --no-config --allow-read=data --allow-write=score-source.json score-source.js
```

The extracted source patches and rescored outputs matched.
Packet SHA-256 `680fee68d5ca038dcf240461e8833ca790a3775b0a86e606d6af44fc5c4965ed`.
