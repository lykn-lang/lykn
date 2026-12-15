# Slice 05 native verification

## First request-values smoke

The task source home is
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core` on
`codex/project09-arc03-core-parity-timed-verified`. The smoke was run on the
clean fixture successor `297cce3e16870555307fa65ba00031abd739bf1e`.
I verified both attribution trailers and its exact runner/server delta from
`58e5d2c4d1b0cc67ee182db8099be38a13121f1e`. The product package inputs
are identical across those commits. The earlier 58 fixture did not run in-app.
Its page receiver key disagreed with the runner's observation key, and the
successor corrected the key and awaited the actual response before readback.

I independently ran real build/dist, the generated-manifest consumer, a
fresh no-import control, and their source graphs on exact 58 under the
audited native CLI 419ea3e2 and Deno 2.9.6. From the actual staged browser
adapter, Deno produced the genuine two-module classic IIFE. The staged
package contained no fixture files. The fresh runtime SHA256 is
`6549085a8e6237bdc501d335c4c3a0d4d1375bd87b4fef4aa10040121eb36783`;
classic SHA256 is
`9dc25fa48130697180a745fdeb5117dcf10d9cb5e3514d92ac7d0c794c0b4db8`.
I independently verified exact absent-dist `make test-suite` and canonical
`make check` on clean source-only 72bf and again on exact 58. For each
pin, they exited 0 with 1,662 tests, 76 steps and 482 documentation tests
under `make check`. These are intermediate exact gates for the named commits.
The final accepted Slice 05 source will require its own repository gates.

In the owned canonical source cwd, Deno PID 45704/session 12609 listened only
on `127.0.0.1:8118`. I checked that all nine asset URLs returned HTTP 200,
compared all compiled browser helpers and the independent staged product and
upstream bytes, and linked the complete concrete-reloaded 5-module ESM and
3-module global driver graphs without externals. All nine asset responses
re-read byte-identical after native checks. Link hashes, ESM then global:
`da24f1fdf1aee6ad19bb1b4e0664110f157bef825b1f2567bf17a0aadef71252` and
`e1cf6b9f1154d4c4a89623f2571519597d3a6d61b28681af2431b17e3d41f200`.
Served runner SHA256 is
`bcb7331eb7136826ed5a8ebffd355e80e522980988614ce0010676e120b694f7`.

I read all 18 receiver keys and confirmed empty histories before navigation.
I then clicked `Run values witnesses` once on each in-app page, upstream
first, then packaged ESM and classic. The fixture ran one programmatic
DOM `Send` click per mode. The exact fresh run IDs were
`s05-297-values-upstream-01`, `s05-297-values-esm-01` and
`s05-297-values-global-01`. All three displayed `6/6 checks passed`,
rendered the response text `accepted`, and had no captured errors/warnings.

| Smoke discriminator | Actual in upstream, ESM and classic |
| --- | --- |
| Local named text | Public `htmx.values(input, "post")` reads `alpha` from `text` |
| Related form GET boundary | Public `htmx.values(input, "get")` has the sole key `text` |
| Repeated name | Two values in an actual array returned by the proxy |
| Repeated order | `["first","second"]` |
| Proxy enumeration | Own keys `text, repeat, shared, omit, checked, multi` from the related form |
| Filter and real send | Exactly one config observation and POST, aliased filtered/unfiltered FormData, distinct parameter proxies, omitted field removed from both, repeated field present |

The direct origin body in all three modes was exactly the form-serialized
sequence below. It preserves both colliding `shared` entries, excludes the
unchecked box and filtered field, and retains both selections.

```text
text=alpha&repeat=first&repeat=second&shared=form-value&checked=yes&multi=one&multi=two&shared=button-value
```

I independently re-read all 18 terminal histories. `params-65` had one
POST each at the recorded receiver times 1797358512535 (upstream), 1797358520321
(ESM) and 1797358527808 (classic). The other five keys in every mode stayed
zero. The fixture's actual swapped response gives the response observation.
The origin history records method, body and receipt time. The smoke recorder
does not capture headers or response status fields in its history schema.
The lease was released once the read finished.

Raw asset bodies, linker logs, all 18+18 receiver histories and exact manifests
are under `/private/tmp/lykn-p09-s05-root.YfLwk4/297cce3e-smoke/`. Initial and
terminal status manifest SHA256 values respectively:
`260d984ed5c0297df07e07e244a1f6fdfbbddc0d7eed52d575f0f56a7787b9a6` and
`f02c6b2599a844e6d96287e5424fc61093f04af101bc9c2130d0d75a378eb333`.
The intermediate Make logs and actual package/stage artifacts are under the
same root scratch directory.

This is one smoke POST and six inline subchecks per mode. No ledger row or
upstream declaration is accepted wholesale by this packet. The full A
collection/include/filter/public proxy assertion walk, B values/headers, C
validation/multipart/options/dialogs, mixed cases and final gates remain open.
