# Slice 11 qualified matching verification

2026-12-17. [Delivery 05](../cc-prompt-iteration05.md) pairs compiler
`33a5cc19cb28cc48afbd15723c29b7658398938d` with the Lykn Book
`33e1bd03a733964fbf5d6c230ac26439bd3108e9`. Sol 6.1 High independently
reviewed the joined result. Luna 6 High implemented the native and Public
compiler changes. No Python was authored or executed.
[Independent joined review](d05-matching-independent-review.md).

## Qualified patterns

Strict Source recognizes scoped, same-unit qualified constructor patterns
in `match`, `if-let` and `when-let`. Bare and parenthesized zero cases
give the same selection. Fielded patterns use exact arity and the selected
case's declared field keys. A genuine qualified pattern can activate a private
owner even when no qualified constructor runs in the unit. Matching uses the
same owner token as construction. It reads the actual qualifier, checks
non-null object, owner and case, then reads only the fields its reached
subpatterns need.

The [Lykn witnesses](witnesses/d05-matching/) exercise same-tag foreign and
plain objects, inherited valid membership, null, undefined, primitives,
lowercase and shadowed aliases, macro occurrences, nested type boundaries,
normalization, safe exhaustion and abrupt control. The getter and TDZ
witnesses verify read order, one extraction per reached field occurrence,
original thrown identity, and a fresh extraction in a later clause when a
`:when` guard fails. The module replay loads two byte-identical emitted
modules and prints `first second foreign foreign`. Each evaluation accepts
its own instances.

Native closed-family diagnostics derive from an authenticated fresh local
producer and its real owner cases. The alias coverage witnesses prove
admission when complete, missing `Away` both at top level and in function
tail position, and the proved subject's wrong-owner diagnostic. The explicit
`:any` fallback and reachability policies remain in place. Conservative
proof limits still apply to observable nested patterns and guards. Public
Source checks qualified owner, case, arity and mixed roots independently of
the native coverage analyser. Both report
`mixed constructor types in match: expected 'First', found 'Second'`.

## Actual compiler routes

- The 21 runnable sources, including four extracted Book fences, passed
  native checked and stripped emission, and the maintained JavaScript writer
  reading checked and stripped native kernel JSON. The optimized native
  compiler SHA-256 is
  `1737eb3f77753d7d80c2f961c9e735e168363647772965519e0875b1d394b750`.
  [JavaScript kernel driver](witnesses/d04-write-native-kernel.lykn).
- The same 21 passed Public Source, the browser wrapper, the genuine
  browser expander, and the actual cold materialized Public compiler.
  Public Source exposes checked compilation. Stripped input to the
  JavaScript writer comes from native `--strip-assertions --kernel-json`.
  [Public source driver](witnesses/compile-source-route.lykn).
  [Browser expander driver](witnesses/d05-matching/compile-browser-source.lykn).
- The native command triplet `check`, checked `compile` and stripped
  `compile` passed 39 negative oracles. A fresh embedded materialization
  executed the actual macro witness and passed the four D05 tests. All
  four modified canonical modules match their embedded files byte-for-byte.
- Full canonical `make check` passed 2,204 Rust tests in 60 groups,
  1,774 JS/Lykn tests and 98 steps, and 487 documentation tests. The
  retained cold Public suite kept its 108 tests and six steps. The gate
  log SHA-256 is
  `fd33956f5974aca74f7bfef58716d35f72519a1d74ae079c86b9d88d1c56c075`.

## Findings resolved during this delivery

- A native qualified pattern used raw dashed field names while the matching
  constructor stored normalized keys. The replay now prints `first/second`
  in both writers and both modes, with a payload variable that also shadows
  the qualifier spelling inside the clause.
- Static native coverage initially saw the alias spelling as the family.
  A complete alias match failed and a function-tail missing case escaped.
  The corrected proof carries the exact captured producer and pattern
  owner cases across match positions.
- Public initially applied strict nominal support inside excluded explicit
  kernel subtrees. The two escape controls now produce byte-identical
  D04 output on native, Public and browser routes. The known-case control
  still prints `undefined` for the inactive namespace. Other legacy and
  constructor controls were replayed against the
  [frozen D04 baseline](d05-matching-baseline.md).
- Native initially reserved private names in hash iteration order. It now
  reserves owner token names in declaration order. The multiowner source
  emitted byte-identical JavaScript across twelve compiler processes per
  mode, checked and stripped.

## Paired Book

Chapter 10.3 demonstrates qualified cases, a lowercase alias, structural
inputs, and nested patterns. Chapter 10.4 demonstrates a guarded nested match,
continued selection after a false guard, missing coverage and a redundant
guarded arm. The actual Book CLI ran nine fences across §§10.2–10.4, zero
skipped. Eight assert runtime output. Native separately proves the guarded
missing case and the unreachable-clause warning. Book `make test-build`
passed all 15 protocol tests. The configured HTML and EPUB render contains
the new lessons, and the EPUB archive passes integrity verification. The
existing Mermaid version warning remains.

The local checkpoint retains the private-owner activation bridge. Named
annotation guards, final migration and the exported-owner pattern ABI
remain later deliveries.
