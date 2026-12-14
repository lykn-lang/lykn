# Iteration 04 — reconcile width and placement findings

Apply these corrections alongside the native entrypoint transport in
[iteration 03](cc-prompt-iteration03.md). Same Luna/high writer and separate
Luna/high reviewer. The scope stays within the source renderer and its real
CLI regression tests. Preserve the exact tested iteration 02 commit
`9d231310a38119f5439a62837cdf3b13a22b4008`. The pinned 17 and source
preservation constraints remain binding.

1. **Count enclosing delimiters in the fit decision.** Independent review
   on the exact iteration 02 binary reproduced `(outer (inner aa bb))`
   at width 15 emitting `  (inner aa bb))` on a 16-column final line.
   The child fits alone, but the actual physical line does not. Reserve the
   closing columns a parent attaches to the child's last line. Include the
   affected function/async and pair routes. A suffix or an indivisible token
   may still make exceeding the soft budget unavoidable.
2. **Retain fitting authored parent boundaries during local reflow.**
   At width 48 the real CLI takes the multiline example below and moves the
   outer standalone close to the end of the child it reflows. Keep the
   surrounding fitting indentation and outer close, with a fixed-point
   regression case. Reuse source ranges and whitespace. Scope this to
   local changes where the surrounding authored layout still fits.
3. **Place moved continuations at their real column.** CDC's width-48
   probe `(obj :outer (obj :name "weather" :department "meteorology" :active true) :value 2)`
   breaks the inner object below its key, then indents the child's own
   content to column 11 although its opening starts at column 2. The
   function body path has the same issue after a failed inline probe.
   Decide fit without committing nested indentation, then use the chosen
   column to render. Cover exact indentation and repeat formatting.
4. **Pass the canonical gate.** The exact legacy candidate builds and
   matches the 17 goldens, but `make check` fails
   `clippy::collapsible_if` in the async layout branch of formatter.rs.
   Correct it without suppressing the lint.

```lykn
(outer
  (inner short-item)
  (call first-argument second-argument third-argument fourth-argument fifth-argument sixth-argument seventh-argument eighth-argument)
)
```

CDC independently confirmed the original candidate's default and narrow
runtime replay, 19 cases at each width and identical 12-line i18n output.
Those runs do not resolve the findings above. Check the real native
successor against both prior and added tests and all 17 pinned byte
comparisons. Report any remaining conflicts explicitly.
