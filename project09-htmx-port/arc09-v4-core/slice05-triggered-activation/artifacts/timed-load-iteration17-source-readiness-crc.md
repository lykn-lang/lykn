# S05 iteration17 source/emission CRC

Status: frozen two-file candidate reviewed, but not ready for native release.
The findings below are source/emission defects or proof gaps in this exact
candidate. No source fix, browser action, HTTP guard, server launch, test,
helper, or product execution was performed by this CRC.

## Exact source and output binding

- Assigned source HEAD: `c314f912df9847591bae2274f95727bbe48dbd3a`.
- Parent: `3c1bd9c1d904c55d940bf955ea144652cb0ca9f4`.
- Tree: `92c1b5f3ba82c95ae25409dac946d3253f3526bc`.
- Source tree was clean at review; commit changes exactly the authorized
  `trigger-timed-host.lykn` and `trigger-timed-prelude.lykn` paths.
- Host source SHA-256:
  `928e66e44548ad215e63419cc61c23a647f05a91eb33c7d445c6a39b211f2124`.
- Prelude source SHA-256:
  `4894f6f37a1cb175f323876346b16ccf1865fa8a3f3fc786bdc7f7f4af9a1008`.
- Normal emitted host SHA-256:
  `44115462a88a692b4701403ce40762aa1ca90431e0bcb137eae5f2d87104263a`.
- Normal emitted prelude SHA-256:
  `86431cbb075718c9c804919c0f5128c37c958387a08623a7770b145b315f4d51`.
- Exact `HEAD`/tree, commit scope, four hashes and normal outputs were read
  directly in the assigned source worktree.

The frozen root02 served-graph record is at
`/private/tmp/lykn-p09-s05-timed-run02.LWtR5ccZ/served-entry-check/`. Its
recorded server argv/cwd show the isolated copy and exact three mode graphs;
the root manifest is
`/private/tmp/lykn-p09-s05-timed-run02.LWtR5ccZ/root-tree.sha256`, SHA-256
`f943a02ecc0dcb56dd8ffa1111530a63c3692dd5715ae1dc83e52f6212d27953`.
Coordinator reported served Deno check exit 0. This establishes graph
resolution/type checking only, not execution of any case. I did not make an
HTTP request or open a browser.

## Fourteen-row disposition

The complete host and prelude sources, normal host/prelude emissions, unchanged
HTML, entries, server/protocol and existing 14-row contract were compared.
Rows remain the same fourteen authored programs and 29 accepted apps per mode.

| Rows | Disposition in this candidate |
|---|---|
| delay-reset, throttle-tail, throttle-submit | Per-row exact context/event map now binds accepted contexts to named stimuli; statement guest diagnostics are checked separately. Their app/tag counts, phase and finalization paths remain coherent. |
| cross-default, cross-replace | First S is now awaited through actual arrival and after-request settlement before Q2200, and R remains second. The actual S request signal's un-aborted state is not recorded or asserted at any phase, although the contract requires it. |
| cross-filter, hx-on-independent | Exact request event references are now mapped. The filtered submit and independent same-form keyup remain separate. No new source-contract mismatch found. |
| every-preserves-delay | Actual direct every Event and input Event are distinctly mapped; generation cleanup remains after the proof. No new mismatch found. |
| poll-adjacent-direct | Direct every/config/app paired quiet checks now exist for detached, same-node reinserted-without-process, and final retirement windows. Gate is reopened for the no-process same-node window. |
| poll-spaced-force | Gate-off calibration is 800 ms with ≥3 ticks; force/retirement then uses a 750 ms direct every/config/app quiet check before click, and a final 750 ms check after retired generation. |
| poll-swap | Waits for actual arrival, after-request, finally and swap before checking 750 ms old-poller direct every/config/app quietness; replacement click remains separate. |
| startup-load | Narrow two-context validation now snapshots actual load Event type and target/currentTarget null values at first config, requires distinct ctx-keyed events and excludes the third guest event. |
| pending-force | New-P identity and cleanup/raw/power instrumentation were added, but force assertions deterministically reject correct reinitialization; see below. |
| pending-cleanup | Per-input timer-arm stamps and exact pair checks were added, but detached-node lookup deterministically loses expected identities; see below. |

## Confirmed blockers and evidence gaps

### Pending-force rejects a correct forced reinitialization

At host source lines 548–558, `htmx.process(owner,true)` returns after upstream
cleans and synchronously reinitializes the connected powered descendants. The
code then first asserts both form and statement are unpowered at lines 550–552,
and immediately requires those same nodes to be powered with new raw objects
at lines 554–558. The first assertion is false for correct behavior. Cleanup
state belongs in the captured `after:cleanup` and pre-init observations; after
`process` returns, new raw objects and powered markers should exist on the
same form/statement nodes.

### Raw absence is compared to null, but upstream deletion yields undefined

`timed-node-raw` at source lines 144–148 emits `node ? node._htmx : null`.
Deleting an own `_htmx` property yields JavaScript `undefined`, not null. The
force boundary at source lines 181/186 and normal emitted lines 250/256 tests
`item.raw === null`, so a real deletion observation cannot pass. Preserve raw
semantics: observe `Object.hasOwn(node, "_htmx") === false` and the actual
`undefined` value at the deletion boundary; do not normalize property
absence into null. Then require a distinct new raw object and marker after
reinitialization returns.

### Force boundary records are not scoped to the force generation

`verify-force-reinit-boundary` scans the entire `state.reinitBefore` history
and sets booleans for any matching form/statement event. It does not require
the matching observations to follow this force cleanup pair. In modes where
initial body processing was observed after host listeners installed, an
initial `before:init`/`before:on:init` can satisfy the booleans. Bind the
indices/timestamps to the actual `process(owner,true)` generation after the
matching cleanup, then verify old-property absence before reinit and new raw/
power after return. Keep the actual `tt-force-owner` wrapper structural and
unpowered; only form and statement are expected powered descendants.

### Pending-cleanup looks up detached nodes after the swap

`verify-cleanup-pairs` at source line 163 obtains each expected node with
`document.getElementById`. It is called at line 614 after the real region swap
has detached parent/form/statement. The lookup then returns null, so the
captured event targets cannot match, and the null-node arm-stamp lookup cannot
recover the original timer baseline. Retain each independently expected exact
node by ID while connected, before removal/arming, and compare cleanup records
against that retained map. Using each observed cleanup target as its own
expectation would weaken the identity check.

### Cross rows still omit submit-signal state

The `run-cross` path now settles S and preserves S/R ordering but the complete
host and prelude contain no `.signal.aborted` observation/assertion. Pin the
actual submit S context's `request.signal`, verify identity and un-aborted
state through the relevant request phases/finally, and preserve the later R
context separately. Ordering alone does not prove the signal stayed
un-aborted.

## Gate and retained-input limits

Author return `/private/tmp/lykn-p09-s05-timed-cc17/author-return.md` SHA-256
`1d4c7baecfa582077d3406ffdaedee004e9164d98cefe97cd51ac69fae1d6025` reports
focused source check/lint, normal build, emitted Deno check/lint all exit 0.
Earlier parser failures and the first build's sandbox EPERM are retained in
its gate folder; the identical narrow escalated build succeeded. No native
case was run by the author before this CRC disposition.

The final-HTML backend retry receipt remains applicable only to its exact
server/protocol/HTML/reader inputs. Its SHA is
`f5ea04af049c66d01a1b1a03acc62159977251c94990e13694ff469e16a4aea7`. The
current proposed host/prelude correction leaves those inputs unchanged, but
the new source blockers above prevent native release. No source changes or
extra correction are authorized by this CRC.
