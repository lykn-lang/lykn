# Method addendum for S2 candidate regression CRC reconciliation

This addendum supplements but does not replace `/private/tmp/s2-candidate-regression-crc-reconciliation.md` (committed review unchanged). It records the inspection method actually visible in the CRC tool transcript. No dedicated command stdout/stderr log was saved when the JSON reads were performed; the executions below returned through the tool transcript only. The raw server JSON files remain the primary retained data.

## Commands actually used

All JSON reads used the native `jq` CLI as read-only field projections; no authored helper, service, validator, or second implementation was created. These were direct ephemeral inspection queries, not a Lykn verifier. This is an evidence-method limitation under the Lykn research-logic policy and is disclosed rather than retroactively replaced with an invented Lykn run.

For the ESM default raw file, the actual commands were:

```sh
jq 'keys' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-full.json
jq '{runId, applicationEntryCount, runState, entries:(.entries|length), completions:(.completions|length), acks:(.acks|length), heldPartialReceipts:(.heldPartialReceipts|keys|length)}' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-full.json
jq '{runId, applicationEntryCount, runState, entries:(.entries|length), completions:(.completions|length), acks:(.acks|length), heldPartialReceipts:(.heldPartialReceipts|keys|length)}' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/final-append-full.json
```

The actual shape and exploratory commands were:

```sh
jq '.acks[0], .entries[0], .completions[0]' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-full.json
jq '[.acks[] | {seq: .sequence, runId, caseId, action, status, match, assertions, lifecycle}]' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-full.json | head -80
jq '.acks[0]' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-full.json
jq '.acks[-1]' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-full.json
jq '[.acks[] | {sequence,sourceId,httpMatched,globalDeltaCount,mismatches:(.mismatches|length)}] | .[-10:]' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-full.json
```

The exploratory projection's nonexistent `caseId`, `action`, `status`, `match`, `assertions`, and `lifecycle` fields returned null and were not used as evidence. The subsequent projections accessed actual record fields.

The aggregate per-cutoff command was this actual shell loop over `mode in esm classic` and `cutoff in default final-append`:

```sh
for mode in esm classic; do
  for cutoff in default final-append; do
    file=/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-${mode}/${cutoff}-full.json
    printf '%s %s\n' "$mode" "$cutoff"
jq '{runId,profile:.runState.profile,pageCutoff:.runState.pageCutoff,settledCutoff:.runState.settledCutoff,applicationEntryCount,entries:(.entries|length),completions:(.completions|length),acks:(.acks|length),badAcks:([.acks[]|select(.httpMatched!=true or (.mismatches|length)>0)]|length),deltas:{zero:([.acks[]|select(.globalDeltaCount==0)]|length),one:([.acks[]|select(.globalDeltaCount==1)]|length)},ackGroups:(.acks|group_by(.runId)|map({runId:.[0].runId,count:length})),entryGroups:(.entries|group_by(.runId)|map({runId:.[0].runId,count:length}))}' "$file"
  done
done
```

The exact SHA command for those eight raw files was:

```sh
sha256sum /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-{esm,classic}/{default-full,default-count,final-append-full,final-append-count}.json
```

A second actual shell loop over `mode in esm classic` projected the final-append ACK rows, bad snapshot count, and three profile request receipts:

```sh
for mode in esm classic; do
  file=/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-${mode}/final-append-full.json
  printf '%s ACK list\n' "$mode"
jq -r '.acks[] | [.sequence,.sourceId,.globalDeltaCount,.httpMatched,(.mismatches|length),(.snapshot.observerChecks // false),(.snapshot.phaseContract.ok // false)] | @tsv' "$file"
  printf '%s bad snapshot count\n' "$mode"
jq '[.acks[] | select(.httpMatched!=true or (.mismatches|length)>0 or .snapshot.observerChecks!=true or .snapshot.phaseContract.ok!=true)] | length' "$file"
  printf '%s profile boundary requests\n' "$mode"
jq -r '.entries[] | select(.path=="/request/prefix-meta" or .path=="/request/no-inheritance" or .path=="/request/append-order") | [.sequence,.runId,.path,.query,.appendHeader,.parentHeader] | @tsv' "$file"
done
```

