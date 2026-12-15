# Slice 11 independent execution receipts

## Initial timed runtime source, stock gates and actual stage

Source `c9ccdb5168e410aa0fbfa2757dfa6dae1dc451fc` was the first immutable timed
candidate on the assigned Project09 Arc03 source branch. Its delta from the
accepted ordinary-trigger source `b9f0b718` is `lib/htmx/runtime.lykn` and the
source package README. No browser execution had occurred at this checkpoint.

I ran standalone `make test-suite` from an exact detached source checkout
with `target/lykn/dist` initially absent. It passed 1,662 tests and 76 steps,
exit0. Canonical `make check` then passed the same suite plus482 documentation
tests, build and lint, exit0. The checkout was clean. The two logs in the root
gate directory are `s11-c9ccdb51-no-dist-test-suite.log` and
`s11-c9ccdb51-make-check.log`.

I independently archived exact c9 into
`/private/tmp/lykn-p09-s11-c9-package.Jjv8Jn` and ran the audited native Lykn
real `build` and `dist` recipes. Both exited0 for all four workspace packages.
The actual htmx stage contained the three emitted JS entry/runtime files,
their declaration files, both manifests, the project README, license, and
build stamp. Native dist copies the repository root README to the stage,
which is byte-distinct from the edited `lib/htmx/README.md` source guide.

Using the actual generated manifest and package in a fresh workspace, the
existing Lykn bare-name consumer compiled and ran with the pinned Deno2.9.6
using `--no-remote`. It printed `generated-manifest-consumer:pass`. Its actual
module graph contained only the consumer entry plus staged mod and runtime.
The real no-import control alone printed `no-import:pass`; its graph contained
only its entry. No fixture was staged in the package.

The staged runtime SHA256 was
`573a334699f0b3566af55578033e36a62596999d617f1b533d160ac4260b8f86`.
The genuine IIFE from the staged browser adapter linked two native modules and
had SHA256 `75ca7658821f3d83da0f4319431f43be79ed2fd33ffd3be90e1ab00bb1226c60`.
The exact staged mod, raw browser adapter and generated Deno manifest retained
their previously recorded hashes. These are isolated build, package and
cold-import observations. No timed behavior or TT row is accepted by them.

## First timed fixture preflight

The first fixture-only pin `56b6e4fba74d65734d0996fa944a3fd6f911c556` after
the upstream load filter literals were restored produced an actually served
`runner.js` with a syntax error at 248:33. The two branch-local resets
emitted a `value = if (…)` statement in an expression context. Both live
driver module graphs were blocked before any in-app action.

The corrected fixture pin `111b5078dfb1ce1e3e81f89c841f72ae93a0038f` uses
ordinary statement branches for those two resets. After a fresh build and
owned server refresh I independently fetched nine served assets, all HTTP
200. Eight were byte-identical to the previous server response and the
served `runner.js` changed to SHA256
`6b9867cb084e3d1a7e393e3139ec0e5d8551792c25d48ef26d985e3d61318ea5`.
The refreshed, actual loopback driver graphs linked using Deno 2.9.6 with
explicit concrete reload URLs and bounded import origin. The ESM graph
contained five modules, the global driver graph three and the independent
observer graph one. All three link commands exited 0. Served runtime and
classic IIFE hashes matched the independent actual-stage build above.

## First timed in-app batch, exact `111b5078`

The fixture was clean at `111b5078dfb1ce1e3e81f89c841f72ae93a0038f`, serving
the unchanged staged product from `c9ccdb51`. The owned Deno PID 78572
(command session 75260) alone listened on 127.0.0.1:8118 through the tested
phase. Before navigating, direct read-only receiver checks found zero count
and an empty history for all 28 keys in each of three fresh runs, 84 keys
total. I navigated the same in-app tab sequentially to `mode=upstream`,
`mode=esm`, and `mode=global`, using `run=s11-111b-<mode>`.

Each run started with two genuine in-app clicks on the separate native delay
and throttle controls. Both displayed `Requests: 1`. I then used one genuine
click on `Run timed trigger cases` and waited for the terminal `Partial batch
complete` UI cue. All 18 assertions passed in each mode, with identical
ordered case, actual, expected, executed and pass fields. All three ordered
actual vectors were `[true,true,true,true,true,true,true,1,true,true,2,true,1,true,true,2,4,4]`.

| Case | Passed per mode | Actual receiver GETs per mode |
| --- | ---: | ---: |
| Load true 996 | 1/1 | 1 |
| Load false 1004 | 1/1 | 0 |
| Load then click 271 | 2/2 | 2 |
| Load then consumed click 1343 | 2/2 | 2 |
| Positive throttle 770 | 5/5 | 2 |
| Positive delay 839 | 5/5 | 2 |
| Zero throttle 808 | 1/1 | 4 |
| Zero delay 874 | 1/1 | 4 |

