# Ordinary upstream ESM startup-only stop

Released local source01b69815a4f0d65630758f0408fbfefb7785fbe9 supplied
host JS d55fd4f42a23c0ae2cbff2f60a4d647c1b2a4f5b53a6eaaa61690de3c7a7248d.
Manifest32 SHA-256 190dec2090db015cd4487e1f06bb2d2fe4b02eb844b25aa1b66ca883c6fae223
and all five live JavaScript bodies matched. The root HTTP guard checked exact
page identity and 0 attempts,0 arrivals,3 control reads,1 registered run.
Original responses are in root-guard.

The first CUA call after inactivity was explicitly unexecuted because its
kernel had reset. I opened the released correct port8160 after reinitializing.
In-app tab304 showed "ready: upstream-esm / 4.0.2" for parser-corpus,
run s05-uesm-o01. Actual bodyProcessSeen was true, meta-character was @,
defaultTimeout was numeric0 and priorGlobalPresent was false. The real
init reported fifteen fields and both parser/onTrigger functions. No
parser, trigger, Validate or other control click occurred.

Exact emitted host record at120–126 constructs an item, appends to the
original records array, then serializes the item. Finalizer at1283–1284
paints PASS then passes that same array inside the item appended to it.
This forms a cycle before JSON.stringify and the fixture cannot validate.
It is a source/emission finding. No browser finalizer exception was
observed and no ordinary case was executed or accepted. No coordinates
were reloaded or replayed.

CDC separately captured passive health0/0/control3/runs1, exact parser
view with no holds/timers/errors and global empty app arrays before
retiring owned PID93224/session81867. The receipts include their own control
GETs. Both startup and the stopped attempt remain provenance for the clean
new-root recovery.
