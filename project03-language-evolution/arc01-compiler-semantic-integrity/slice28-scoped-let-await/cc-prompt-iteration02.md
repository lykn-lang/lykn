# Distinguish explicit kernel let as a statement

Independent release preparation retained the exact invalid Source
`(func raw-tail :args () :returns :number :body (kernel:let value 3))`
under `target/s28-cdc/preparatory/raw-tail-negative-baseline/`. At
released `be18fd34`, both checked/stripped native and native KJSON
reject this statement as a value. Public and browser compile to
invalid JavaScript and fail module load. This is the direct
countercontrol for S28's scoped-let value classification.

After current canonical validation of `ad609a62` completes,
Luna may take a narrow source lease to recognize the semantic
explicit `kernel:let` head as statement-only in the already
changed `isStatementOnlyForm`. Keep the scoped Source value case
and raw/escaped statement behavior. Add the exact public/browser
negative diagnostic and mirror production helper bytes.
Do not change other escaped statement classes. Preserve the
first candidate and canonical receipt, then run focused and
canonical gates and return source/command leases for exact
independent validation. Existing native and public fixture values
and release-based prospective controls remain required.
