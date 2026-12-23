# Current library trial · 2026-12-23

## What actually needs rewriting?

The only direct ADT declaration found was the private Role used by
named-options. The release checkout at 6f2774dd contributes nine Lykn
files under lib and packages. The locally available Project09 core tip
fc285c74 contributes eight library files and the local Mycelium e60af9d
checkout eight package files including tests. These are overlapping
inventories. We searched tracked source for type, data, defadt and
deftype declarations and inspected Role constructors, pattern uses,
member writes and the filesystem schema caller. See lead/census.
This is a bounded source search. It cannot rule out external consumers,
generated forms or arbitrary JavaScript writes.

`lib/named-options/mod.lykn` supplies required, choice and parse-options.
The fs macros consume these while expanding. The schema reads the
choice list and never needs to replace its slot. Existing writes
to ordinary HTMX objects are outside the ADT policy. The trial required
**no library source change**.

## Evidence by row

- PK-01. The checked and stripped native trials and both staged JS
  module entries produced writable cases under the ordinary setting
  and frozen cases under the selected setting. All shared the original
  choices array. Parser success, default and negative controls passed.
- PK-02. The ordinary companion producer ran against unchanged library
  copies. The other three configurations used isolated manual staging
  with the pinned esbuild. Removing the selected helper broke each manual
  build. After restoration, all four callers passed synchronous text and
  bytes, asynchronous text and exclusive creation. An invalid mode
  stopped each compile without the prohibited file effect. The ordinary
  build command cannot yet select this trial. See D-2612-FRST.
- PK-03. Forty native observations across assertion modes include mixed
  producers, a separate owner, real forwarding and stale JS, declaration
  and profile inputs. The effect marker ran only when previously emitted
  code was deliberately executed. Rebuilding produced `paid 0`.
  Staged Public and browser routes both printed `paid 42` for the mixed
  graph, rejected the wrong owner and stale transitive inputs, and
  recovered with fresh products. The ordinary entry directed v2 users
  to the opt-in module compiler. Both strict declaration clients printed
  `2 3`. Both negative clients rejected writing a frozen field or tag,
  exchanging owners and assigning the wrong application.
- A separate composed witness projects a numeric field from the verified
  sell call and passes it through the local generic apply-one callback.
  Both native modes and both checked JS entries printed `42 g` and
  rejected a string callback. Public does not offer the native assertion
  stripping mode.
- PK-04. See [independent disposition](cdc-verification.md).

[Inputs and receipts](artifacts/current-graph.tar.gz) · [Corrections](cdc-retrospective.md).
The native and JS tests concern the current managed compiler routes.
Ordinary JS loaded directly has no manifest check. Public hosts retain
responsibility for installing the exact returned bytes.
