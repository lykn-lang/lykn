# S05 correction 02 — Protect the added retry outputs

The full pre-commit check failed only in the existing saved-composition
regression at `test/forms/parametric-callables.test.js` lines 444–465,
1,994/1,995. The implementation deliberately extended the 19 calls.
The handoff and first test scope missed the exact expected call list.
See the lead's `before-test-update/check.log` and independent source trace.

Same pins, CC and CDC as [initial assignment](cc-prompt.md). The lead
adds the existing product test to authorized scope. CC may append only
the following four expected log tuples at the end of that one assertion.
Keep exact equality, both compiler routes and all original expectations.
No source, guide, other test or Book changes. Review the actual outputs
before editing. Preserve the pre-fix result and give the lead a freeze
signal immediately upon editing. Run the targeted product test using
the repository Deno config, then CDC independently repeats and checks
the exact diff. Lead reruns full gates. Record verification addendum.
No commits or external actions by CC/CDC.

- Original error identity must be true.
- The retry results must contain Ok:0 and Err:at most 10 retries.
- Expect parse,parse,validate,parse,validate, with no check after the first failure.
- Labels must include retries:0:false and retries:3:true.

Load applicable JS/Deno and testing guidance. The change is existing
product test data only. No Python execution is permitted. No new helpers
in JavaScript, Ruby, Fennel or shell. Use Surface Lykn for any new tooling.
Keep S04 and S05 observations intact. Return the exact diff and outcomes.
