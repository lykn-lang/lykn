# LS-04 independent review and evidence

Status active; not accepted. Start is clean 4d6dcb27 on callbacks after release
integration and all six hosted CI jobs green on that exact SHA (run 51529414370).
Same Sol 6.1 High CDC and Luna 6 High CC. The [assignment](../cc-prompt-ls04.md)
and plan were written before CC resumed. LS-01 through LS-03 remain met;
LS-05 ordinary result propagation and LS-06 teaching remain open.

## Independent baseline

The native ordinary-body visitor replaces local bind facts with any; Public
activation recognizes top-level exact annotations, and its local binder
normalizes generic-owner annotations only. These are causal hypotheses, not
permission for another checker. Native check_initializer also writes Function
facts into function_slots whenever checking_callable is false: locals must not
populate a module catalog by spelling. This risk was sent to CC with controls
for same-spelled locals in different functions and a shadowing parameter.

CDC authored a Lykn observer and three fixtures under
`target/p21-cdc/s02b-ls04`. On accepted CLI `14b964ff`, a local exact slot
aliased as again accepts `(if false (again "tea"))` and prints 42. The skipped
bad argument should reject. Baseline JSON/log retain 24 observations (three
fixtures, standalone/generic neighbour, four routes). Public/browser currently
reject the form as binding arity, not incompatible call. Same-spelled local
slots in separate functions print `42 tea` natively and reject the form on JS.

The parameter-shadow fixture uses a precise ordinary function formal. Native
prints tea; Public/browser already reject it at parseAppliedFunction with
`callable parameter needs a generic owner application`. This separate precise
formal support is not silently added to LS-04; use a broad function/any formal
to test masking without a new ordinary-signature feature. Native shadow and
observer unused-binding warnings remain in logs.

Lead's separate baseline contains 320 observations in local.log and
local-scope.log, sources under target/p21-lead/local{,-scope}-inputs.
Quote exclusions: live quote is not a working runtime call, and quoted-data
dead nested declarations already produce invalid native JS. Dead quoted-use
can test pass-through/activation without repairing unrelated emission syntax.

## Early browser cost witness

CC reported its first meaningful local-classification/inference/lowering trial
before activation expansion: source/mirror SHA-256
`46891455c1d1c49ce0bb6c1e05c3a39d345e49de11f8b0a3a167746affcfa798`;
full package mirror comparison clean. Pinned DD-37: 843,668 raw / 389,363
minified / 114,900 gzip, exit 2. This is 214 bytes above baseline and 212 over
the unchanged 114,688 cap. This is CC measurement, not yet independently
reproduced by CDC. Native local-alias wrong-argument red exited 101.

Cost was promptly raised to lead. Bounded sharing continues: one name-node
metadata map, parsed inputs and existing direct local call paths. No broad size
refactor, private writer changes, metric or cap change is assigned. The trial
is not a functional completion or stable acceptance candidate.

CC subsequently reported executable function/do/let activation and inert
quote/bound heads. CDC authorized callbacks package staging via bin/lykn build
only, with mirror refresh/parity first, and notified lead. No native binary
replacement or competing Cargo release build was authorized.

Second CC activation-scanner trial (9aabadd8 before later functional fixes)
measured 845,901 raw / 390,434 minified / 115,202 gzip, exit 2: 514 over cap.
Staged Public/raw browser focused tests passed 12/12 after ordinary bodies used
existing synthetic do sequencing. This remains CC evidence, not CDC acceptance.

CDC reviewed the existing binding walk: it already owns lexical head resolution,
quote/quasiquote executable regions and declaration order. Its let/group slot
helpers currently recognize keyword annotations, so observing only walk entry
would still miss exact list annotations. Lead authorized the narrow binding.js
and mirror/test extension, with unchanged public traversal signatures/results
and no observer on arbitrary public options. CC received this before any
binding.js edit. Reserved-name order, input versus afterPass0, strict/kernel,
macro operands and no false activation remain explicit review obligations.

## Functional review, still open

Lead draft replay found four native failures despite Public/browser 188/188:
ordinary nested function parameter masking, grouped finite capture, grouped
bad call and let bad call. Repeated classification was also flagged. Canonical
slot indexing, not a spelling-based checker, is now the corrective boundary.
The lead added role, identity and layout controls, including local generic let,
erased finite evidence and slot reordering. It approves the common slot-finite
fix: Public/browser do-erased now rejects like native. The two module
host-argument call-through-branch cases are explicitly deferred to a distinct
LS-05 assignment; literal-branch inference must remain unchanged.

CDC independently replayed exact staged/source JS a66d2599 and binding baaeea11.
The expanded observer retains 104 observations (native rows use the old CLI
and are not candidate evidence). Its separate Lykn check-public validator
passed **48/48 Public/browser assertions**: six positive and six negative
families, standalone/generic neighbour. Positives include two aliases into
a typed closure (42 g), restored outer slot (42), local specialization (42),
separate same-spelled locals (42 tea), broad parameter masking and nested
function masking (tea). Negatives assert exact incompatible-input, arity,
signature-evidence and finite-callback diagnostics, including an unused closure.
Four precise ordinary-formal route observations retain the separate baseline
rejection and are excluded from the 48 claim.

One positive fixture initially used callable name label at the ordinary tail:
JS printed undefined. CDC confirmed the archived f75 Public compiler does the
same with a plain broad local label lambda, so this is preexisting tail-head
behavior. The original label control and outputs are retained; the acceptance
fixture now uses describe. No compiler repair was requested for it.

The lead's accumulated replay changed known-result gensym4 to gensym2 while
retaining the same runtime rejection. CDC compared fresh-process archived f75
Public and staged Public: isolated known-result output is byte-identical,
both gensym0 (diff exit 0). This supports accumulated prior compilation state,
not different isolated inference; the exact preceding probe is not isolated.
The initial helper's unsupported dynamic-import form produced invalid generated
syntax and missing dependent outputs; static alias imports repaired the helper.
No product source changed. Helper files and before/after JS remain in scratch.

CC reported a functional proposal with 78 native tests / 44 focused JS tests,
mirror parity, formatted Rust and clean diff. Its size was 843,202 raw /
389,119 minified / 114,941 gzip, exit 2 (253 over cap). Source identities:
expander a66d2599, binding baaeea11, Rust 3c2c421f. Lead confirmed 3c2c differs
from its 2b23b4b1 snapshot only in test formatting; valid generic-let still
exposed bad native roles. A subsequent fc890a proposal passed 79 module tests
but accepted BindingDef in exact generic context. CDC rejected that proposal
under the lead's explicit source-role directive. The resolver had mislabeled
an initializer as a definition; ast/sexpr.rs states definitions never dispatch.
[Iteration 3](../cc-prompt-iteration03.md) authorizes canonical resolver/binding
slot repair and role/shadow tests, preserving both superseded proposals.

S02d is prepared separately for focused size sharing. It is not issued and no
size edits may begin before the final functional source/binary receipt and
coordinated start. LS-04 remains open; no candidate native acceptance is claimed.
