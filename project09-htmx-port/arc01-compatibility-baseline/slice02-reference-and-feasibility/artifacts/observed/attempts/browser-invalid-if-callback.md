# Rejected callback emission

This extract from the original generated JavaScript contains lines 25–33.
Deno rejected line 29, column 49 with `SyntaxError: Expression expected`.
The revised Lykn source uses expression-form `?`.

```text
  const observationResponse = await fetch("/observations-lykn", { signal: requestController.signal });
  const observations = await observationResponse.json();
  return sseStatus.textContent = `closed; event requests=${observations.eventRequests}`;
});
eventSource.addEventListener("error", _event => if (eventSource.readyState === EventSource.CLOSED) {
  sseStatus.textContent = "closed";
}
);
window.addEventListener("pagehide", _event => {
```
