# CDC retrospective for scoped let await

The independent acceptance covers exact task tip `4be6c3ee` and
both implementation commits since `be18fd34`. The full
independent review, raw outputs and prospective oracle history
are included in the [closing report](closing-report.md).

The earlier S27 probe called a typed-tail scoped-let invalid
authoring after public emitted a statement-only diagnostic.
Re-reading the Arc07 contract and reproducing checked value
tails in both compilers established that this Source is valid.
S28 corrects the compiler classification and preserves the
earlier diagnostic and its historical interpretation.

The original repair reused the language's lexical completion
and boxed async value machinery. The exact source replays
exposed three additional real expression slots, and independent
preparation found the validator's raw-kernel child-role treatment
of a scoped let. The follow-up corrections were bounded to
the statement/value and declaration distinctions already
required by the slice. Positive scoped-let and negative raw
declaration controls prevent the previous diagnostic from being
silently changed into invalid emitted JavaScript.

The separate reference and scoped-let microtask probes agree
at `[[1,1],2]`. This discriminates an unnecessary inner async
carrier in the measured path. The deferred callback and Promise
tail controls demonstrate that evaluating the body can preserve
function construction timing and the original Promise object.
The independent release comparator also established current
explicit early returns bypass the generated postcondition while
implicit returns perform it, so the scoped-let oracle retained
that observed existing behavior. Both versions of the oracle
and the comparison remain in the packet.

The first producer canonical invocation failed on a wrapper
constructor lint rule, corrected using Date with the same
argument value. The subsequent full candidate passed before the
raw-tail negative correction. Independent validation at the
final pin passed without candidate semantic failures. Separate
locked writer preparation was reused for the additional KJSON
test; the two fresh DENO_DIR receipts preserve the original
generator and new scoped-let populations.

A practical follow-through for later compiler slices is to
include a real negative for the alternate semantic role when a
surface form shares a head with a kernel declaration. The
frozen Source, actual module-load outcomes and exact value
oracle were the discriminators here. No broader methodology
change is proposed.
