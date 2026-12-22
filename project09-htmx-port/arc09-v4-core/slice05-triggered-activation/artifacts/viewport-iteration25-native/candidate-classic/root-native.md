# Lykn candidate classic in-app viewport primary

Source `39633627c12ca95f4f666c4eba7681ec9eaa33b1`; stage25 manifest
`5e7a4305a7bbe684639bf0af668a2c7a7fb1c22ca2b230a1acb0219f51fbc51a`.
Actual PID35017, port8268, exact stage-root cwd and closed17 grants.
The plain prelude, plain classic candidate IIFE and module classic harness
were in the guarded page. IAB observed five scripts. Their live guard
HTTP200/MIME/body hashes matched exactly, including IIFE
`1fe717fb31a862946855f5f55af7e3f338d87b5cb311f3f5947467f4078f7296`.
Passive guard health progressed from 0/0/0/0 to 0/0/3/1.

| Case | IAB tab | Apps | Direct product events | Terminal DOM |
| --- | --- | ---: | ---: | --- |
| threshold-crossing | 238 | 2 | 2 | threshold-crossing:vp-owner:1:threshold-full-2 |
| default-threshold | 239 | 1 | 1 | default-threshold:vp-owner:0:default-full-1 |
| signed-root-margin | 240 | 3 | 3 | signed-root-margin:vp-negative:2:margin-negative |
| delegated-target | 241 | 1 | 1 | delegated-target:vp-target:0:delegated-target-in |
| first-entry | 242 | 1 | 1 | first-entry:vp-peer-a:0:first-entry |
| revealed | 243 | 1 | 1 | revealed:vp-owner:0:revealed-first |
| intersect-repeat | 244 | 2 | 2 | intersect-repeat:vp-owner:1:repeat-second |
| intersect-once | 245 | 1 | 2 | intersect-once:vp-owner:0:once-first |
| cleanup-connected-target | 246 | 1 | 1 | cleanup-replacement, original result unchanged |

All cases observed exact Ready and PASS, active selected Start, one trusted
cancelable Start, original outside DOM, and distinct real extension init.
Each had actual body-process-refresh (prelude body count1), not the CE
catch-up path. All 78 phase-reference rows passed and console had zero
warnings/errors. Threshold passive 0/false→1/true→.25/false→1/true, with no
quarter app. Default quarter/return quiet. Signed margin tops220/175/100
and exact target order. Delegated owner moved1212→488, unchanged clipped
target at418 and no app during owner's move. First-entry had one product
event/app on vp-peer-a and independently observed passive co-delivery of
both peers. Product callback batch remains unmeasured.

Revealed, repeat and once reached real passive exit/re-entry. At cleanup
the exact original connected owner retained its raw state and lost the
powered marker across verified before/after callbacks, then detached while
the observed target/root stayed. Native passive re-entry produced no second
event/app. Source was the original owner through after-request and stable
cleanup region after-swap/finally with actual finally event on document.

All original health/view/full cutoffs and nine passing actual app prefixes
are in `v01/`–`v09/`. Before final view/full, passive health showed 13
attempts,13 arrivals,97 controls,9 runs. Browser observations are actual
IAB DOM, visible trace and console; a literal raw trace export was not taken.
