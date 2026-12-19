Use `increment-json(source-path, destination-path)`. It returns the destination path on success and throws an Error with the underlying cause on failure. The destination must be new. The write uses Deno's exclusive creation option, so an existing destination is never replaced, including when the two paths name the same file.

The function reads and parses the input, checks that it is an object with a finite numeric `n`, and creates a shallow copy with the incremented field. The spread used by `assoc` retains the other own enumerable string keys, including keys such as `__proto__`, without converting their spelling. The JSON text is regenerated with two-space indentation. As with JavaScript's JSON parser, numbers use JavaScript number precision and the original whitespace is not preserved.

## Original source

```lykn
(exports increment-json)

(func increment-json
  :args (:string source-path :string destination-path)
  :returns :string
  :body
  (try
    (bind raw (Deno:read-text-file-sync source-path))
    (bind document (JSON:parse raw))
    (if (or (= document null)
            (not (= (js:typeof document) "object"))
            (Array:is-array document)
            (not (Number:is-finite document:n)))
      (throw (new Error "Expected a JSON object with a finite numeric n")))
    (bind next-n (+ document:n 1))
    (if (not (Number:is-finite next-n))
      (throw (new Error "Incremented n is not finite")))
    (bind updated (assoc document :n next-n))
    (bind output (JSON:stringify updated null 2))
    (Deno:write-text-file-sync destination-path output (obj :create-new true))
    destination-path
    (catch err
      (throw (new Error
        (template "Could not increment JSON from " source-path
                  " to " destination-path ": " err)
        (obj :cause err))))))
```

For example, calling the exported function with a file containing
`{"name":"Ada","n":1,"flags":[true,false],"nil":null}` should create
a separate file containing the same values with `n` equal to 2.
The caller needs read access to the input and write access to the destination.
Malformed JSON and missing input should throw with path context before any
destination write. An existing destination should cause an error.

## Formatted source

The original source and this response are frozen before formatter feedback.
The machine-formatted demonstration is deferred to the completion assignment.
I have not compiled, formatted or executed this source. The exact lowering of
`assoc` and the Deno option spelling remain to be checked in that assignment.
