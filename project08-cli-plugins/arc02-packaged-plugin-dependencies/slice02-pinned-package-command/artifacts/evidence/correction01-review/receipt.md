# CDC correction01 review controls

2026-12-09, CDC `/root/cdc_arc01`, gpt-6.1-sol/high. Product source remained
clean d4ff15766c6093709eb9a5ada28668f051995891 after its captured canonical
gate. CDC froze/cmp-verified the release artifact before returning source/index
to CC for correction02. Binary SHA256:
cad8099c04b6c475c4119b4beb3b5e005c4430949adbf2539f2126ee00f6e72a.
The completed gate/source identity supports correspondence; no embedded Git
identity is claimed. No source repair or competing canonical test by CDC.

Reuse the private, locally seeded consumer described in the
[first-review receipt](../first-review/receipt.md), with the same generation
metadata and locked Deno graph. Restore regular owned bytes before each case;
this is not an actual public plugin registry artifact. First invocation of each
case redirected original stdout/stderr to the linked log; copies are native cp.

| Control | Actual exit/result | Original receipt |
| --- | --- | --- |
| Caller in consumer/nested | 0; provider cwd is consumer root, invocationCwd remains nested, actual executable is frozen host | [nested-cwd.log](nested-cwd.log) |
| Empty, quoted-space, Unicode and literal --frozen=false tail | 0; exact displayed vector, no host flag reinterpretation | [native-tail.log](native-tail.log) |
| Identical owned package files moved outside, files-root symlink installed | 2; named nonregular directory error before provider output | [symlink-root.log](symlink-root.log) |
| Entire generation moved aside | 2; native test ! -e after failure0 confirms no final directory creation | [missing-generation.log](missing-generation.log) |
| Restore regular generation | 0; invocation recovers | [recovery.log](recovery.log) |

Native cmp against the original tool-lock snapshot remains0 across all cases.
The post-failure absence check and cmp are original tool results, not separate
raw log files. No replay solely for capture; the logs retain original bytes.
This supports the repaired first-pass boundaries, not a native non-UTF8 Deno
string claim or a firewall/network-isolation claim.

The full d4 gate is passing doer evidence; CDC inspected its original completion
and relevant populations. It does not override remaining source findings:
the same approved fresh reviewer independently found normal-exit worker join/
stdin-inner-error races and premature generation publication. CDC read and
agreed with those exact paths. [Correction02](../../../cc-prompt-iteration02.md)
is active2/5. Fresh audit performed no edits/tests/network/acquisition and is
bounded source review, not final registry/platform/arc acceptance.

All nine S02 rows remain open. Actual public JSR preparation and final source/
gate reproduction are still required; no external write authority is inferred.
