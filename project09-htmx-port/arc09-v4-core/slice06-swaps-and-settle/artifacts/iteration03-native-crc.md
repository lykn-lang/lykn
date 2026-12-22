# S06 iteration03 candidate ESM native CRC

This records the one candidate ESM run on the exact reviewed pair and staged root. The original browser event is preserved at `/private/tmp/lykn-p09-s06-cc03/terminal8274/browser-trace-original-mcp-event.jsonl`, SHA `7b125a3439e201cbc6149c4a4e301288ea4abb92458e201316e637cdad04990d`, 67497 bytes. It is the actual full browser tool result, not a reconstructed trace or separate NDJSON. Root's primary is `/private/tmp/lykn-p09-s06-cc03/terminal8274/operator-primary.md`.

Actual terminal HTTP originals:
- Health: 124 B, SHA `c16d9125386ccebc50c4f04499c9996cb2db04aa9a822a9e4f3f79dfc9de7e53`.
- Full receipts: 3975 B, SHA `d043e1218cbfef32f322733b917a3c0141f2b140537b4dbeb0e66d15a2849d03`.

They show one application request/arrival, three controls and acknowledgements, all three accepted, zero server errors. The single GET is `/response/self-outerhtml?runId=response-candidate-esm`; body empty, Content-Type null, Accept text/html, HX-Request true, HX-Request-Type partial, HX source/target both `button#self-outerhtml`, and page URL `http://127.0.0.1:8274/?mode=candidate-esm&runId=response-candidate-esm&nonce=s06candidateself0001`. Three accepted POST ACKs match run/case/nonce, expected stage/header/body and progress 0/1/2.

The browser primary and original trace support the source oracle: one registry click, one helper click, one business click; original button/template absent after the response; expected main result inserted between retained siblings; outside text unchanged; same secondary target with expected new secondary result; and ordinary indicator class after restoration. The emitted trace records the two-task vector, both per-task extension settle-hook pairs with empty CSS settle arrays, eight context/request/signal/source-event/target phases, original target retained after source rebind, extension finally seeing the removed original element, and a separate document-targeted DOM finally event. This does not conflate extension hook observations with the document event. The selected page had no browser warnings/errors, response errors or htmx errors.

The candidate-vs-upstream calibration differences are retained: candidate's click observer reports disabled true after config and before request; upstream reports false at those phases. Both pre-click live DOM checks saw enabled, and both oracles saw held then restored resources. Candidate recorded two fewer early body-process rows, six API methods, and `select: null`; no full startup or trace equivalence is claimed. This is one successful candidate ESM case only; other modes and all eight S06 RF rows remain open.

The root-only guard used the exact 12-file closed input subset and the passing 19-file package manifest. The actual receiver PID 94212/session 87884 was returned with session exit 130 after stop; the listener was absent and all 12 input hashes stayed exact. No extra HTTP or browser actions were performed by CRC.
