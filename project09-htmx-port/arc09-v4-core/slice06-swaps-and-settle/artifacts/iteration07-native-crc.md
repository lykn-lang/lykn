# Iteration 07 candidate ESM native CRC

## Bindings and gate evidence

The run is bound to clean commit `bd4b047bd99a03470fd5d33dcb25f428cfaafd31`, tree `b990190d51051763291d39bd6835368ef3a3034c`, and the source/emission pair documented in `independent-source-crc.md`. I independently rechecked all 12 serving inputs and all 19 package entries from the staged root; every manifest entry passes. Make PID36599 exited 0 (1789 passed/0, docs486/0), then dist PID94681 exited 0. Native event records show sequential completion. The five final focused-gate events (lint59589, check18946, build22364, unit7138 2/2, Deno16821) are retained in `final-gates-original-native-events.jsonl`, SHA `4c5b6c1c48d41f12be071ec3bdac25e421cf3dbd0583cdfa469f59173e37974d`; each exited 0 with exact cwd/argv.

Root’s preserved pristine guard shows PID51367 on 127.0.0.1:8280, exact staged cwd and 12-file read argv. Before/after health are byte-identical zero counters/errors; receipts are byte-identical six empty arrays. Root verified the page and nine script assets before IAB release.

## Native cuts

All five original HTTP200 health cuts have attempts equal arrivals, controls equal ACKs equal accepted ACKs, and no server errors:

| Case | Apps | Controls/accepted ACKs | GET seq | Receipt SHA-256 |
| --- | ---: | ---: | ---: | --- |
| text-content | 1/1 | 3/3 | 0 | `3806f638d924d2f7a3c37e9f18855b4b3585e4fd6b67ecf486ae247fdd6c6124` |
| place-before | 2/2 | 6/6 | 1 | `d415e8e01676ec1622730305aaa9cee9037285bc6afd72890a77300c27d710ce` |
| place-prepend | 3/3 | 9/9 | 2 | `aa012450e5d756d313dbaaa7d81852c64d24769ea69713465aeda85cb0da2821` |
| place-append | 4/4 | 12/12 | 3 | `285805e0cad2469972e6db83d302e09b47bbfc90a9d24aa8b217dfa17b4f9d50` |
| place-after | 5/5 | 15/15 | 4 | `e31c92ae25b7889d7205dda13f79425fab4129251a26c23d97e31053a7327516` |

Each fresh document added one correctly named `/response/<case>?runId=response-candidate-esm` GET with empty body, null Content-Type, `Accept:text/html`, HX request/partial, expected source/target and packet nonce; it added three accepted matching ACKs in after-request/finally/restored order at 0/1/2. The case primaries and cumulative receipts preserve prior nonce records through the five cutoffs. I checked the named new routes, source/target selectors, accepted ACKs and cumulative counts directly; no separate prefix-checking program was run.

The original MCP wrappers rehash as follows: text-content 69,180 B SHA `3719e51131d20bf74c92c219fdb408e3180bc83d3317cf95e7e26194962da09e`; before 66,586 B `821af0d339fdd4743b5124b721bd6dbffd701c487d0c7f38955fa82774778e61`; prepend 66,586 B `c08129b2c48ea8d2c94ce795cc0f0f7ff76f075a60e20539cfcc3d792f5245f7`; append 66,579 B `44a8cc2bd21dc3d90fad3494c18cec33393064b39bb3db01fb980889dfa61f1f`; after 66,579 B `22bdea2c83fa7fe61c53ae3dab34e8238c60fd656952221a366b33b920e295b2`. They are original wrapped MCP results, not standalone trace exports. Root’s primaries report 41 rendered records for text-content and 39 per placement; each wrapper has one final-request record.

The observed DOM and lifecycle outcomes match the packet: text-content has literal `<b>text-body</b>`, zero target element children/no live result ID, cleanup of the old powered child and the incoming span retained in its disconnected fragment. Placement orders are correct; the incoming span is connected and the original powered child/raw/listener remains. All five have source-button aggregate hooks, target settle hooks with zero CSS tasks, prescribed cleanup/custom counts, exact 200/swapped body, held/restored button and indicator, and clean nine-script console. Candidate’s click observer reported `disabled:true` while pre-action DOM was enabled; no strict observer-order equality with upstream is claimed.

Receiver handback evidence records PID51367/session67150 retired with session exit 130, no listener, and unchanged stage hashes. This accepts five candidate ESM witnesses only: no timing or strict startup-equality claim, and all eight S06 RF rows remain OPEN.