Further actual targeted reads were:

- A two-mode loop first ran `jq '[.entries[] | select(.path=="/request/multipart" or .path=="/request/multipart-fallback" or .path=="/request/status-418" or .path=="/request/status-204" or .path=="/request/explicit-inherited" or .path=="/request/no-inheritance" or .path=="/request/append-order") | {path,method,status,query,contentType,multipart,appendHeader,parentHeader}]' "$file"`; `.status` and `.multipart` are not entry-row fields, so those nulls were discarded. The same loop ran `jq '[.acks[] | select(.sourceId=="explicit-inherited-button" or .sourceId=="status-418-button" or .sourceId=="status-204-button" or .sourceId=="programmatic-detached-source-click") | {sequence,sourceId,globalDeltaCount,httpMatched,mismatches,snapshot:{sameCtx:.snapshot.sameCtx,responseStatus:.snapshot.responseStatus,errorName:.snapshot.errorName,chosenText:.snapshot.chosenText,decoyText:.snapshot.decoyText,outsideSame:.snapshot.outsideSame,sourceDetached:.snapshot.sourceDetached,beforeEntryCount:.snapshot.beforeEntryCount,afterEntryCount:.snapshot.afterEntryCount,controlReleased:.snapshot.afterCleanup.controlReleased,indicatorReleased:.snapshot.afterCleanup.indicatorReleased}}]' "$file"`. The selected `chosenText`/`decoyText` fields were not relevant status-target evidence and were not relied on.
- The follow-up two-mode loop ran `jq '[.completions[] | select(.sequence==6 or .sequence==7 or .sequence==34 or .sequence==35) | {sequence,status,body,multipart,responseHeaders}]' "$file"`; it returned multipart completions 6 and 7; 34/35 returned no rows, so those sequence probes did not establish status. The subsequent actual status commands used the exact ESM final file: `jq '[.completions[]|select(.status==418 or .status==204)|{sequence,status,body}]' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/final-append-full.json` and `jq '[.entries[]|select(.path=="/request/status-418" or .path=="/request/status-204")|{sequence,path,method,url}]' /private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/final-append-full.json`. They yielded completion/entry sequences 26/27 and exact paths.
- A final two-mode loop used this profile projection for prefix-meta, no-inheritance and append-order controls:

  ```sh
  for mode in esm classic; do
    file=/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-${mode}/final-append-full.json
    jq '[.acks[] | select(.sourceId=="prefix-meta-button" or .sourceId=="no-inheritance-button" or .sourceId=="append-order-button") | {sequence,sourceId,runId,globalDeltaCount,httpMatched,mismatches,snapshot:{wireEventType:.snapshot.wireEventType,sourceId:.snapshot.sourceId,prefixActualTarget:.snapshot.prefixActualTarget,prefixTargetId:.snapshot.prefixTargetId,requestFormSame:.snapshot.requestFormSame,resultText:.snapshot.resultText,afterCleanup:.snapshot.afterCleanup,observerChecks:.snapshot.observerChecks,phaseContract:.snapshot.phaseContract}}]' "$file"
  done
  ```

  It showed the profile ids and expected query/header receipts, as recorded in the reconciliation.

Every `functions.exec` command group containing these reads returned exit status 0. There was no separately archived stdout/stderr, `jq` version capture, or generated machine report. The exact JSON fields cited in the review are visible in the original tool transcript and remain re-readable from the retained raw files; this addendum does not claim a durable replay log.

## Evidence distinction and limits

The raw JSON arrays were inspected semantically through the projections above. The ACK totals, per-run group counts, zero/one deltas, and bad-ACK counts came from those `jq` projections. The exact file SHA values came from the direct `sha256sum` invocation. Root's browser actions, per-profile screen observations, and 44-row classification came from the separately identified root primary record, not from parsing server JSON. The ESM/classic known-byte and fresh-zero HTTP guards are in their separate CRC guard records.

This documents the actual prior method, including discarded exploratory projections. It does not promote `jq` output to a Lykn-authored validator, and does not claim that the intermediate browser cutoffs were independently snapshotted by CRC.
