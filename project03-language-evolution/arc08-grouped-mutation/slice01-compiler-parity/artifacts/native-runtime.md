# Native grouped and ordinary runtime comparison

CDC ran the actual native CLI from `14eb713b` with Deno 2.9.6 on both
forms below, prefixed by identical definitions. The two `lykn run` commands
exited zero and `cmp` returned zero separately for stdout and stderr after
the correction. The earlier candidate `676834c3` had identical stdout
but three extra unused-binding warnings on the grouped path.

```lykn
(bind box (obj :x 0 :y 0))
(bind c (cell 1))
(func note :args (:string label :number value) :body
  (console:log label)
  value)
(func take-cell :body
  (console:log "target")
  c)
(func increase :args (:number old :number n) :body
  (console:log "updater")
  (+ old n))
(func fail :body (throw (new Error "fixture stop")))
```

Append the grouped case.

```lykn
(try
  (multi-set! ((box:x (note "x" 2))
               (box:y (note "y" (+ box:x 5)))
               (box:x (fail))
               (box:y (note "must not run" 0))))
  (catch e (console:log e:message)))
(multi-swap! (((take-cell) increase (note "argument" 3))
              (c increase 2)))
(console:log (JSON:stringify #a(box:x box:y (express c))))
```

The ordinary case uses these statements with the same prefix.

```lykn
(try
  (set! box:x (note "x" 2))
  (set! box:y (note "y" (+ box:x 5)))
  (set! box:x (fail))
  (set! box:y (note "must not run" 0))
  (catch e (console:log e:message)))
(swap! (take-cell) increase (note "argument" 3))
(swap! c increase 2)
(console:log (JSON:stringify #a(box:x box:y (express c))))
```

Observed stdout:

```text
x
y
fixture stop
target
target
argument
updater
updater
[2,7,6]
```

Both paths retain the existing warning for the `fail` defined and used
inside the standalone kernel `try` fixture. The two target reads are the
ordinary native complex-swap behavior and are preserved in the group.
