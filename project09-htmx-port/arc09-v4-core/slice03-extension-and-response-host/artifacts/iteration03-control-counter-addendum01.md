# Iteration03 counter and dispatch clarification

2026-12-18. Root explicitly confirmed this source-compatible resolution during
initial control preparation. It supersedes only the first counter bullet in
`iteration03-control-oracle-clarifications.md`: known gate/control paths are
classified across methods, rather than only their successful method+path tuple.
The issued iteration03 and other clarifications remain unchanged. This is not
a new corrective return; actual count remains2/5, and all RFs remain open.

- Route a known `/controls/ack` path to its real validator regardless of method;
  a wrong-method control request must produce its intended explicit400.
- Record these requests as control attempts, separately from application attempts.
  A rejected ACK may increment the former while the latter stays unchanged.
- Exclude only exact known GET page/static/favicon tuples otherwise. Unknown
  nonstatic paths and wrong methods on real application paths remain conservatively
  visible as application attempts; do not narrow counting to one app prefix.
- Counter observation must not choose dispatch or replace method/body/query/header
  validation. The exact per-case protocol negatives retain their own expected
  counter effects and actual response predicates.

CC retains this resolution in changed-input intake before the first residual
freeze. No accepted finite/source runtime bytes change. All fixture/protocol/
validator/JSON/command logic remains surface Lykn; no Python execution, handwritten
JS/Node/Ruby/Fennel/shell program, fake transport or second implementation is
authorized. Root alone operates IAB; no publication or integration authority.
