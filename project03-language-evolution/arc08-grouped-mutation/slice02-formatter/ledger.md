# Grouped mutation formatter acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MF-01 | Both grouped forms have legible compact and wrapped layouts | Run real formatter on reviewed default and narrow goldens, including callbacks, comments and extra updater arguments. | serious | GM-03 | done | [Independent review](crc-verification.md) | Compare written and preview output, width and continuation alignment. |
| MF-02 | Formatting preserves program meaning and stable source | Check mode exits, repeated byte-stable writes, comment and token preservation, and real candidate compiler outputs/behavior before and after. | correctness-grade | GM-03 | done | [Independent review](crc-verification.md) | Run existing relevant formatter tests and preserve previous goldens. |
