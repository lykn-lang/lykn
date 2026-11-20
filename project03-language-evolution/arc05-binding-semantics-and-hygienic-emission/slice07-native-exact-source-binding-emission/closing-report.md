# S07 closing report

S07 closed after Sol independently verified source `698a6ece`
and the closing metadata at `94750bfa`. All seven NI criteria are
done. The original CC proposal and its focused receipts follow.
[Independent verification](cdc-verification.md) and
[retrospective](cdc-retrospective.md) record the final disposition.

## Correction06 CC handoff

## Candidate and ownership

- Worktree: `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`
- Branch: `codex/qualified-adt-core`
- Candidate: `698a6ecea1319e94df70a8cf22434384bf113992`
- Tree: `bf6ef6419e35a4deb4a0c3c6bfa3d9d95d33c929`
- Parent: `c6baa9899a3ab42670223de0854a1155b2b64dbf`
- Tree clean after commit. Exact changed paths:
  - `crates/lykn-lang/src/emitter/runtime_names.rs`
  - `crates/lykn-cli/tests/generated_name_hygiene.rs`
- Commit uses `git commit --only -F`; `git interpret-trailers --parse` shows contiguous Codex and Billo AI coauthor trailers.
- Luna's source/build ownership is handed back to root/Sol. No full canonical gate was launched by CC.

## Correction and proof

The live writer sends a legacy catch `spread` operand through `emit_expr`; `rest` goes through `emit_pattern`. In both catch definition collection and default/executable visitation, the planner now recurses into spread child slot 1 in legacy catch mode. Rest keeps ordinary pattern mode. The spread branch does not register an ordinary pattern root, so legacy shorthand key/value behavior and child paths remain intact. No writer, lowering, schema, or public compiler changes.

Added one generated-name regression group with eight named Source inputs, each sent through actual native CLI `compile` and offline Deno execution. Exact expected stdout:

| Source fixture | Expected stdout |
|---|---|
| `catch-array-spread` | `100 8\n` |
| `catch-array-rest-control` | `100 8\n` |
| `root-spread-default` | `100 41\n` |
| `root-rest-default` | `100 41\n` |
| `root-spread-shorthand` | `100 8\n` |
| `root-rest-shorthand` | `100 8\n` |
| `catch-nested-legacy` | `100 8\n` |
| `catch-nested-ordinary` | `100 8\n` |

At held `c6baa989`, independent correction05 observed `catch-array-spread` as `8 8` while its paired rest control was `100 8`. Its broader spread-default fixture was `100 100` (rest default `100 41`); spread shorthand exited 1 with `ReferenceError` while rest shorthand was `100 8`. These paired outputs discriminate the consumed child role and are preserved in `artifacts/cdc/correction05.md` and its exact fixtures. The current test asserts every candidate output and empty runtime stderr.

## Focused receipts on immutable candidate

All commands used `DENO_DIR=/Users/oubiwann/Library/Caches/deno`, `XDG_CONFIG_HOME=/private/tmp/s07-correction06/xdg`, and `TMPDIR=/private/tmp/s07-correction06/tmp`.

- `cargo test -p lykn-cli --test generated_name_hygiene`: 18/18, including the actual native CLI/offline Deno regression and existing native `.lyk`/public JS-backed preflight test. Full log: `/private/tmp/s07-correction06/evidence/focused-cli-pinned.log`.
- `cargo test -p lykn-lang --lib emitter::runtime_names::tests`: 22/22. Log: `/private/tmp/s07-correction06/evidence/planner-tests.log`.
- `cargo test -p lykn-lang --test discard_bindings`: 23/23. Log: `/private/tmp/s07-correction06/evidence/discard-bindings.log`.
- `cargo test -p lykn-lang --test remaining_discard_bindings`: 24/24. Log: `/private/tmp/s07-correction06/evidence/remaining-discard-bindings.log`.
- `cargo fmt --check` and `git diff --check`: pass before commit.

Preserved first attempt: full focused CLI suite initially had 17/18 pass; the existing public normal-test replay hit the stale local `target/release/lykn` freshness guard. The product tests, including correction06, passed. After `cargo build --release -p lykn-cli --bin lykn` (8.61s), the exact suite passed 18/18; pinned replay above passed again. Receipt: `/private/tmp/s07-correction06/evidence/focused-cli-first-attempt.md`.

## NI evidence, explicitly proposed by CC

All NI rows remain **open** until Sol independently reviews/replays this immutable candidate and root records disposition. Correction06 is a narrow catch-role correction; prior correction05 evidence is relevant background, not acceptance for this pin.

| NI | Proposed evidence and remaining independent gate |
|---|---|
| NI-01 | Prior focused identity/foreign/escaped collision cases remain in the 18-case generated-name suite; planner suite is 22/22. The added spread pair confirms foreign `someName` remains 100 beside local `some-name` value 8. CDC must verify identity claims on this pin. |
| NI-02 | 22 planner tests and both discard suites (23/24) pass; new paired catch spread/rest, nested default, and shorthand runtime outputs are exact. CDC must verify lifetime/catch semantics on the immutable pin. |
| NI-03 | Generated-name suite is 18/18, including new legacy spread shorthand and ordinary rest/nested controls; no interface or role files changed. CDC must independently retain public key and shorthand dispositions. |
| NI-04 | No interop/protected-root code changed. Existing focused opaque, physical-name, and protected-host cases pass as members of the generated-name suite. Full source-policy and runtime controls still require independent replay as required by S07. |
| NI-05 | New fixtures go through native CLI compile and Deno; existing generated-name suite includes `.lyk` check/compile and the public JS-backed preflight/runtime path. Public kernel JSON and package/materialized consumers were not rerun in this correction. CDC must replay required entrypoints and materialized consumers. |
| NI-06 | Exact two-file pin, clean tree, formatter/diff checks and focused suites pass. Canonical `make check`, docs-once, materialized 15-comparison/strict-child gate, citations, gzip budget and full Rust suite were not run by CC on this pin; they are explicitly handed to Sol. |
| NI-07 | Open and not claimed. Root owns retrospective, BS-07, LC/QA and API/guide/research routing after independent disposition. |

## Slice-to-arc disposition

This candidate repairs the remaining witnessed writer-role discrepancy in S07's catch spread coverage. It makes no change to public compiler policy, raw writer/lowering semantics, schema, or adjacent slices. CC proposes the S07 correction only; S07 ledger rows, Arc05 status, downstream rows, and closure remain root-owned pending CDC/CRC.

## Root receipt inventory

The [issued correction](cc-prompt-iteration06.md) fixes the remaining
spread-role defect within the original S07 contract. The
[correction06 CC receipts](artifacts/cc/correction06/) preserve the
first focused failure and the successful focused streams. Sol executed
the original explicit spread/rest pair on the held pin. Root executed
the default and shorthand pairs added to that report. Earlier
[CC](artifacts/cc/) and [independent](artifacts/cdc/) records preserve
the initial and corrected designs, holds, source inputs, outputs and
gate receipts. This report records the implementer's proposed result.
The independent verification and retrospective govern the final close.
