# Slice05 iteration08: first independent source correction

The assigned distinct Luna6/high reviewer reproduced two missed compatible
same-path groups at candidate `75665098d01e55be2446fd36d5ff35107809cecc`, tree
`47865b1d9c70d8ca5cc02bbd7a5a61721a7164c8`, parent946f61ab. This is corrective
review cycle ONE of the existing maximum five. Earlier numbered prompts were
input/user/staffing refinements, not failed final reviews. Source acceptance is
withheld for CD-02; Book and the other still-open rows continue independently.

## Exact repair

Main CC owns ONLY these two language guide changes on the existing source
branch; all 17 human-reviewed layout files, package runtime/config/tests and
other source inputs remain unchanged. You are not alone; preserve others' work.

1. `docs/guides/00-lykn-surface-forms.md`, “Putting it together”: after the exact
   fresh `(bind user (obj :name "Duncan" :age 42))`, replace only the adjacent
   user:name/user:age calls with:

   ```lykn
   (consl:log-lines #a(user:name user:age))
   ```

   Both are own scalar data fields on the just-created plain object; no getter,
   effect or failure moves before a prior log. Preserve the later assoc/updated
   log and conj/items log at their original statement boundaries.

2. `docs/guides/06-functions-closures.md`, ID-30 overloaded greet example:

   ```lykn
   (consl:log-lines #a((greet "world") (greet "Howdy" "world")))
   ```

   Both typed clauses are local pure templates with valid literal arguments.
   The actual calls still visibly exercise one-argument and two-argument
   dispatch. Do not use unary `log-lines-with greet` (it would change the arity
   lesson), introduce an adapter, or change greet/type/contract behavior. Update
   “The two calls log” to describe the helper's two output entries accurately.

## Required real proof and preserved evidence

CDC read the exact whole affected fence contexts, the actual baseline fixtures,
and the review disposition; root endorsed these precise shapes. Required reads
are this prompt, the two actual current sections, and existing slice plan/ledger/
AGENTS/domain guidance to the extent not reliably retained after compaction.
Record readback and correction in existing reproduction.md. No new source
discovery or API design is needed; this recipe implements the original helper
rule and preserves the actual native oracle.

Re-extract the TWO corrected full fences as real external staged-package CLI
consumers and compare native stdout/exits against canonical original before
fixtures in artifacts/root-preflight/source-paired:

- `docs_guides_00-lykn-surface-forms_md_block_54`: Duncan,42,43,native array.
- `docs_guides_06-functions-closures_md_block_38`: Hello world / Howdy world.

Use exact fixture bytes as oracle, not the abbreviated descriptions above. Root's
earlier33 native before/after successes belong to candidate75665098; retain31
unaffected cases by source/package identity and replace these two after receipts.
The assigned reviewer decides evidence retention. Run focused guide gates, commit
only the two named paths with normal hooks/physical trailers and a real message
file, then run required canonical make check on the exact corrected candidate.
Do not rerun the documentation gate after make check unless a new defect requires
diagnosis. Independent reviewer must inspect the precise correction, replay its
affected behavior, confirm unchanged source/17 layouts/package bytes and decide
whether the earlier full gate remains applicable or requires its exact replay.
No early source acceptance, whole-S05 close or Book acceptance is implied.

All helper/orchestration/validator/evidence/JSON/command logic stays Lykn. No
Python execution or authored JS/Node/Ruby/etc; shell only direct invocation and
simple lifecycle. No mocks/fake logger/CLI/services/harness or second repo
behavior implementation. No Git identity/config changes, contributor fetch,
rebase, merge, cherry-pick, push or release. Root alone owns any approved later
language promotion; no Book integration authority exists. Book authoring may
continue during source gate processes under the existing ownership contract.
