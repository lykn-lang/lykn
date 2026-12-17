# First upstream ESM startup observation

2026-12-17. CDC transcribes root's firsthand in-app observation below; CDC did
not operate the browser. Root supplied the complete receipt through its actual
tool transcript and messages, rather than a separate browser file. Native server
bytes and independent source diagnosis accompany it. This is a failed fixture
startup, not an upstream or candidate request/parser behavior result.

## Exact candidate and firsthand observation

Source commit `15d0c8114b6590bee7bac668f7650683db3014f1`; served27-file manifest
SHA `8d566c25342034876cd53c17414cb6e5a5da739620fba2f4939928f0f6c78fba`.
First URL: `http://127.0.0.1:8139/?mode=upstream-esm`.
In-app page tab162, runId **`879fb96a-bdff-447f-918d-be75e0f01d69`**.

Root's actual browser tool calls were:

- `Opening pinned upstream in-app`: accessibility status lines7–9 showed
  activation failure before enabled controls.
- `Capturing the upstream startup failure`: DOM read returned enabled
  `buttons:[]`, the runId above, runtime
  `runtime activation failed; controls remain disabled`, terminal
  `FAILED: runtime activation failed: Error:runtime HCON parse/split/merge or falsey corpus mismatch`,
  and empty `trace:''`. Console warning/error query returned `[]`.
- `Reading the failed run receipts`: separate read-only tab163 displayed the
  real full server JSON: pageCutoff0, settledCutoff0, applicationEntryCount0,
  entries/completions/acks empty and heldPartialReceipts `{}`.

Root made **no action click, reload, retry or other-mode attempt**. No default
case, profile, parser assertion or RF passed from this page. The corresponding
[native raw receipt](refinement04-startup-failure.json), SHA
`d253c5a7b10d24fde867956912fd4a7dead62ba6b26f97065cfd5d7f4bb833da`,
matches the visible receipt content. Its [actual headers](refinement04-startup-failure.headers),
SHA `ced0eb71a981368960107e991bada86b4b87f7313d2593eaca77b5aeb434ffdd`,
record HTTP200/application-json for the archival read.

## Independently confirmed cause and preservation

Root's static inspection and [distinct CRC diagnosis](refinement04-hcon-activation-finding01-crc.md),
SHA `46ead9ce0d31de551dbb5fabf7c9a2ab89011cc2ce8cf41d2e35a34185f5f2ce`,
agree: source observer82–85 uses `(= (Object:keys empty-false):length 0)`
and the zero/null/string variants. The emitted observer's line56 compares each
native keys array to the string `"length"` AND that string to0. The latter
strict comparison is necessarily false, regardless of HCON output. Upstream
source's real falsey guard is `if (!string) return {}`. The assertion executes
before runtime listeners are installed or controls enabled.

Exact source observer SHA is
`f76aba472b923166dadc1ce8c05bc6c511540f91cc4ef8b8de99eae4afee16b5`;
compiled/served observer SHA is
`5150223ec3e99abc6db8e167c52707f0650c6a359dd4d468ef4bb5f2933e701f`.
Native source scan for `\):[A-Za-z_]` in the affected library/fixture finds only
these four occurrences. That is a scoped form census, not proof of all semantics.
No HCON product, grammar, compiler or API change is justified by this finding.

[CC gate/incident report02](refinement04-gate-return02.md), SHA
`69f769d02cb80de2456c53b3f4287d5d22bb17e2a730070bdcbbab2621b36374`,
and [full immutable packet](refinement04-final-gates02.tar.gz), SHA
`9f8547b8cc6dfd0c2bbcd46624861fef63e5655048d42cd859af823f955e209e`,
retain raw logs/responses, actual configs/lock mutation, parser outputs and the
served-root archive. The [independent served guard](refinement04-served-review01-crc.md)
remains valid at its limited asset/zero-ingress scope, not startup correctness.
CC report02's earlier “remains alive” section is historical; its appended stop
record governs. Its reference to a root-maintained separate UI archive does
not apply: root supplied the actual transcript receipt reproduced above.

After capture, kill-INT command returned0; session15587/PID18503 completed with
actual exit130. Listener check returned1/no rows on8139. All27 served hashes
remained unchanged after shutdown; source remained clean at15d0c811. No source
repair or native retry preceded the new fifth assignment.
