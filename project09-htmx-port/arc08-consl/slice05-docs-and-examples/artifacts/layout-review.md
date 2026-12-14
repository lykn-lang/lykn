# Slice05 Project10 layout and import review candidate

This is a concrete review candidate, not approval to adopt goldens. Source baseline is the Operator-approved composition `946f61ab31b5a37150b95239f9683890fe0fdc3d`, which contains the Project10 authored layout bytes from `904b13a5a8564793f2c248461407a534db5e0a64`. Candidate digests are from the Slice05 source worktree after the consl migration.

Across the 17 Project10 modules below, the authored layout/comments/provenance are preserved. Each file gains one `(import "@lykn/consl" consl)` after its notice/run header. Existing native log call sites change from `console:*` to the imported `consl:*`; calls with multiple native arguments remain one call, and JSON examples still pass one serialized value. No formatter was run. The three 904 updates in `collection-folds.lykn`, `in-memory-record-queries.lykn`, and `message-channel.lykn` retain their exact reviewed comments/alignment. The four historical approved anchors remain identifiable, ten replacement candidates remain candidates, and three first-adoption examples remain pending review as in Project08's taxonomy. No golden registry has been changed.

Exact full deltas are reproducible with:

```sh
git diff 946f61ab31b5a37150b95239f9683890fe0fdc3d -- <source-path>
```

| Project08 disposition | Source path | Baseline SHA-256 (`946f61`) | Candidate SHA-256 | Representative exact call-site edit |
|---|---|---|---|---|
| historical approved anchor | `church-numerals.lykn` | `a9ef172363579d2dec874b90759acf14aaa0785af5afb207fb3c9801764f1a64` | `59100db38c35e3c346d6d495b394f5fca1c693e7a2b1f0cff743730df7ff0cec` | `(console:log` → `(consl:log` |
| historical approved anchor | `fizzbuzz.lykn` | `35f17dbbf1f9feb5871ea5be474c2c7b3ae5aa8100d06a838278e1ec42611fb8` | `d378af012026969ab6c1585a3908a8d6e2971c2941c5b5ad0295bd4790d3c739` | `(console:log (JSON:stringify (fizzbuzz-range 15)))` → `(consl:log …)` |
| historical approved anchor | `guessing-game.lykn` | `810cbc15d43aeff23c2a518dbcc127c5473aa844f6a1aabcc2a89ae0a03ca799` | `dc14c246003fe155a3c99303611d0de2adb03e941f0b889ac35eacc9fe8280c6` | `(console:log (JSON:stringify (play-guesses 7 #a(10 1 5 7 2))))` → `(consl:log …)` |
| historical approved anchor | `short-circuit-macro.lykn` | `5186e9fc249c672879edf406dc5e5927f81ffb06811d5517aee5746b88e305e1` | `8ff9b5bb8e2d7f847b1508529278e48cd26b601480b263b4cff993c03f8c4fc9` | `(console:log (JSON:stringify (express events)))` → `(consl:log …)` |
| replacement candidate | `factorial-cli.lykn` | `36a60b428e25502b2cd6eb0d1d849ff310c42741f12ab857eb3f6a4b9469ac3c` | `ffa2f9837d0a552ca27da3abd6e852853c96aaa669c1d80343972b41227361e8` | `console:error` and `console:log` → `consl:error` and `consl:log` |
| replacement candidate | `collection-folds.lykn` | `369ea04333abea2f874f0f99353cf36a25f94ebda7625d33ab6d99f22b297cc9` | `8d088988b2a7999b4699aba6533b687e9fdd1957ffa98121a5eb55c6d3d45d46` | `(console:log` → `(consl:log`; reviewed comment and reducer layout unchanged |
| replacement candidate | `geometry-and-units.lykn` | `50271ef0a3615271c076b7a16183bc6661c37169f797174610ea8c468bc27b11` | `9a62918fdabd4bace4810f2a7eee7378379866d12daeb833c7c64a86973256e2` | `(console:log` → `(consl:log` |
| replacement candidate | `in-memory-record-queries.lykn` | `27fedfa0641a5fbe1fa24e44f9070baa85f578a7c0ef3794765a0c0aaa772c7c` | `3e2f8909503cce19a097d23b3d4490031c66ac4a1774f7c828e0428cc80f908b` | `(console:log` → `(consl:log`; reviewed pipeline alignment unchanged |
| replacement candidate | `account-transitions.lykn` | `1c9deea9ddc1f2331f3cebe0dff095ebceda73814d0109931f6bb0e5976c7289` | `6bee6f932c1fc8d80e50b6dfbb826de691a0baf75a56f29f914c6f814ab01f81` | `(console:log` → `(consl:log`; one serialized argument unchanged |
| replacement candidate | `closure-objects.lykn` | `db6839867134a56fe1bec1cffa8c75e5206a05171099a0f2d967c8405ad7b737` | `c5093bb59f7ec0f8558798f8a8e71222f545ccba4d2c48bf624505ca384fe514` | `(console:log` → `(consl:log`; closure data/order unchanged |
| replacement candidate | `goal-planning.lykn` | `b89b59dd59616cd329eb5e732afdebc762f4b9bc4f9a0ff39d7566d9c2d44fb7` | `879a2c7f1a79b710029cdf94d3ad53057d4f1fd6c6f68b10030c6c9e0877d7e9` | `(console:log` → `(consl:log`; one serialized result unchanged |
| replacement candidate | `fetch-sequential-and-concurrent.lykn` | `a170c8e98020e29608d8c90ee3347aeae4af8ecec3e5fb0df351a225cfde75ae` | `04c4956e509dd0c9f26bbeea8a80807c3fb862aeb4b187c37765a114c5e5f149` | `(console:log` → `(consl:log`; request order unchanged |
| replacement candidate | `message-channel.lykn` | `2450122102b7eece73e4db667e6a15847848d0b4334cf6a751f758d3eefea263` | `f09b310bcdeb608935aeacd7e983b3be4723d8cb833fefbf8042b2ff151a7f23` | `(console:log` → `(consl:log`; listener/send/await/finally layout unchanged |
| replacement candidate | `message-counter.lykn` | `06e1a7bf4f6139bf1ef9a708e5c542eada5f64f1681e7cbe0461428ed75c28d3` | `27c3a5f8ff559dd70bf2aa41351ec4b180cdd7449734299b9595bf7314630135` | `(console:log (JSON:stringify #a(first-reply second-reply)))` → `(consl:log …)` |
| first-adoption candidate | `message-ring.lykn` | `db3e7d21805b9831a9f0eb92aee2fbe56a1017d00ddf3f6e4ff7a43f5ae2edaf` | `7e4ed0977a08662ba50d6f96d5a4674132a477f61dbee55ed7058f621b3413a0` | `(console:log (JSON:stringify result))` → `(consl:log …)` |
| first-adoption candidate | `fish-messages.lykn` | `38f08f175a36fe579d8174ade753b76da1724701eb823c77b30f3b43e809635e` | `9647ca7a7e7bb0dd629cd0c339759a4e9fc55705f255e793a92df304e9a2d83e` | `(console:log` → `(consl:log`; native reply ordering unchanged |
| first-adoption candidate | `handler-replacement.lykn` | `6d299dc0ac85a75bab02bac10b780c676a0c805098186179e5e76103f282a77b` | `76cc17add00df969d6ac8ea50af1ea78a6ee2cee571a7456d29705268550e2b3` | `(console:log (JSON:stringify (obj :before before :after after)))` → `(consl:log …)` |

