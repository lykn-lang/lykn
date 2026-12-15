# S11 timed and viewport reproduction record

**State: incomplete; no TT row is closed.** This record separates source assertions, actual observations, adaptations and unobserved behavior. The current source candidate is clean at `b1e5f50a2c79ecb6c781f4e36a0ddd88be6aa929`, branch `codex/project09-arc03-core-parity-timed-verified`, in `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core`. Only the six authorized Lykn fixture files differ across the final IO packet; product runtime and README inputs remain those of c9. No source edits or retries followed the final IO run.

## Pinned inputs and real substrate

- Source assertions are the 23 records in [source-assertion-map.md](source-assertion-map.md), read against actual upstream checkout commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; the Arc01 index SHA256 is `1dc22c7a7e8592ee31443edcc953de62e50f1e152aea62b40a9d8e56b7db8e0a`.
- The actual compiler was `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn`, SHA256 `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`. Deno was `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, version 2.9.6, SHA256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. The real esbuild cache was used. Upstream minified browser asset SHA256: `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
- Product package evidence is independently retained from c9: real build/dist, generated-manifest consumer and no-import control passed; staged runtime SHA256 `573a334699f0b3566af55578033e36a62596999d617f1b533d160ac4260b8f86`; actual adapter IIFE SHA256 `75ca7658821f3d83da0f4319431f43be79ed2fd33ffd3be90e1ab00bb1226c60`. Native dist stages the repository-root README; that staged file is distinct from the edited `lib/htmx/README.md`.
- Root's exact final-candidate stock gates on b1e both exited 0: standalone `make test-suite` started with generated dist absent (1,662 tests, 76 steps); canonical `make check` reported the same plus 482 documentation cases, build and lint. Logs: `/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-b1e5-no-dist-test-suite.log` and `/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-b1e5-make-check.log`. These gates do not prove the failed threshold discriminator or replace browser/package evidence.
- All authored fixture, observer, runner, and evidence logic is Lykn. No Python execution, hand-written JS harness, mocked service/timer/observer, generated-output repair, or alternate behavior engine was used. The browser actions and native IntersectionObserver were real; synthetic revealed events are called out below.

## Source assertion walk

The following is the complete 23-declaration denominator. “Observed” describes the bounded batches, not a row-closure decision. API/event helper method assertions retain their S09 owner when the fixture used the documented native adaptation.

