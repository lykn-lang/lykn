# Initial feasibility inventory

Original shared-chat exploratory proof. Source release/0.6.x
44630d6c93f9e0a162894435f075a72b386a495e, Deno 2.9.6. A temporary
Lykn macro read-file parsed literal keyword options and emitted a
direct Deno read, adding await for :mode :async. Actual native
and public emitted text-sync, text-awaited and byte-sync output
agreed except a trailing newline; both executed the file returning
three equal JSON text strings and byte count 8. A separate byte-async
and explicitly async typed-function case passed on both, with one
printed path evaluation. Both engines rejected duplicate, missing,
invalid, dynamic mode and unknown keyword cases. Defaults in this
proof were text and awaited async, provisional.

The tiny echo control isolates native/public import differences:

| Module declaration / binding | Native | Public |
| --- | --- | --- |
| Bare macro, direct | emits console.log(41) | not exported |
| Bare macro, alias fs:echo | alias not found | not exported |
| Explicit export, direct | macro not found | emits console.log(41) |
| Explicit export, alias fs:echo | alias not found | emits console.log(41) |

Native fixed-name qualified bare macro worked for the fs proof;
public used explicit export with aliased name. The probe also
observed await emitted inside a non-async typed function (direct
and macro-produced); native check exited 0 and the emitted module
failed Deno syntax parsing. Public emitted the same invalid form.
No production fix was made. A generic named macro built an obj
argument and called a typed destructured function: both engines
produced the expected default and explicit port values.
One attempted local inline macro body with kernel forms failed
with kernel is not defined; imported versions worked. Treat as
an exploratory finding to inspect if relevant, separate from
the isolated import reproduction.

An early scratch runtime launch with a copied workspace lock
printed npm registry download notices. Final executions used
Deno --no-config --no-lock --cached-only --no-prompt and narrow
individual input grants. No new package dependency was authored.

The retained archive contains exact initial probe sources, direct
emitted outputs and rejected diagnostics, without compiler/dependency
cache bodies. It is research evidence at the stated pin. New source
work starts from fresh prospectively specified controls.

Archive SHA-256: `a9d6b724051352a074bfcd8b8d92514d085861f3d1f342c67b6ca8ce51faed33`.
