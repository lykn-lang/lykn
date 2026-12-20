# Actual browser baseline

2026-12-20. Real in-app browser, loopback on port 18342, pinned S01a
browser build served from a three-file directory. The controller is
compiled from browser-check.lykn. Each item calls compile before run.
Labels correspond to the page in source order.

| Program | Before |
| --- | --- |
| Complete | selected 23 |
| Omitted sibling | selected 23 |
| Direct | selected 23 |
| Covered singleton | selected 0 |
| Incomplete singleton | selected 0 |
| Different owner | selected 7 |
| Branches | selected 9 |
| Complete branches | selected 0 |
| Open choice | selected 7 |
| Checked payload access | selected changed |
| Escaped | selected 5 |
| Foreign | runtime match: no matching pattern |
| Explicit fallback | selected 17 |

S06 must reject the omitted sibling, direct partial, incomplete singleton,
wrong owner and partial same-owner choice before executing them. Confirm
unchanged outcomes on the other eight. The payload control reads the
mutated field and does not exercise a typed function boundary.
