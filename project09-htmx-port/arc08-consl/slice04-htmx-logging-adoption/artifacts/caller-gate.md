# Slice04 caller prerequisite inspection

2026-12-14 read-only inspection by the assigned distinct Luna6/high reviewer
`/root/consl_cdc/consl_reviewer`, reconciled by Sol6.1/high CDC. This is a
prerequisite finding, not implementation acceptance or a waived arc criterion.

Exact committed port pin:
`1539449b40084f9973a742a71a456ed20d790a6a` on the active Arc03 task branch.
The working tree had active modifications to examples/htmx/arc03-dom/observer.lykn,
server.lykn and lib/htmx/runtime.lykn. Reviewer used git show/git grep at the
commit object only and did not inspect or borrow those edits. CDC subsequently
read the same exact committed module and full runtime.

Observed source:

- lib/htmx/mod.lykn:1–4 imports/exports version, config, process and default htmx.
- lib/htmx/runtime.lykn:824 constructs htmx with version/config/process only;
  line826 exports those names.
- browser.lykn:1–10 re-exports that API and assigns it to globalThis.htmx.
- runtime.lykn:449–456 dispatches htmx:targetError; 588–621 dispatches
  htmx:responseError. Neither route calls native console.error.
- Commit-qualified searches of lib/htmx, examples/htmx and test/htmx found no
  logAll, logNone, htmx.logger/custom logger, console.log or console.error caller.

The same logging symbols are absent at clean release commits bed5ac78 and
904b13a5. Upstream provenance remains htmx2.0.11 commit
fa978b24e75fb03c137bf2cdae4fef0e711cf8a1; that reference supplies the required
contract but does not implement it in the port. Arc08's existing CL-05 says an
approved caller is required. Arc03's current Slice09 plan owns the future public
API/extension/logging increment; Slice02 is active and Slice09 is not issued.

Conclusion: no accepted caller currently enables Slice04's named parity and
delivery proof. Keep its three rows and Arc08 CL-04/05 open. Re-enter on an
accepted Arc03 logging revision with explicit composition authority. Do not
substitute a handwritten demonstration/logger or weaken formal arc acceptance.
The independent Slice05 docs rollout continues on its own clean pins.

## Refreshed accepted caller check during Slice05

CDC rechecked the live Arc03 plan after Slice02 closed. Its newly accepted pin
is `388ce36794c6cf5127f8db61d6faa3ad1a717d96`; Slice03 configuration/startup is
active and public logging still belongs to future Slice09. The live task branch
already contains later configuration work, so it was not used as accepted input.
Read-only commit-qualified `git show` of mod.lykn and `git grep` across lib/htmx,
examples/htmx and test/htmx confirm the accepted barrel still exports only
version/config/process/htmx. runtime.lykn:1029 constructs only those three public
members and line1031 exports them. The accepted tree has no logAll/logNone,
logger or console caller in that scoped search. The original finding above is
retained at its actual pin; this refresh independently confirms the same missing
prerequisite at the later accepted revision. No dirty source was borrowed, no
new implementation was assigned, and Slice04/arc rows remain open.

## Final refresh after accepted Arc03 configuration slice

Arc03 Slice03 subsequently closed at exact accepted
`57b91ad06525380c4a8bb2a841a5bc4360663f16`. CDC used commit-qualified show/
grep and read the whole get-meta-config function: runtime.lykn:1184 NOW calls
native console:error on a real JSON parse exception. Root independently read
that exact caller and public object. The earlier no-error-caller findings above
remain historical observations of their earlier pins, not current assertions.

The public htmx object at1215 still exposes only version/config/process, with
exports at1217. Accepted logAll/logNone/custom logger/event logging APIs remain
absent. The one meta-error caller is real partial substrate, but does not meet
the existing required transition/argument/order/upstream/composition contract.
Root expressly directed no unilateral Slice04 split/replan/composition into the
active Arc03 work: close verified Slice05 only and keep this precise full public
logging prerequisite open for future Arc03 Slice09. No fake caller or source
adoption is claimed; no extra user permission question is needed for optional
partial work this turn.
