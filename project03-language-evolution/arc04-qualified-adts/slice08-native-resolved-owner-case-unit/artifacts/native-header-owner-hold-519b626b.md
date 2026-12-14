# Independent HOLD at 519b626b

Pin `519b626bd2dcde60e9b00d74599292bf3dd31085`, tree
`5d5bdc14a33e2f1fd0db7e12230cb781798d8b08`, sole parent `72c7e3e5`.
Clean source, six changed paths, contiguous mandatory trailers, no whitespace
errors, and message-only repair has zero tree difference from fc6621ac.

The two interim findings are corrected in this pin: direct module Bind and
BindGroup RHSs now have ModuleBindInitializer paths; Genfunc passes no post
payload to the common clause walker and has a direct negative test.

## Material barrier defect

The source fixture owner-head-raw-barrier.lykn is valid at the accepted base:
native check and compile both exit0; real generated JS contains `let Alias=1`
inside outer before child. No nominal alias specimen is executed.

In final lexical_owners.rs, observe_sequence calls
`enclosing_declaration_sites_if(expression, |name| scope.contains_key(name))`.
The inherited scope includes type owner `let` as Some(OwnerRef), because local
typed owners occupy the conceptual owner map. The real raw `(let Alias 1)` has
an unresolved form-head tag and is a genuine declaration (the legacy resolver
does not treat the flat owner name let as a runtime binding). Nevertheless the
owner map predicate says let is shadowed, so the declaration-site helper returns
no sites. Alias remains an owner and the subsequent child's :Alias captures
Packet instead of preserving raw Alias under the ordinary local declaration.

This is newly exposed in the nested walker. The older top-level
KernelPassthrough call has the analogous predicate; that analogous existing
case should not be mislabeled as newly introduced by this patch. The narrow
correction should use the already-resolved source head authority, with direct
positive and bound-call negative tests, rather than add another semantic
interpretation of owner-map names as runtime bindings.

## Gate state and lease

Canonical and focused candidate builds/tests were not started after detecting
the issue. An explicit targeted release clean was attempted accidentally from
scratch first and exited101 with no Cargo.toml; both actual stderr and status
are preserved as clean-release-attempt01. The immediate correct worktree retry
exited0. There were no source timestamp changes or gate/source edits.

The source/build lease was returned promptly to the parent for compact proof
and production correction. There is no live command session. All before-state
receipts and immutable before archive remain preserved. This is a HOLD on the
current candidate, not an acceptance or assertion about a future correction.
