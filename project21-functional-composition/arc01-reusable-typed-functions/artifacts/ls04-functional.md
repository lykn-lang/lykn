# Functional input for S02d

[Iteration record](ls04-iterations.md) · [Frozen input](ls04-functional.tar.gz) ·
[Size control](../slice02d-local-signature-size/slice-plan.md) ·
[Local scope](../slice02b-local-stored-signatures/ledger.md)

The isolated build at lang/.worktrees/p21-a01-callbacks/target/p21-lead/ls-functional
is the functional reference for the size work. The lead applied the nine-path
patch to a clean export of 4d6dcb27. Both embedded JS files matched their
source copies. All nine source digests matched the task branch and the
export. The resolver and binding walker now share the source positions for
typed slots. A generic initializer remains a reference. The checker has no
new authority to dispatch definitions.

| Input | SHA-256 |
| --- | --- |
| 920-entry packet | 3fdc4824ea47dc2bc257cc1dff5eac5e5c2c72440de57f749f6d6ff0e7c39e51 |
| ls-functional.patch | fdcb5e5c3da21a6f0f26f3781d2878824f4b22d484ce3062d41bcc761c95a630 |
| Fresh release CLI | 5c936c319b0daa1e20959606960f7568d270989af6f87b12d2f0149ca7e08119 |

The lead used `cargo build --locked --offline --release --workspace`,
copied the CLI from target/release to bin and ran `bin/lykn build` in a
fresh XDG cache with matching packages. Pinned Deno 2.7.7
`make bundle-size-check` exited 2. Raw 843,202 bytes, minified 389,119,
gzip **114,941**, 253 over 114,688. Hold this input for comparison only.

## Results and limits

* All 464 local observations met their conditions across native checked,
  native stripped, staged Public and browser. These include 216 executed
  successes with exact outputs, 224 compile rejections with diagnostic
  checks, and 24 structural quote controls. The reserved parameter and
  exact-to-broad binding failures are controls. The latter rejects at
  the broad annotation and cannot prove behavior after that annotation.
* Of 548 earlier route records, 530 were identical after normalizing the
  replay directory in stack paths. The 18 changes are precisely the
  [reviewed keys](ls04-iterations.md). The program inventory remains 40
  compile failures, 31 runtime failures and 73 completions out of 144.
  Stored-slot disagreements are zero. The six ordinary-body disagreements
  stay open. Four concern the contradictory return and two concern a
  skipped call inside a top-level host argument. Do not change literal
  branch result inference to implement an independent use check.
* The ten mutable cases printed 8. In each native mode the stale child
  failed to compile, the scalar printed 11 and the untouched case printed 7.
* On this same isolated input, the lead ran
  `cargo test --lib --all-features --workspace --offline --locked`
  (1,631 passed with no ignored or filtered tests), staged `bin/lykn test`
  (1,976 passed, 121 steps) and the four documentation suites (501 passed).
  In the capture example, all three checked routes guard both n and step.
  Native stripped emits the direct arrow with neither check. In generic let,
  the checked routes retain the function guard on step.
* These are functional checks. S02d still needs identical behavior under
  the size cap and full delivery checks before task-branch acceptance.

## Repeat the comparison

Extract both the iteration packet and this packet in a new directory.
Set D to /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead.
The lead repeated these checks after extraction and compared stdout byte
for byte with ls-functional-full-score.log and ls-functional-vs-lexical.log.

```sh
deno run --no-config --allow-read=ls-functional local-full.js ls-functional
deno run --no-config --allow-read=lexical,ls-functional compare-full.js lexical ls-functional "$D/lexical" "$D/ls-functional" baseline
```

For a fresh build use the source patch on 4d6dcb27 and verify against
ls-functional-all.sha256. The runner native-observe.lykn is supplied
alongside its generated JS and inputs. The inputs under target/p21-lead
are grouped by observation family. From the staged tree, for example,
run `deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/layout --allow-run=deno,target/release/lykn target/p21-lead/native-observe.js layout`.
Use a separate output tree to preserve the captured observations.
