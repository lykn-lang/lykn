# Iteration 06 independent source, protocol, and stage CRC

## Frozen source and emitted pair

Reviewed clean source HEAD `393f91391e11e2a9820ca4656d641439f5d4ae16` (tree `0566032daaea8c3136c117647af6969e6361dce3`), four assigned fixture paths only. The bound `pair02` hashes are:

- host Lykn `b2889b7e717a8209dbcf9076aa7745d96bde0c39692bfadb428c6cf81fd2482a`; emitted JS `84563fc195adb3931e49a56df85b58b49fd91f54eb7ba770e15cbc45ca39ec85`
- server Lykn `ca13b179d957fd8deaac1c9e2758a287d8a1160a50fcffab1b04b328bb5cf60a`; emitted JS `34f0466c43a3831705d0f7a9f071ba724deac3cbbc22d2af7e24376df4be5a95`
- protocol Lykn `0c54d7a61ab91bb3dba614b50a6611e4f174178653204d6a89569b603a50c63f`; emitted JS `875f821658fec4e4246e6baeb8e57b30b03404bd5a6c79634a925c98cbc25db4`
- HTML `626f950866c21aa8597701aa2504d8b820c29e16af819fbb89fb8d470de358d6`

I independently hashed the saved pair and current example-root generated outputs; the three JS outputs match. The literal build event `checks/example-build-05-original-native-event.jsonl` (SHA `b535c8721b27e74e578c0fe0884dbc7dcd57e586c12b75fd740da220fdeca78a`) records process 77199 exiting 0 from the correct `examples/htmx-v4-host` cwd with pinned PATH/cache. Emitted Deno check event `emitted-check-03-original-native-event.jsonl` records process 34998 exit 0 against those same generated outputs. No review-time build or test was run.

## Source and runtime contract review

The five new cases map to the exact `/response/{text-content,place-before,place-prepend,place-append,place-after}` server routes and exact response bodies in the source. Host predicates retain each original button, parent, target, child, context, task, fragment, result and raw child identity; check the expected `textContent` or placement-specific parent/target child order; require 200 raw and mutable status, the expected swap state and one before/after settle pair; and finish with restored request resources and zero case errors.

Two mutable defects were independently found and corrected before the frozen pair: aggregate `after:swap`/`finally:swap` endpoint checks now use the request source button (the runtime dispatches these aggregate events at `ctx.sourceElement`) while separately validating `detail.ctx.target`; and shared `before:swap` now verifies the button in `ctx.disabledElements`, the shared `#indicator` in `ctx.indicators`, and the active request class. The target-based per-task settle hooks remain target-based. The text-content cleanup pair separately verifies the connected old child, its raw/listener identity, marker and held resources. No further deterministic source mismatch was found in this bounded review.

Review provenance: an earlier mutable reading wrongly treated a connected outside-sentinel guard as requiring disconnection. Reading the full `or` failure branch disproved that concern; it is withdrawn and is not a source finding.

## Real protocol evidence

The actual `run8278` protocol input copies hash to the reviewed emitted server (`34f0466c…e5a95`), protocol (`875f8216…25db4`) and unchanged reader (`ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`). The original native driver event `driver-original-native-event.jsonl` (SHA `075bdb086d2563426314291d4eaafb86cdd2deb6a64f9469510c746afed8827d`) records the pinned Deno invocation exiting 0; the owned server exit event records 130. The driver output showed all five new routes with wrong target/source 422s, valid 200s, and accepted ACK sequence 0/1/2. Final health was 26 application attempts and arrivals, 33 control/ACK attempts, 24 accepted acknowledgements, and no server errors. This is protocol evidence, not browser execution.

## Staged graph and launch packet

The exact seven-input `root8279` manifest (`69a49ffaa5f728d1e5312a2a613ab4556cc0f697dc64efe4556822cdf6b5f5a9`) verifies. It contains the server, reader, fixture HTML, generated prelude/host, upstream ESM entry and pinned upstream ESM; no driver is part of the served graph. I reviewed `launch-packet8279.md` (SHA `d36c2f6a7a944c7a59623f3661ae9e13b1cd127175fe64a53fbdd333507a302c`): it binds a text-content first document at cumulative 1/3, then four fresh-document continuation cases at 2/6 through 5/15, with the same run and receiver. It preserves distinct aggregate source-button and per-task target endpoints, exact routes/bodies/headers, and the case-specific cleanup and DOM assertions. This clears the staged packet for Root’s guard; it does not claim that the guard or any native browser action has passed.