The call-site snippets show the full changed prefix; unchanged nested arguments are present verbatim in the pinned source and exact `git diff` above. The initial table draft had duplicate disposition rows; this corrected table has exactly 17 distinct paths and the published four/ten/three taxonomy.

## Candidate verification so far

- `PATH=<Deno 2.9.6> ./bin/lykn check examples/surface/*.lykn`: all 26 modules passed. A first invocation without Deno in `PATH` stopped at the macro module with the actual prerequisite error; the explicit-runtime rerun passed.
- `PATH=<Deno 2.9.6> ./bin/lykn lint examples/surface/*.lykn`: no lint findings, 26 files.
- `./bin/lykn test test/integration/ported-surface-examples_test.lykn`: all 18 selected tests passed (0 failures). Baseline selected the same 18.
- Contracts native CLI run exited 0: eleven deterministic rows match the separately preserved supported-guard native oracle; its one timestamp differs by the expected clock value. Root also reproduced the staged Deno and in-app consumer.
- i18n native CLI run exited 0 and its 12 stdout rows compare byte-for-byte with the original native baseline. Root independently replayed the formatter-first version from a fresh copied stage with the same output.
- Preserved unrelated baseline failures: `data-types` exits 1 on `Some is not defined` before output; `showcase` emits the same first two rows then exits 1 on `Point is not a function`; `threading` exits 1 before output on `str is not defined`. The migration does not repair those examples. `main` is random: its greeting row is stable, while the second output differs between runs by design.

This packet is a candidate for review, not golden adoption or slice acceptance.

## Separately authorized threading refinement

Duncan's iteration04 is a narrow legacy example refinement outside the frozen
seventeen-file Project10 candidate packet. In `examples/surface/threading.lykn`,
the consecutive `city`/`missing-city` scalar lines and the two lines in the
existing `when-let` Some body now use `consl:log-lines` with complete template
values. The `if-let` mutually exclusive branches and enclosing `when-let`
boundary are unchanged. Final authored-file SHA-256:
`d89b4dd13e6ebd5812d59e24a7ce2c3fa7975a802b035d8750cde54a66beba27`.

The full-file `str is not defined` baseline failure remains. Root's independent
staged before/after body witnesses are under
`/private/tmp/lykn-arc08-doc-consumer.vxClL44n/target/consumer/` as
`threading-pairs-before.{lykn,out}` and `threading-pairs-after.{lykn,out}`;
both runs exit0 and match four exact scalar output rows. The CC's own
native-versus-facade excerpt comparisons are documented in `reproduction.md`.

## Operator disposition and exact source preservation

Root presented this exact seventeen-path packet to Duncan and supplied the
canonical task worktree for his Emacs review. Duncan reviewed the examples
positively; root recorded the other reviewed layouts as approved in substance
and the specific two-pair threading request as iteration04. The subsequent
suggestion to group alternative threading branches was explicitly withdrawn
before implementation; the accepted result is iteration04 only. The earlier
“candidate” and Project08 taxonomy statements above preserve the original
packet's state, not a claim that this user review never occurred.

The language commits75665098 and aba88478 preserve these seventeen packet
digests. The latter changes only two guide fences/prose following independent
review and has no example-layout delta. Final assigned review must reconcile
all seventeen exact source hashes. This Slice05 review authorizes the rollout
layouts; it does not repin Project08 #10's formatter golden registry or accept
the whole slice. Formal #10 golden adoption remains with its existing owner
and separate authority. No formatter write or golden-registry mutation occurred.
