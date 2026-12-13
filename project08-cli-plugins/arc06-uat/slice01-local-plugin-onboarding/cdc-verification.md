# Arc06 S01 — independent verification

Reviewer: CDC `/root/cdc_arc06`, requested OpenAI gpt-6.1-sol/high under the
approved Two-Contributor arrangement. Implementer:
`/root/cdc_arc06/cc_arc06_s01`, explicitly dispatched OpenAI gpt-6-luna/high.
Backend identities beyond dispatch configuration are not inferred.

## Current state — review pending

2026-12-12: only the bounded old-host compatibility observation below has been
independently reproduced. No implementation candidate has yet been returned;
CC still owns new task source/index/build and runs its native full gate. Active
assignment is preserved `cc-prompt-iteration01.md` at planningbb4c6de8, initial
assignment925f02a9 retained; executed corrections0/5. No source/close/retrospective
or Linux acceptance is claimed. All nine S01 ledger rows remain open.

CDC read the completed doer intake/readback in `artifacts/cc-execution.md` before
candidate review: no-build/static admission, ordered numeric input/refusal,
snapshot/commit-phase and bounded-grant implications are coherent. CDC caught
the wording “catalogue schema unchanged”: namespace version remains1, while
provider grammar extends with buildPolicy. CC was asked to correct that
distinction and retain actual old-host fail-closed coverage. Intake attestation
does not replace source review or behavioral reproduction.

## Independently reproduced old-host baseline control

This proves the fixed proposed field's behavior on the accepted old host,
separately from new-host implementation and ordinary Rust test populations.
Date2026-12-12; actual reviewer execution, not doer attestation.

Inputs rechecked directly:

- Frozen binary `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn`.
  SHA256 `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`;
  native `--version` prints `lykn 0.6.0`; owning checkout HEAD
  `08a20a1aa6da782d01c17244377a4d8a60f3e698`.
- CDC copied the doer's static fixture to fresh independent directory
  `/private/tmp/arc06-cdc-old-host.AaoXwH`, containing only `project.json`.
  Original source fixture is `/private/tmp/arc06-old-host-control.iGw9cN`.
  Both file hashes after execution equal
  `6a9868881a2367016c2d07c8a0ee28fc4d10f68718a0683845732a0d1d6a243d`.
- Static catalogue version1 has `new-local`, lykn-project provider with
  `buildPolicy:"existing"`, separate nonexistent `../provider`, exact
  `@example/tool`/`./cli`, empty runtimeArgs; and unrelated executable command
  `unrelated`, `/bin/echo`, no prefix args. This is a negative/control fixture,
  not the new installer's generated-provider happy-path proof.

All old-host commands ran with the fresh fixture as cwd. Exact native calls:

```text
/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn plugin list
/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn --help
/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn unrelated retained-control
```

Observed:

| Check | Exit | Actual observation |
|---|---|---|
| plugin list | 2 | `registration 0 (new-local): unknown provider field "buildPolicy"`; only unrelated appears in catalogue. |
| root help | 0 | Same field diagnostic; unrelated appears; new-local omitted. Actual help includes synthetic core `help` in addition to the14 declared root enum commands. |
| unrelated invocation | 0 | Prints exactly `retained-control`. |
| file inventory/hash | 0 | Only original fixture manifest present, with matching original/copied hash; no provider build/cache/state. |

The unrelated invocation was repeated as a standalone native command for
unambiguous exit capture after an earlier compound inventory command; both
printed the same text. Tool output identifiers: input/hash/versionff91f9;
list453cec; helpc72c1b; standalone invocationb76223; original/copied hashesad201a;
inventory18d3e7. No new task source/index/build operation occurred, and no old
checkout source/build mutation occurred.

Applicability: partial evidence for A06-S01-03 and buildPolicy compatibility.
It directly establishes old-host rejection and unrelated-command usability on
macOS. It does not establish new-host output policy, generated installation,
freshness, Linux behavior or full slice acceptance. The fixed field/version
contract must still match the eventual exact candidate before retaining this
observation. CC removed its optional ignored foreign-binary Rust test after
identifying ordinary CI's `--include-ignored`; no silent counted-green or external
binary requirement is added to normal test populations.
