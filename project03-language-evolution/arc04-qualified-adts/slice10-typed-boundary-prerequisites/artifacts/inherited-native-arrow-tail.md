# Inherited native arrow tail emission defect

Independent Sol CDC finding, 2026-12-15. This is an ordinary actual-source failure outside the rebased S10 patch, not merely a replay-driver limitation. The release canonical gate nevertheless passes; it lacks this discriminator.

## Minimal source and observations

Exact source is retained in `arrow-tail-control.lykn`:

```clojure
(bind pick
  (fn ()
    (if true
      (block (return 7))
      (try (return 8) (catch err (return 9))))))
(console:log (pick))
```

Native compiler returns 0 but emits `const pick = () => if (true) {`, and Deno rejects the generated module with `SyntaxError: Expression expected` (runtime exit 1). Exact current native receipts are `arrow-tail-control.native.compile.{stdout,stderr,exit}`, `arrow-tail-control.native.{mjs,stdout,stderr,exit}`. The actual public compiler returns 0, generated module returns 0, and stdout is `7`; matching `arrow-tail-control.public.*` receipts are retained. No handwritten JavaScript probe was used.

The original replay-helper failure is retained in `replay.lykn`, `replay.mjs`, `replay-compile.*`, and `replay.{stdout,stderr,exit}`. Its native compilation returned 0 and execution returned 1. The minimal source above confirms ordinary user-source impact independently of that helper.

## Attribution to published ancestry

Reviewed release is `a9fe9cf0c8f229fdce1db6c828aa5428ad27a8e6`, tree `b1ed8e32dd303f82313605198b033f1ad7e21a6b`, over already-published `425d4c2df79e53575da2cf8b1f9bf7b359b9fb95`. The rebased commit is patch-identical to `fce60746` by `range-diff.txt`.

The existing, unmodified checkout `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/tail-try-contract/lang` reports HEAD `8f04d5276434de6ac61282ad630032b995be5243`, tree `1443150e25147e664a26f8a6100e072aabbc8b7f`. Its existing release compiler, timestamp 2026-12-14 22:00:12, SHA-256 `a7fb7cd6270d28759eb5820b95b8c5cce91eb728bcab25d1c10fbf7a2d1f3561`, reproduces compilation 0 / runtime 1. See `tail-baseline-bin-sha256.txt` and `arrow-tail-control.baseline-native.*`. No build, clean, or mutation occurred in that checkout.

`git merge-base --is-ancestor 8f04d527 425d4c2d` returned 0. The ancestor-generated module is byte-identical to the current native module (`arrow-baseline-cmp.exit` is 0). `tail-to-published-emitter.diff` is empty for `crates/lykn-lang/src/emitter/forms.rs` and `crates/lykn-lang/src/codegen/emit.rs` between that ancestor and the published base. The current patch's native emitter diff is retained in `rebased-native-emitter.diff`; it changes ordinary callable staging, whereas this zero-parameter arrow does not enter that staged path and its arrow assembly/writer are unchanged.

The frozen binary has pinned-checkout, timestamp and digest attribution, not a cryptographic proof of its original build inputs. Executable reproduction plus unchanged relevant published emitter source gives concrete evidence this is inherited, rather than a regression introduced by the S10 rebase.

## Disposition

Record an upstream native compiler follow-up for statement-shaped conditional tails containing try in arrow callables. Do not hide the failure or claim the entire release compiler has no defects. With root's explicit scoped authorization, it does not block promotion of this patch relative to its already-published base: canonical, cold M6, bundle, and direct S10/tail/match composition all passed. No gate was bypassed or weakened.