The trusted-click sequence in each native log was `native-delay-100`,
`native-throttle-100`, `run-cases`. The program used 21 DOM click calls per
mode, and each document bubbling observer captured 20 untrusted clicks.
The trailing-space `click consume` call is accounted for by the source action,
its request and its rendered response, with no corresponding bubbled click.
The browser action itself was never substituted with console event injection.

| Mode | Delay click to trigger (ms) | Leading throttle trigger and document click gap (ms) | Native GETs | Browser checks |
| --- | ---: | ---: | ---: | ---: |
| Pinned upstream | 100.20 | 0.20 | 2 | 18/18 |
| Actual staged ESM | 100.60 | 0.30 | 2 | 18/18 |
| Genuine classic IIFE | 100.40 | 0.20 | 2 | 18/18 |

Each observed native click was trusted and not default-prevented at the
document observer. Both controls emitted an actual `htmx:trigger` and
`htmx:configRequest` with the underlying `click`, followed by actual 200
`htmx:afterRequest`. The throttle trigger preceded observation of that same
click at the document bubble phase. These are the native 100 ms adaptation;
original positive 10 ms bursts have their own 10 automated checks above.

The retained browser trace also shows the positive throttle's second
terminal rendered marker. All entries below are real `htmx:afterSwap`
observations from the original run on target `throttle` and status 200.
The rightmost column records the original 10 ms positive delay's same-task
click timestamp and first htmx trigger timestamp. Times are raw browser
`performance.now` milliseconds. No follow-up interaction or run was needed.

| Mode | `Requests: 1` | `Requests: 2` | Delay input → delayed delivery |
| --- | ---: | ---: | --- |
| Pinned upstream | 10148 | 10201.39999961853 | 10201.60000038147 → 10212.29999923706 |
| Actual staged ESM | 647.6000003814697 | 701.5 | 701.5 → 711.8999996185303 |
| Genuine classic IIFE | 648.1000003814697 | 701.7999992370605 | 701.8999996185303 → 712.5 |

Reading the same stored trace resolves additional original scalar assertions.
The positive 996 subject had `Load Me!` at `htmx:afterProcessNode` and at
the actual 200 `htmx:beforeSwap`, then `Loaded!` at `htmx:afterSwap` in all
modes. The negative 1004 subject had `Load Me!` at `htmx:afterProcessNode`,
no swap events, zero requests and the final observed `Load Me!` marker in
all modes. The full observed swap sequences below matched in all three modes.
Each swap event in this table has status 200. Numbers stand for the literal
`Requests: <number>` marker, and empty means literal empty text.

| Cases | Ordered beforeSwap text | Ordered afterSwap text |
| --- | --- | --- |
| 271 and 1343 | 0, 1 | 1, 2 |
| 770 and 839 | empty, 1 | 1, 2 |
| 808 and 874 | empty, 1, 2, 3 | 1, 2, 3, 4 |

The actual initial `htmx:configRequest` for 996, 271 and 1343 had undefined
`triggeringEvent` in all three modes. The second config event for each
two-request load/click subject had `triggeringEvent.type` equal to `click`.
All six poll config events per mode also had undefined `triggeringEvent`.

After all terminal cues I independently read all 84 real receiver histories.
Each row had its expected mode, run and key, contiguous sequence and numeric
origin timestamp. Every request was GET, empty body. Each mode had 17
automated-case requests, two native-control requests, six poll requests
with origin statuses `[200,200,200,200,200,286]`, and one incidental fixed
revealed 1080 request with 200. All other keys had zero terminal counts.
This is 78 GETs total. `s11-111b-zero/` and `s11-111b-terminal/` in the root
scratch receipt directory hold all individual actual receiver responses.

The 18 emitted pending rows remain open in this batch, including poll 245
cancellation/no-swap behavior, fixed reveal and the remainder of the viewport,
inserted load and API/wildcard follow-through. Poll source status and the
incidental fixed GET have their raw evidence above. This is partial native
execution, with full timed-slice review and an exact final gate still pending.

I ran independent stock gates on the exact clean `111b5078` test pin after
completing this batch. The first sandboxed standalone run found 1,647 passes,
76 steps and 15 failures. Those Rust-backed compiler cases all hit the same
subprocess I/O permission error. The preserved log is
`s11-111b5078-no-dist-test-suite.log`. With the established native subprocess
permissions, the real `target/lykn/dist`-absent standalone suite passed all
1,662 tests and 76 steps. Canonical `make check` then passed its build, lint
and test stages, including 482 documentation tests. Both exited 0 and
the exact checkout remained clean. The passing logs are
`s11-111b5078-no-dist-test-suite-native.log` and `s11-111b5078-make-check.log`.