| Upstream declaration | Actual evidence and remaining boundary |
| --- | --- |
| 245 | Real polling returned 200 five times then 286. The later lifecycle packet observed accepted beforeSwap/cancellation state, a real no-swap286 control, and tick/request completion boundaries. For accepted 286, post-boundary phase arrays were empty in all three modes. Separately, the veto control's fourth in-flight XHR was ESM/classic, sent before cleanup and completed afterward; upstream had three sends/completions before cleanup. Queued-request composition remains S06. |
| 271 | Initial load produced Requests: 1; a later click produced Requests: 2. Initial and intermediate DOM stages were reconciled. |
| 466 | False global-filter owner stayed unchanged with no request; the ordinary 5ms sibling received Called! with a real response. Private filter Event and absent request triggeringEvent were distinguished. |
| 770 | Same-task four-click throttle burst produced Requests: 1. After 50ms, a same-task follow-up pair produced one leading request and the final DOM was Requests: 2. |
| 808 | Four response-separated zero-throttle clicks produced Requests: 1→2→3→4. |
| 839 | Same-task delay burst remained empty immediately; delayed response and a later click were observed in separate phases. |
| 874 | Four response-separated zero-delay clicks produced Requests: 1→2→3→4. |
| 996 | Actual load[true] preserved Load Me! before response and swapped to Loaded!. |
| 1004 | Actual load[false] preserved Load Me! and had zero receiver requests. |
| 1012 | Two initially empty owners received separate bubbling, untrusted CustomEvent('revealed') dispatches and their source-specific test 1 / test 2 responses. This is a native-event adaptation; public htmx.trigger remains S09. |
| 1026 | Real viewport scroll moved the subject from offscreen into the viewport and produced test. Separate same-byte timing receipt measured afterProcess→afterSwap upper bounds 196/197.3/195.4ms (upstream/ESM/classic), within 250ms. |
| 1042 | Actual native IntersectionObserver adaptation produced test in upstream. Chrome was not HeadlessChrome, so the original conditional was false; no UA spoof was used. Candidate modes were not run for IO. |
| 1059 | A real unprocessed node revealed after watcher setup and was then processed; actual test response followed. The private initHash deletion and original timer scaffolding remain method-specific S09 boundaries. |
| 1080 | Synchronous initial foo and fixed-visible reveal were observed, followed by exact test 1. |
| 1088 | Initial foo, reveal Requests: 1, then a distinct click Requests: 2 were observed. |
| 1103 | Visible revealedToTheWorld produced no config/request and left foo unchanged. |
| 1144 | Real click emitted naked htmx:trigger without business request; foo→bar behavior observed. Same-byte timing receipt measured click→trigger 11.8/12.8/11.0ms, within 50ms. Original htmx.on/off method calls remain S09. |
| 1161 | Same inserted child was Response at afterSwap, then Done at bubbling delayed trigger; the actual child identity was retained. |
| 1240 | Original valid-but-unmatched root:{form input} produced no syntax error/request and remained Not Called. Separate positive root geometry control was exercised. |
| 1256 | Original threshold:0.5 parsed without syntax error. The additional full→quarter still-intersecting discriminator did not meet its frozen oracle; see IO finding below. |
| 1272 | Literal intersect invalid:0.5 produced three real syntax events; source was absent/undefined, which satisfies the original strict source !== null assertion. No requests followed. Do not strengthen this to require source presence or a particular error count. |
| 1343 | Exact trailing-space load , click consume case produced initial Requests: 0, then 1, then 2. |
| 1358 | Real timeout field was defined before trigger removal and undefined after process; target remained Not Called during the fixture's 50ms observation. The original test's 30ms wait remains a separate source condition. |

### Cross-slice assertions

- API423 executed actual process re-init after hx-swap changed from beforeend to afterbegin. The retained text was test and no second load occurred.
- Wildcard136/143 original handler text sets foo = true; the actual request POST bodies were empty. Wildcard143's actual request triggeringEvent was revealed. Load/poll request triggeringEvent remained undefined; that is distinct from the real private filter Event.
- S03 selected ordinary/wildcard regression retention, c9 consumer/no-import/package checks and the genuine classic IIFE are retained as prior evidence with their exact product-input applicability. They are not an S11 package containing the fixtures.
- Direct htmx.trigger, htmx.on/off, private makeEvent/initHash, and general queued-work behavior remain named S09/S06 method or composition owners where not directly executed.

## Batch history, repairs and browser receipts

The accepted predecessor was S04 at b9f0b7187d812823d6b4158810633f4ebb7a9851 with independent review a0d354cf. Product timed implementation/documentation landed at c9ccdb5168e410aa0fbfa2757dfa6dae1dc451fc.

The S11 fixture history is retained, not rewritten: 0ef06fbe initial timed fixture; its spaced filter literals were corrected in 56b6e4fb to exact load[true]/load[false]; 56b6e4fb's generated RSIF failure was corrected in 111b5078 with branch-local statement ifs; c8d14989 performed metadata-only recovery with exact tree equality to e81 on the conforming branch; 0d737608 added revealed witnesses; c3141888 corrected real scroll geometry setup; efe20488 removed one duplicate trace binding after a complete ESM graph failure; f7978e78 added native IO; b1e5f50a changed a numeric array length member from call form to property form. The recovered active ancestry uses contiguous Codex/Billo AI trailers; some preserved older refs have malformed trailer spacing. No generated JavaScript was edited.

