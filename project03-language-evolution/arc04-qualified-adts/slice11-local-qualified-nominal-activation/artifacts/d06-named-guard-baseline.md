# Named annotation guard baseline

The exact rebased compiler is `275dfcb6979be94dbfb1befc3ea2ad9bdf5d37b1`,
binary SHA-256
`155b8c3d137666acc1688fcdc7f485412a3b005809bbf846997992671d1c3c72`.
The Public baseline used its generated compiler package. The native Source
compiler and actual Public Source compiler both accepted a foreign owner,
a plain tagged object, a branded object with an undeclared case, and a
mutated payload at the scalar/formal guard. Both already rejected null
at that site. Neither read the declared field at bind or return.

The same annotation token, spliced by a real macro into two scopes with
different immutable owner aliases, compiled and printed `own 1 2`,
`first-cross 2`, `second-cross 1` in both checked routes. In the new
checked contract, each cross call throws TypeError. This control
distinguishes a real expanded occurrence from a source coordinate.

The checked baseline also accepted both selected-parent and protected
return mismatches, the mutated envelope's foreign child, alias shadow
mismatches, and same-tag foreign values at the selected multi-clause,
rest, named generator and anonymous generator sites. It read no brand,
tag or field accessor when checking a facade with a tagged object.

Existing controls still exercise a legacy flat case and a plain tagged
legacy annotation, builtin keyword precedence, a genuine match in a
stripped program, and a typed bind inside explicit kernel escape. The
escaped specimen prints `kernel plain` and `source genuine` on both
rebased compilers. The recorded stripped outputs are baseline runtime
outputs. New checks may change the checked contract while preserving
the stripped observations.
