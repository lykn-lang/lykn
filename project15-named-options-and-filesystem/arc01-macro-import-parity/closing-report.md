# Arc01 macro import parity — composition handoff

Two independently accepted bounded source commits compose on
codex/named-options-fs:

- S01 26d9863974cbff9b4b46657039aac437018636c6 repaired native
  explicit macro exports/import name mapping and canonical alias
  spelling on both compilers. [Independent S01 review](slice01-explicit-macro-exports-and-aliases/cdc-verification.md).
- S02 ee3ee6e42f984605b121e0e45bed2694ef76b463 tree
  a81db06b1356f214bf349f5aae9f204943a27069 restores original
  surface module identity under aliases with typed implementation
  representation and module-owned callback registration. [Independent
  S02 review](slice02-surface-macro-instance-identity/cdc-verification.md).

The actual S02 current-source independent gate includes 30 surface
identity lifecycle records, 36 S01 controls and three staged records.
The original held same-name surface module witness now passes and
owner-relative callbacks preserve private helpers, counter instances,
multiple directives, warm/repeated cache and failure recovery. Native
legacy bare-only compatibility, public private import rejects and
existing differing repeated-path policies retain their explicit
dispositions. Canonical make check passes 1,809 JS/Lykn tests +117
steps, 491 documentation examples and all Rust suites. Targeted
protocol 1, native macro 15, public 6, actual staged testing,
cold embedded loader equality and alias example pass. DD37 84,960
gzip bytes under 92,160. The two slice packets preserve exact current
code, original and failed attempts including the recovered initial
cached-only failure. No new npm/library runtime dependency is
introduced by the repairs.

| Row | Composed evidence proposed for arc acceptance |
| --- | --- |
| MI-01 | S01 explicit name, alias/as and privacy acceptance, repeated with S02 current source. |
| MI-02 | S02 exact original collision, ownership, helper/counter/registration and cache/recovery, legacy/runtime imports and actual consumers. |
| MI-03 | Current-source canonical, cited path, DD37, package stage and cold delivery/real alias example. Explicit guide, actual browser unsupported macro-import boundary and Book impact retained. |

Rust API compatibility change: exposed CompiledMacro.js_body became
typed implementation; retain exact range 26d98639..ee3ee6e4 in Arc04
API audit. Initial Book census and required update ownership remain
Arc04. Ordinary macro function-sharing through library-local compiled
companions, lexical await and actual fs library scope remain with
Arc02/03. Project FS-01 is proposed for composed closure only upon
independent arc-level review. Source is on its task branch; release
integration is tracked separately. The two-contributor review and
retrospective complete the arc close.