Earlier diagnostics remain preserved: cached/locked graph attempts were inapplicable; 56b6 exposed the source filter whitespace mismatch before native use; 111b exposed RSIF generated syntax; c314's initial classic route returned 500 because the real IIFE was not staged, then ESM exposed duplicate const trace. The corrected source and complete concrete-reload HTTP graphs were checked before each native handoff. Lifecycle e81 graph/full package gates and first revealed efe complete graphs were verified against current served files. The b1e final source passed its complete real ESM five-module, global three-module and observer one-module graphs; no runner/cases externalization. Current served runner SHA256 was `5126202627b2cd7753936c0221dc2547efa95c0885557e8f97c21df0e7e12429`; observer `f736a4f0ce063347db944e4e53d44962b07ff19d22ef71169885a02ef9dbd1e2`. Linked graph hashes: ESM `265805f1aba4ea2ad9474c7eacbb51b26b6fc57f4473585c64df84c9f2b73e3f`, global `c15007936acd31e5c5c504c521e3f86bedcaa60b15b1fefc5bee861540ce63cc`, observer `b9ddff3a1f3c5f9463f06579eb02b32997fa1ef83b9b372313a9a31e7e4cdb85`.

Lifecycle browser packet e81 passed 10/10 in upstream, ESM and classic, with identical vectors. Root reconciled all93 keys and actual config→XHR→response ownership. For accepted 286, post-boundary config, send, late-completion and identified in-flight arrays were empty in all modes. Terminal requests were upstream 21 unfiltered/3 vetoed and ESM/classic 20 unfiltered/4 vetoed. In the veto control, the fourth XHR was ESM/classic: sent before cleanup and completed afterward with no post-cleanup send; upstream had three veto sends/completions before cleanup. The separate native100ms controls were both executed.

Revealed packet efe passed 7/7 in all three modes. The root reconciled all96 terminal keys: 24 real requests total, seven GET plus one empty-body POST per mode, each status200; all other keys were zero. Real scroll cases began at scrollY=0, target top 1064.875, viewport height720, then ended at top699.875/bottom719.875. Two explicit bubbling synthetic revealed events for 1012 are separate from six product-generated events. The timing-only same-byte six-page receipt measured 1144 and 1026 as above; it does not change the S11 source hash or claim method-specific helper execution.

Final IO packet was frozen against b1e5f50a with IDs `s11-b1e5f50a-intersection-{upstream,esm,global}-01`, batch=intersection, one native Run, eight assertions per mode and 36 keys per mode. All 108 keys were empty before navigation. Root ran only upstream, which displayed **7/8**. Four source rows (1042/1240/1256/1272), the nonancestor/default-root pair and threshold-zero control passed. The threshold-0.5 full→quarter discriminator failed: a full intersection caused one request; at the measured 25px overlap and scrollTop295, the expected selected quarter entry was absent from the retained field. The full native half-threshold entry array was not serialized. Therefore native isIntersecting=false versus no callback is **unknown**, not inferred. Upstream had exactly four GET 200 responses (1042, default-root, threshold-0.5, threshold-zero, one each); all other32 upstream keys and all72 unvisited ESM/classic keys were zero. No candidate IO navigation occurred.

The run showed three expected invalid-spec syntax events and no other reported warning/error. Actual syntax detail error/token text was not serialized in this packet. W3C issue 432 and a WPT test provide external corroboration only, not local browser evidence that resolves the missing entry. The sealed primary root receipt is [root-ui-receipts.md](root-ui-receipts.md), SHA256 `a195ede2d27222f6b5a6d44022016a9834777f0cd25585b07b90f416dd3c14e8`; raw packet files are under `/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-b1e5/`.

## Current disposition

The server was stopped after explicit root release; port 8118 was verified free. Source remains clean at b1e5. The five corrective-return cap is 5/5. Root/CDC prepared a proposed narrow request for an additional runner/observer pass with complete raw native entries and no unapproved retry; no iteration04 is issued. An Operator decision is required before any source correction or native rerun. All six ledger rows remain open, the IO native result is partial, and this reproduction is not a slice acceptance or closure attestation.
