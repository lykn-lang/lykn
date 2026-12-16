# HF-02 iteration01 native in-app browser receipt

Observed by the browser operator, 2026-12-16 America/Chicago. Evidence is
from the actual ChatGPT in-app browser and the real loopback Lykn fixture.

- Served candidate: `native-served-freeze-manifest.sha256`,
  SHA-256 `c10edcdbd0881eab87392867ee9e5512bde9f8a9fe238498984bd610931c4266`
  (31 entries), as supplied by the coordinating context before navigation.
- Fixture tab: in-app scratch tab 105, `http://127.0.0.1:8115/`, title
  `Lykn native interop`. The page reported `visibilityState=visible` and
  user agent `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36`.
  The original user tab was untouched.
- One action: clicked **Run references and mutation** once. The button
  received focus. The accessibility tree and subsequent DOM snapshot
  showed no rendered trace. The other three buttons were not clicked,
  and the failed tab was not refreshed or retried.
- Actual browser console error at `2026-12-16T15:53:37.547Z`:

```text
TypeError: "references" is not a function
    at http://127.0.0.1:8115/interop/native-interop.js:137:39
```

- The read-only server receipt at `http://127.0.0.1:8115/interop/receipts`
  showed literal `{}` in a separate in-app scratch tab 106.

Disposition: the page loaded, but script initialization threw before the
first control could run its specimen. No reference mutation, callback,
pending-fetch abort, or UTF-8 stream result is claimed for this candidate.
The served browser error and empty server receipt are the observations.
