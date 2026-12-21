# Iteration 20 candidate ESM native reconciliation

## Scope and retained records

Reviewed the stable originals in `/private/tmp/lykn-p09-s05-timed-run05.uI9CG9hO/candidate-esm/` against `/private/tmp/s05-timed20-ce-native-primary.md` (SHA-256 `fff1081beef782042d8e82d186b5ae6ed36a34c27186c2eb2c866e6134d8a3cb`). This is the `candidate-esm` mode only. It does not establish the other three modes or the whole S05 family.

The primary binds the served root to source commit `c326f663e8cb3af190bfaaa93cac6ccfbeadb29d`, timed host `5eb5266cbaae1fe28c761daa80f3a0007b430bf3fcb0e2dd72036307559f9930`, and the verified candidate module graph. The root manifest is SHA-256 `0bd6ee644e457e1ee241e5c5e411a6096a197b35138a209c0afcea06f2f50b4e`. The run directory process record names port 8209 and the `candidate-esm` entry. These bind the retained native records to this frozen copy.

All fourteen original per-case health and view bodies are present. Each health body has HTTP 200 and cumulative `(attempts, arrivals, runs)` cutoffs `3/3/1`, `5/5/2`, `7/7/3`, `9/9/4`, `11/11/5`, `12/12/6`, `13/13/7`, `15/15/8`, `18/18/9`, `22/22/10`, `24/24/11`, `26/26/12`, `27/27/13`, and `29/29/14`. The final health is `29/29/478/14` in attempts/arrivals/controls/runs order. Per-case views echo the expected run ID, mode, nonce and case, have no failure or retirement, and finish with no waiter or timer. Their case-local tag vectors are:

- t01 `C,D,E`; t02 `A,C`; t03 `A,S`.
- t04 and t05 `S,R`; t06 `A`; t07 `A`; t08 `every,input`.
- t09 `poll1,poll2,restarted`; t10 `poll1,poll2,click,restarted`.
- t11 `poll1,replacement`; t12 `immediate,delayed`; t13 `P`; t14 `cleanup-held,replacement`.

Every one of the fourteen retained strict-prefix invocations exited zero with empty stderr. Their reported attempt/arrival intervals are the corresponding adjacent cutoffs, ending at `29/29`; no gaps or reordered prefixes were observed.

The final raw full body is 93,708 bytes, SHA-256 `2019554bccdd44098d9cc420a09646168f5e5a2a457fc0c50f40c39ec26e8a06`, matching the primary. For the held cases, t11 and t14 held views are HTTP 200, respectively 438 and 457 bytes, with SHA-256 `1d9575bf34695e1919c3563ff4810e5b25ecc372301e08906d6d4617fa0a54ba` and `fe02e3986e4dc98180a1a15f90a9694049c456e6f62588f741f6c6c06a0e61d3`. Each held view has exactly ordinal 0 created, one app attempt and arrival, waiter and timer present, `failed=false`, and `retired=false`. Each corresponding final view shows ordinal 1 completed, two app attempts and arrivals, and no held waiter/timer.

## Held advances and browser observations

For t11, the root primary reports one actual Release and one fulfilled advance for the original `poll-swap` ordinal 0, stage `release-poll`, with identity `s05t20-cesm-t11 / candidate-esm / s05t20-cesm-001`. The separate real ACK is HTTP 200, accepted, and echoes the same run/mode/nonce/case/stage/ordinal with `1/23/23` arrival/global attempt/global arrival counts. Failure is false and its stamp is null. Browser call/fetch/body-read stamps are `10092.2/10094.1/10094.2 ms`. The original poller is quiet for 755.5 ms before a real replacement succeeds.

For t14, one Release fulfills the original `pending-cleanup` ordinal 0 at stage `release-cleanup`, identity `s05t20-cesm-t14 / candidate-esm / s05t20-cesm-001`. Its separate real ACK is HTTP 200, accepted, and echoes the same tuple with `1/28/28` counts. Failure is false and the stamp is null. Browser call/fetch/body-read stamps are `12921.1/12924.7/12924.9 ms`; the three cleanup nodes arm at `12920.7–12921.0 ms` and finish after cleanup at `12925.9–12926.0 ms`. The direct detached-statement guest count is zero and the replacement succeeds.

Other primary observations include t01's bracketed GET and C/D/E ordering; t12's early load/config and later first swap, with Start absent; and t13's actual six-witness force generation and retained new P. Those browser facts are attributed to the root's primary, not inferred from server JSON. The primary says all fourteen documents passed and their warning/error logs were empty. Its evidence does not include private E4 tuple-array contents, so this receipt does not claim those arrays were directly read.

## Limits

The raw server full/health/view records, strict-prefix outputs, and root browser primary are distinct evidence. The native run observed successful advances only; it did not inject a Fetch/body rejection. Rejection tracing remains a statically reviewed path, not a native failure result. This reconciliation covers candidate ESM only and leaves all S05 acceptance criteria open.
