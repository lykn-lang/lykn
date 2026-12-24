# Arc05 verification · 2026-12-23

Use the [packet index](artifacts/acceptance/README.md) for the
coordinator, Luna 6 High CC and independent Sol 6.1 High CDC receipts.
The [original assignment](cc-prompt.md) covers the hosted release.
[Correction 01](cc-prompt-iteration01.md) and [correction 02](cc-prompt-iteration02.md)
were isolated in Project03 compiler and Book task branches.

## Evidence map

| Row | Evidence and scope |
| --- | --- |
| PG-01 / S01 | C1 direct signatures and expected types. A single identity applied at two types produces `7 seven`. No general inference claim. |
| PG-02 / S02 | C2 mapping, sequencing, fold and wrong skipped callback. The concrete Result pipeline prints `42 g`. |
| PG-03 / S03 | M1–M3 staged owners and actual aliases, forwarding and declarations. Native checked and stripped TS consumers print `2 3`. Strict TS rejects the distinct owner, readonly payload and tag writes, and wrong type application. Public and browser use their opt-in module entry points. |
| PG-04 / S04 | The forwarded helper's numeric payload goes through a local generic callback on all four routes. All print `42 g` and reject an incompatible callback. The staged Book exercises print `paid` and `paid 0`. |
| PG-05 / S01–02 | Invalid constant identity fails with zero callers and with only numeric callers. A wrong handler fails even on the skipped branch. |
| PG-06 / S03 | The current graph keeps v1/v2 type metadata separate from runtime identity. Corrupt or stale products through a barrel reject. Two loader instances have distinct frozen singleton identity. Prior M3 selected-output and rebuild evidence applies to this graph only. |
| PG-07 / S03–04 | Direct and source-verified helper results must cover Pending. A matching JS tag, adjacent declaration, copy or shadow grants no such proof. A guarded clause cannot close an open match. Both an unconditional wildcard and an irrefutable binding can. See the correction record below. |

## Counterexamples and repairs

The [hosted pair](../../project03-language-evolution/arc20-immutable-adt-default/promotion.md)
passed PG-01–06. PG-07 failed on an ordinary foreign call with a local
generic Receipt. Native typed payload rejection was an independent
diagnostic. Neither the ordinary import nor the declaration became a
verified helper. The resolved native graph separately rejects unmapped
imports.

At `ec8ddf84` the foreign control rejected, but the new rule also
mistook a frozen value exposed to JavaScript for an unproved value.
The Public check was 239 bytes over budget. The native warning for
an open statement fallback was also present in the prior release.
Retained authoring and formatting attempts are in the packets.

At `23c9ebc2` the Public checker retains a verified frozen outer case
across exposure without extending the lifetime of a mutable payload.
The compiler shares match expansion, field parsing, argument checks and
emission helpers. All 25 comparisons of selected successful outputs and
errors agree with the preceding pin. At `c69dbae3` native reachability
uses resolved generic patterns on open subjects. Repeated constructors
and genuinely redundant fallbacks remain diagnosable. The imported
statement with a JSON object runs `foreign` without a warning. Its
verified counterpart warns on the redundant fallback and runs `issued`.

## Integrated coordinator checks

- Compiler `c69dbae38678bd0ebf096cb9f0315c5c1e65827d`. Full check passed,
  including 66 cited documents, Rust groups of 123, 300 and 1,486 plus
  integrations, 1,967 combined tests with 121 steps and 501 documentation
  tests. Publishing checks and five-package dist passed.
- Run `5254546d-2765-45e6-85d1-a144061e923d` rebuilt the two filesystem
  companions. The fs macro bundle and named-options module matched the
  promoted products byte for byte. The local fs example, 34 standalone
  surface sources and six staged source files passed. All 16 file
  outcomes reproduced. The 112 KiB gate passed at 114,627 gzip bytes.
- Book `34fc767034f0a59c1bb36cd5b9d4f414e4444c8a`. All 15 build-tool
  tests, HTML and EPUB generation, ZIP integrity and 544 runnable fences
  passed. The JSON lesson and references appear in both formats.
  Both new links target chapter pages. The earlier EPUB fragment
  issue remains in the [register](../../backlog/discoveries.md).

These private checks confer no hosted status on either correction tip.
They leave general open-subject migration, any further old-package
compatibility, package publication and Result propagation outside Arc05.
