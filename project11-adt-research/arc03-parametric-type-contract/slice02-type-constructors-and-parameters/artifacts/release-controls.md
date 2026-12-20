# What a list in a type slot does today

A successful compile can conceal an unchecked result. On [release
`c2fdff16`](https://github.com/lykn-lang/lykn/tree/c2fdff160fb5e300373de03630dc3b5181bb5b9a),
compare these two return annotations. The second spelling is a **probe**
of unsupported syntax. The declared Option here has zero type parameters.

```lisp
(type Option (Some :number value) None)
(type Other Wrong)
(func absent :args () :returns :Option :body Other:Wrong)
(console:log Option:None)
(console:log (absent))
```

Change only `:Option` in the signature to `(:Option :number)`. The
[original](probes/active-named.lykn) fails at the checked return boundary
in native and strict Public output. The [changed input](probes/active-list.lykn)
returns the foreign case on both. Native stripped output returns it in
both programs. The explicit read of `Option:None` matters. Without that
read, [the named control](probes/foreign-named.lykn) also admits the
foreign tag on this release. A three-component property path is a different
expression and was excluded from this control.

Now return 42. With a [list annotation](probes/return-number.lykn)
native prints 42 even when checked. Public raises a TypeError saying
`expected undefined, got number`. With the [keyword](probes/return-named.lykn)
both checked outputs raise a TypeError naming Option. Both stripped runs
print 42. The [legitimate singleton](probes/return.lykn) passes via a list
annotation, which alone would have obscured the loss of checking.

## Why the difference matters

The native [clause parser](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/crates/lykn-lang/src/classifier/forms.rs#L2790-L2807)
keeps only a keyword. Its [existing unit test](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/crates/lykn-lang/src/classifier/forms.rs#L5457)
explicitly expects an ignored non-keyword. The Public
[classifier](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/packages/lang/classifier.js#L1180)
passes the list forward. Its missing keyword value reaches the
[tagged-object fallback](https://github.com/lykn-lang/lykn/blob/c2fdff160fb5e300373de03630dc3b5181bb5b9a/packages/lang/surface-helpers.js#L1427).
Inspecting the two generated functions confirms a plain native return
and a Public test for an object with a tag. Any rollout needs an explicit
compatibility decision for malformed annotations. Valid applications must
resolve an owner and check its arity before guard emission or stripping.
The monomorphic owner in both list controls would then produce an arity
error. See D-2612-RLST in the [register](../../../../backlog/discoveries.md).

## Release observations

[23 original inputs](probes) · [driver](probe.lykn) · [full observations](observations.json)

Every input passed the Public reader. Seven failed native check, both
native compilations and strict Public compilation. The other sixteen
produced 48 executions. Expected runtime errors are preserved below.

| Inputs | Observation |
| --- | --- |
| current, group, destructure, user-the | All three executions printed 42 in each case. Reserving `the` would capture an ordinary function call without a compatibility rule. |
| missing, field-count | Both compilers reported the omitted Pending case and rejected an extra constructor operand respectively. |
| header, application, group-application, field, parameter | The declaration head, simple and grouped bind, field and argument list require classifier work. The reader alone accepted all five. |
| return, return-number, return-named, foreign-tag, foreign-named, active-list, active-named | The comparisons above separate implicit legacy handling, qualified owner activation and non-keyword returns. |
| bracket | A single keyword `:Option<number>` let an unrelated tagged value through all three routes. Punctuation inside a name supplies no type evidence. |
| phantom, inner-name | Unbound `:T` triggered a checked field error on 42, while stripped code constructed the object. A real monomorphic owner named T supplied a valid Token on every route. Letter case alone cannot identify a binder. |
| bare-keywords, keyword-data | Keywords in an array became strings. An exploratory `(quote ...)` call failed with an unbound identifier on all three outputs. It establishes no quotation rule. |

A same-line `git grep -nE ':returns[[:space:]]+\('` found no hits across
419 tracked compiler `*.lykn` files or 375 Book `src/*.md` files at the
promoted pair. This excludes multiline spellings, macro expansions,
other source containers and external consumers. Repeat a parsed census
and compare old and new diagnostics before enforcement.

## Reproduction

Use a clean release checkout with `make check` completed and `lykn build`
outputs available, Deno 2.9.6 and its prepared cache. Copy the driver and
`probes/` to an empty working directory. Set `release` to the absolute
checkout path. Each generated module is executed without added permissions.

```sh
mkdir -p target
native="$release/bin/lykn"
runtime="$(command -v deno)"
"$native" compile probe.lykn -o target/probe.js
"$runtime" run --cached-only --config "$release/project.json" \
  --allow-read=probes --allow-write=target --allow-run="$native,$runtime" \
  target/probe.js "$native"
```

The driver records outcomes in `target/observations.json`. Compare exit
status, message, value and source location. Temporary paths, generated
names and warning order can differ. The driver itself drew unused-binding
warnings for `native` and `run-js`, both used in the loop. The Public
failure code is the driver's exception marker. Native statuses and
runtime statuses are process exits. A successful driver exit alone
cannot verify the table.
